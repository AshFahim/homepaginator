//! Sanitisation for the Custom HTML component (HTML + CSS only, no JavaScript).
//!
//! Defence in depth: sanitised content is additionally rendered only on the isolated sandbox
//! origin with `sandbox` + a strict CSP (see `services::sandbox`).

use std::{
    collections::{HashMap, HashSet},
    sync::LazyLock,
};

use cssparser::{Parser, ParserInput, ToCss, Token};

pub const MAX_HTML_BYTES: usize = 64 * 1024;
pub const MAX_CSS_BYTES: usize = 64 * 1024;
/// Bump when the sanitiser policy changes; stored documents are re-sanitised on render.
pub const SANITIZER_POLICY_VERSION: u32 = 1;

#[derive(Debug, PartialEq, Eq)]
pub enum SanitizeError {
    TooLarge,
    CssParse,
    CssForbidden(&'static str),
    TooDeep,
}

impl SanitizeError {
    pub fn code(&self) -> &'static str {
        match self {
            Self::TooLarge => "too_large",
            Self::CssParse => "invalid_css",
            Self::CssForbidden(_) => "forbidden_css",
            Self::TooDeep => "too_deep",
        }
    }

    pub fn message(&self) -> String {
        match self {
            Self::TooLarge => "Custom HTML and CSS are limited to 64 KiB each.".into(),
            Self::CssParse => "The CSS could not be parsed.".into(),
            Self::CssForbidden(what) => format!("This CSS feature is not allowed: {what}."),
            Self::TooDeep => "The CSS is nested too deeply.".into(),
        }
    }
}

const TAGS: &[&str] = &[
    "div", "span", "p", "br", "hr", "h1", "h2", "h3", "h4", "h5", "h6", "strong", "em", "b", "i", "u", "s", "small",
    "mark", "blockquote", "code", "pre", "ul", "ol", "li", "dl", "dt", "dd", "a", "img", "figure", "figcaption",
    "table", "thead", "tbody", "tr", "th", "td", "section", "article", "header", "footer", "nav",
];
const CLEAN_CONTENT: &[&str] = &[
    "script", "style", "iframe", "object", "embed", "form", "textarea", "select", "svg", "math", "template", "noscript",
    "title", "frameset", "frame", "applet", "noembed", "xmp", "plaintext", "button",
];

fn asset_prefix(asset_origin: &str) -> String {
    format!("{}/assets/", asset_origin.trim_end_matches('/'))
}

/// Allowlist HTML sanitiser (ammonia, built from an empty policy).
pub fn sanitize_html(input: &str, asset_origin: &str) -> Result<String, SanitizeError> {
    if input.len() > MAX_HTML_BYTES {
        return Err(SanitizeError::TooLarge);
    }
    let prefix = asset_prefix(asset_origin);
    let tag_attributes: HashMap<&str, HashSet<&str>> = HashMap::from([
        ("a", HashSet::from(["href"])),
        ("img", HashSet::from(["src", "alt", "width", "height"])),
        ("td", HashSet::from(["colspan", "rowspan"])),
        ("th", HashSet::from(["colspan", "rowspan"])),
    ]);
    static TAG_SET: LazyLock<HashSet<&'static str>> = LazyLock::new(|| TAGS.iter().copied().collect());
    static CLEAN_SET: LazyLock<HashSet<&'static str>> = LazyLock::new(|| CLEAN_CONTENT.iter().copied().collect());
    let cleaned = ammonia::Builder::empty()
        .tags(TAG_SET.clone())
        .clean_content_tags(CLEAN_SET.clone())
        .generic_attributes(HashSet::from(["class", "title", "lang", "dir"]))
        .tag_attributes(tag_attributes)
        .url_schemes(HashSet::from(["https", "http", "mailto"]))
        .url_relative(ammonia::UrlRelative::Deny)
        .link_rel(Some("noopener noreferrer nofollow ugc"))
        .set_tag_attribute_value("a", "target", "_blank")
        .set_tag_attribute_value("img", "loading", "lazy")
        .strip_comments(true)
        .attribute_filter(move |element, attribute, value| {
            if element == "img" && attribute == "src" {
                return value.starts_with(&prefix).then(|| value.into());
            }
            Some(value.into())
        })
        .clean(input)
        .to_string();
    Ok(cleaned)
}

const ALLOWED_AT_RULES: &[&str] = &["media", "supports", "keyframes", "-webkit-keyframes", "container", "layer"];
const FORBIDDEN_FUNCTIONS: &[&str] =
    &["expression", "image-set", "-webkit-image-set", "image", "cross-fade", "-webkit-cross-fade", "element", "paint", "src"];
const FORBIDDEN_IDENTS: &[&str] = &["behavior", "-moz-binding"];
const MAX_CSS_DEPTH: usize = 12;

/// Parses CSS with a real tokenizer and re-serialises it, rejecting anything that can load
/// remote resources (except our asset origin) or execute code.
pub fn sanitize_css(input: &str, asset_origin: &str) -> Result<String, SanitizeError> {
    if input.len() > MAX_CSS_BYTES {
        return Err(SanitizeError::TooLarge);
    }
    let prefix = asset_prefix(asset_origin);
    let mut parser_input = ParserInput::new(input);
    let mut parser = Parser::new(&mut parser_input);
    let mut out = String::with_capacity(input.len());
    walk(&mut parser, &mut out, &prefix, 0)?;
    // Prevent `</style>` break-out: escape every `<` (valid CSS escape, also inside strings).
    let out = out.replace('<', "\\3c ");
    if out.len() > MAX_CSS_BYTES {
        return Err(SanitizeError::TooLarge);
    }
    Ok(out)
}

fn check_url(url: &str, prefix: &str) -> Result<(), SanitizeError> {
    if url.starts_with(prefix) && !url.contains("..") {
        Ok(())
    } else {
        Err(SanitizeError::CssForbidden("url() outside your uploaded assets"))
    }
}

fn walk(parser: &mut Parser<'_, '_>, out: &mut String, prefix: &str, depth: usize) -> Result<(), SanitizeError> {
    if depth > MAX_CSS_DEPTH {
        return Err(SanitizeError::TooDeep);
    }
    // Tracks `position:` declarations so content can't escape its box as an overlay.
    let mut last_ident: Option<String> = None;
    let mut in_position = false;
    loop {
        let token = match parser.next_including_whitespace_and_comments() {
            Ok(t) => t.clone(),
            Err(_) => return Ok(()),
        };
        match &token {
            Token::Ident(name) => last_ident = Some(name.to_ascii_lowercase()),
            Token::Colon => in_position = last_ident.as_deref() == Some("position"),
            Token::Semicolon | Token::CurlyBracketBlock => in_position = false,
            Token::WhiteSpace(_) | Token::Comment(_) => {}
            _ => last_ident = None,
        }
        if in_position {
            if let Token::Ident(v) = &token {
                if v.eq_ignore_ascii_case("fixed") || v.eq_ignore_ascii_case("sticky") {
                    return Err(SanitizeError::CssForbidden("position: fixed/sticky"));
                }
            }
        }
        match &token {
            Token::Comment(_) => continue,
            Token::AtKeyword(name) => {
                let lower = name.to_ascii_lowercase();
                if !ALLOWED_AT_RULES.contains(&lower.as_str()) {
                    return Err(SanitizeError::CssForbidden(match lower.as_str() {
                        "import" => "@import",
                        "font-face" => "@font-face",
                        "namespace" => "@namespace",
                        _ => "this @-rule",
                    }));
                }
                token.to_css(out).map_err(|_| SanitizeError::CssParse)?;
            }
            Token::UnquotedUrl(url) => {
                check_url(url, prefix)?;
                token.to_css(out).map_err(|_| SanitizeError::CssParse)?;
            }
            Token::BadUrl(_) | Token::BadString(_) => return Err(SanitizeError::CssParse),
            Token::Ident(name) if FORBIDDEN_IDENTS.contains(&name.to_ascii_lowercase().as_str()) => {
                return Err(SanitizeError::CssForbidden("behavior/-moz-binding"));
            }
            Token::Function(name) => {
                let lower = name.to_ascii_lowercase();
                if FORBIDDEN_FUNCTIONS.contains(&lower.as_str()) {
                    return Err(SanitizeError::CssForbidden("this CSS function"));
                }
                if lower == "url" {
                    let url = parser
                        .parse_nested_block(|p| {
                            p.expect_string().map(|s| s.as_ref().to_owned()).map_err(Into::into)
                        })
                        .map_err(|_: cssparser::ParseError<'_, ()>| SanitizeError::CssParse)?;
                    check_url(&url, prefix)?;
                    out.push_str("url(");
                    cssparser::serialize_string(&url, out).map_err(|_| SanitizeError::CssParse)?;
                    out.push(')');
                    continue;
                }
                token.to_css(out).map_err(|_| SanitizeError::CssParse)?;
                nested(parser, out, prefix, depth)?;
                out.push(')');
            }
            Token::ParenthesisBlock => {
                out.push('(');
                nested(parser, out, prefix, depth)?;
                out.push(')');
            }
            Token::SquareBracketBlock => {
                out.push('[');
                nested(parser, out, prefix, depth)?;
                out.push(']');
            }
            Token::CurlyBracketBlock => {
                out.push('{');
                nested(parser, out, prefix, depth)?;
                out.push('}');
            }
            Token::CloseParenthesis | Token::CloseSquareBracket | Token::CloseCurlyBracket => {
                return Err(SanitizeError::CssParse);
            }
            _ => token.to_css(out).map_err(|_| SanitizeError::CssParse)?,
        }
    }
}

fn nested(parser: &mut Parser<'_, '_>, out: &mut String, prefix: &str, depth: usize) -> Result<(), SanitizeError> {
    let mut result = Ok(());
    let _ = parser.parse_nested_block(|p| -> Result<(), cssparser::ParseError<'_, ()>> {
        result = walk(p, out, prefix, depth + 1);
        Ok(())
    });
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    const ORIGIN: &str = "https://assets.example";

    fn html(s: &str) -> String {
        sanitize_html(s, ORIGIN).unwrap()
    }

    #[test]
    fn strips_scripts_and_handlers() {
        let cases = [
            "<script>alert(1)</script>",
            "<img src=x onerror=alert(1)>",
            "<svg onload=alert(1)></svg>",
            "<iframe srcdoc='<script>alert(1)</script>'></iframe>",
            "<object data='x'></object>",
            "<embed src='x'>",
            "<meta http-equiv='refresh' content='0;url=https://evil'>",
            "<base href='https://evil/'>",
            "<form action='https://evil'><input name=a></form>",
            "<math><mtext><table><mglyph><style><img src=x onerror=alert(1)>",
            "<noscript><p title=\"</noscript><img src=x onerror=alert(1)>\">",
            "<style>body{background:red}</style>",
            "<div style='background:url(https://evil)'>x</div>",
        ];
        for c in cases {
            let out = html(c).to_lowercase();
            assert!(!out.contains("<script"), "{c} -> {out}");
            assert!(!out.contains("onerror"), "{c} -> {out}");
            assert!(!out.contains("onload"), "{c} -> {out}");
            assert!(!out.contains("<iframe"), "{c} -> {out}");
            assert!(!out.contains("<object"), "{c} -> {out}");
            assert!(!out.contains("<embed"), "{c} -> {out}");
            assert!(!out.contains("<meta"), "{c} -> {out}");
            assert!(!out.contains("<base"), "{c} -> {out}");
            assert!(!out.contains("<form"), "{c} -> {out}");
            assert!(!out.contains("<input"), "{c} -> {out}");
            assert!(!out.contains("<style"), "{c} -> {out}");
            assert!(!out.contains("style="), "{c} -> {out}");
        }
    }

    #[test]
    fn links_and_images() {
        let out = html("<a href='javascript:alert(1)'>x</a><a href='JaVaScRiPt:alert(1)'>y</a>");
        assert!(!out.to_lowercase().contains("javascript"), "{out}");
        let out = html("<a href='https://example.com'>ok</a>");
        assert!(out.contains("href=\"https://example.com\""));
        assert!(out.contains("target=\"_blank\""));
        assert!(out.contains("noopener"));
        let out = html("<img src='https://evil.example/p.gif' alt='a'><img src='data:image/png;base64,AAA'>");
        assert!(!out.contains("evil") && !out.contains("data:"), "{out}");
        let out = html("<img src='https://assets.example/assets/u/1.png' alt='ok'>");
        assert!(out.contains("https://assets.example/assets/u/1.png"), "{out}");
        let out = html("<a href='/relative'>r</a>");
        assert!(!out.contains("/relative"), "{out}");
    }

    #[test]
    fn keeps_safe_markup() {
        let out = html("<h1 class='title'>Hello</h1><p>World <strong>!</strong></p>");
        assert_eq!(out, "<h1 class=\"title\">Hello</h1><p>World <strong>!</strong></p>");
    }

    #[test]
    fn html_size_limit() {
        assert_eq!(sanitize_html(&"a".repeat(MAX_HTML_BYTES + 1), ORIGIN), Err(SanitizeError::TooLarge));
    }

    #[test]
    fn css_allows_normal_styles() {
        let out = sanitize_css(".a { color: red; padding: 4px 8px } @media (max-width: 600px) { .a { color: blue } }", ORIGIN).unwrap();
        assert!(out.contains("color: red") || out.contains("color:red"), "{out}");
        assert!(out.contains("@media"), "{out}");
    }

    #[test]
    fn css_rejects_remote_loads_and_code() {
        for bad in [
            "@import url(https://evil/x.css);",
            "@import 'x.css';",
            ".a { background: url(https://evil/p.gif) }",
            ".a { background: url('https://evil/p.gif') }",
            ".a { background: image-set('https://evil/p.gif' 1x) }",
            ".a { width: expression(alert(1)) }",
            ".a { behavior: url(x.htc) }",
            ".a { -moz-binding: url(x.xml) }",
            "@font-face { font-family: x; src: url(https://evil/f.woff) }",
            "input[value^=a] { background: url(https://evil/?a) }",
            "@namespace svg url(http://www.w3.org/2000/svg);",
            ".overlay { position: fixed; inset: 0 }",
            ".overlay { position : STICKY }",
        ] {
            assert!(sanitize_css(bad, ORIGIN).is_err(), "{bad}");
        }
    }

    #[test]
    fn css_allows_asset_urls_and_escapes_style_breakout() {
        let ok = sanitize_css(".a { background: url(https://assets.example/assets/u/1.png) }", ORIGIN).unwrap();
        assert!(ok.contains("https://assets.example/assets/u/1.png"));
        let out = sanitize_css(".a::after { content: '</style><script>alert(1)</script>' }", ORIGIN).unwrap();
        assert!(!out.contains('<'), "{out}");
        assert!(sanitize_css(".a { background: url(https://assets.example/assets/../x) }", ORIGIN).is_err());
    }

    #[test]
    fn css_position_absolute_ok() {
        assert!(sanitize_css(".a { position: absolute; top: 0 } .b { position: relative }", ORIGIN).is_ok());
    }

    #[test]
    fn css_unbalanced_rejected() {
        assert!(sanitize_css(".a { color: red } }", ORIGIN).is_err());
    }
}
