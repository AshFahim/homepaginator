//! Client IP resolution. Proxy headers are trusted only when explicitly configured.

use std::net::{IpAddr, SocketAddr};

use axum::{extract::ConnectInfo, http::Request};

pub fn client_ip<B>(req: &Request<B>, trusted_header: Option<&str>) -> Option<IpAddr> {
    if let Some(header) = trusted_header {
        if let Some(ip) = req
            .headers()
            .get(header)
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.split(',').next())
            .and_then(|v| v.trim().parse().ok())
        {
            return Some(ip);
        }
    }
    req.extensions().get::<ConnectInfo<SocketAddr>>().map(|c| c.0.ip())
}
