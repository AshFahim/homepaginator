//! Shared configuration contract: every fixture must be accepted/rejected exactly like the
//! frontend Zod schema does (frontend runs the same fixtures).

use std::fs;

use homepaginator_api::schemas::config::{ValidationContext, validate::parse_document};
use serde_json::Value;

fn ctx() -> ValidationContext {
    ValidationContext { asset_origin: "http://127.0.0.1:8080".into() }
}

fn dir(kind: &str) -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../shared/schemas/fixtures").join(kind)
}

#[test]
fn valid_fixtures_are_accepted() {
    let mut count = 0;
    for entry in fs::read_dir(dir("valid")).unwrap() {
        let path = entry.unwrap().path();
        let bytes = fs::read(&path).unwrap();
        let result = parse_document(&bytes, &ctx());
        assert!(result.is_ok(), "{} rejected: {:?}", path.display(), result.err());
        count += 1;
    }
    assert!(count >= 3);
}

#[test]
fn invalid_fixtures_are_rejected_with_expected_code_and_path() {
    let mut count = 0;
    for entry in fs::read_dir(dir("invalid")).unwrap() {
        let path = entry.unwrap().path();
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        if name.ends_with(".expected.json") {
            continue;
        }
        let expected: Value =
            serde_json::from_slice(&fs::read(path.with_extension("expected.json")).unwrap()).unwrap();
        let violations = parse_document(&fs::read(&path).unwrap(), &ctx()).expect_err(&name);
        let code = expected["code"].as_str().unwrap();
        let pointer = expected["path"].as_str().unwrap();
        assert!(
            violations.iter().any(|v| v.code == code && v.path.starts_with(pointer)),
            "{name}: expected {code} at {pointer}, got {violations:?}"
        );
        count += 1;
    }
    assert!(count >= 10);
}

#[test]
fn normalisation_canonicalises_urls_and_sanitises_custom_html() {
    let bytes = fs::read(dir("valid").join("all-components.json")).unwrap();
    let cfg = parse_document(&bytes, &ctx()).unwrap();
    let v = serde_json::to_value(&cfg).unwrap();
    let html = v.pointer("/sections/2/components/7/properties/html").unwrap().as_str().unwrap();
    assert_eq!(html, "<p class=\"note\">Hi</p>");
    let url = v.pointer("/sections/2/components/8/properties/url").unwrap().as_str().unwrap();
    assert_eq!(url, "https://docs.rs/");
}
