//! SSRF-safe outbound HTTP for user-influenced URLs (favicons, remote images).
//!
//! * http/https only, ports 80/443, no credentials
//! * DNS answers are filtered at connect time (custom resolver), so DNS rebinding cannot
//!   reach private networks; IP-literal hosts are checked directly
//! * every redirect hop is re-validated; max 3 hops
//! * timeouts and a streaming response size cap

use std::{
    net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr},
    sync::Arc,
    time::Duration,
};

use futures::StreamExt;
use reqwest::{
    Client,
    dns::{Addrs, Name, Resolve, Resolving},
    redirect,
};
use url::{Host, Url};

#[derive(Debug, thiserror::Error)]
pub enum FetchError {
    #[error("url not allowed")]
    NotAllowed,
    #[error("response too large")]
    TooLarge,
    #[error("upstream status {0}")]
    Status(u16),
    #[error("request failed: {0}")]
    Request(#[from] reqwest::Error),
}

pub fn is_public_ip(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => is_public_v4(v4),
        IpAddr::V6(v6) => {
            if let Some(v4) = v6.to_ipv4_mapped() {
                return is_public_v4(v4);
            }
            let seg = v6.segments();
            // NAT64 well-known prefix 64:ff9b::/96 embeds an IPv4 address.
            if seg[0] == 0x64 && seg[1] == 0xff9b && seg[2..6] == [0, 0, 0, 0] {
                let v4 = Ipv4Addr::new((seg[6] >> 8) as u8, seg[6] as u8, (seg[7] >> 8) as u8, seg[7] as u8);
                return is_public_v4(v4);
            }
            !(v6.is_unspecified()
                || v6.is_loopback()
                || v6.is_multicast()
                || (seg[0] & 0xfe00) == 0xfc00 // unique local fc00::/7
                || (seg[0] & 0xffc0) == 0xfe80 // link-local fe80::/10
                || v6 == Ipv6Addr::new(0, 0, 0, 0, 0, 0xffff, 0, 0)
                || (seg[0] == 0x2001 && seg[1] == 0x0db8)) // documentation
        }
    }
}

fn is_public_v4(ip: Ipv4Addr) -> bool {
    let o = ip.octets();
    !(ip.is_unspecified()
        || ip.is_loopback()
        || ip.is_private()
        || ip.is_link_local() // 169.254/16 incl. cloud metadata
        || ip.is_broadcast()
        || ip.is_multicast()
        || ip.is_documentation()
        || o[0] == 0
        || (o[0] == 100 && (64..=127).contains(&o[1])) // CGNAT 100.64/10
        || (o[0] == 192 && o[1] == 0 && o[2] == 0) // 192.0.0/24
        || (o[0] == 198 && (18..=19).contains(&o[1])) // benchmarking
        || o[0] >= 240)
}

struct FilteringResolver;

impl Resolve for FilteringResolver {
    fn resolve(&self, name: Name) -> Resolving {
        let host = name.as_str().to_owned();
        Box::pin(async move {
            let addrs: Vec<SocketAddr> = tokio::net::lookup_host((host.as_str(), 0))
                .await?
                .filter(|a| is_public_ip(a.ip()))
                .collect();
            if addrs.is_empty() {
                return Err("no public addresses".into());
            }
            Ok(Box::new(addrs.into_iter()) as Addrs)
        })
    }
}

pub fn check_url(url: &Url) -> Result<(), FetchError> {
    if !matches!(url.scheme(), "http" | "https") || !url.username().is_empty() || url.password().is_some() {
        return Err(FetchError::NotAllowed);
    }
    if !matches!(url.port_or_known_default(), Some(80 | 443)) {
        return Err(FetchError::NotAllowed);
    }
    match url.host() {
        Some(Host::Ipv4(ip)) if !is_public_ip(IpAddr::V4(ip)) => Err(FetchError::NotAllowed),
        Some(Host::Ipv6(ip)) if !is_public_ip(IpAddr::V6(ip)) => Err(FetchError::NotAllowed),
        Some(Host::Domain(d)) if d.eq_ignore_ascii_case("localhost") || d.ends_with(".localhost") || d.ends_with(".internal") => {
            Err(FetchError::NotAllowed)
        }
        None => Err(FetchError::NotAllowed),
        _ => Ok(()),
    }
}

pub fn client() -> anyhow::Result<Client> {
    Ok(Client::builder()
        .no_proxy()
        .dns_resolver(Arc::new(FilteringResolver))
        .connect_timeout(Duration::from_secs(2))
        .timeout(Duration::from_secs(5))
        .user_agent("HomepaginatorBot/1.0 (+favicon fetcher)")
        .redirect(redirect::Policy::custom(|attempt| {
            if attempt.previous().len() >= 3 || check_url(attempt.url()).is_err() {
                attempt.stop()
            } else {
                attempt.follow()
            }
        }))
        .build()?)
}

/// GETs `url`, returning `(content_type, body)`; body capped at `max_bytes`.
pub async fn get(client: &Client, url: &Url, max_bytes: usize) -> Result<(Option<String>, Vec<u8>), FetchError> {
    check_url(url)?;
    let response = client.get(url.clone()).send().await?;
    check_url(response.url())?;
    if !response.status().is_success() {
        return Err(FetchError::Status(response.status().as_u16()));
    }
    if response.content_length().is_some_and(|l| l as usize > max_bytes) {
        return Err(FetchError::TooLarge);
    }
    let content_type = response
        .headers()
        .get(reqwest::header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .map(str::to_owned);
    let mut body = Vec::new();
    let mut stream = response.bytes_stream();
    while let Some(chunk) = stream.next().await {
        let chunk = chunk?;
        if body.len() + chunk.len() > max_bytes {
            return Err(FetchError::TooLarge);
        }
        body.extend_from_slice(&chunk);
    }
    Ok((content_type, body))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocks_private_ranges() {
        for ip in [
            "127.0.0.1", "10.1.2.3", "172.16.0.1", "192.168.1.1", "169.254.169.254", "0.0.0.0", "100.64.0.1",
            "224.0.0.1", "255.255.255.255", "::1", "::", "fc00::1", "fe80::1", "::ffff:127.0.0.1", "64:ff9b::a9fe:a9fe",
        ] {
            assert!(!is_public_ip(ip.parse().unwrap()), "{ip}");
        }
        for ip in ["1.1.1.1", "8.8.8.8", "2606:4700::1111"] {
            assert!(is_public_ip(ip.parse().unwrap()), "{ip}");
        }
    }

    #[test]
    fn url_rules() {
        for bad in [
            "http://127.0.0.1/", "http://[::1]/", "http://169.254.169.254/latest", "ftp://example.com/",
            "http://example.com:8080/", "http://user:pw@example.com/", "http://localhost/", "http://api.localhost/",
            "file:///etc/passwd",
        ] {
            assert!(check_url(&Url::parse(bad).unwrap()).is_err(), "{bad}");
        }
        assert!(check_url(&Url::parse("https://example.com/favicon.ico").unwrap()).is_ok());
    }
}
