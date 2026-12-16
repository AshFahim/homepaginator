//! Server-side validation of homepage configurations. The backend is the authority.
//!
//! Pipeline: size limit → upgrade → structural counts on raw JSON → typed deserialisation
//! (unknown keys/types rejected, with JSON Pointer error paths) → semantic rules and
//! normalisation (URL canonicalisation, custom HTML/CSS sanitisation).

use std::{collections::HashSet, sync::LazyLock};

use regex::Regex;
use serde_json::Value;

use super::{types::*, *};
use crate::{errors::Violation, services::custom_html, utils::url::normalize_web_url};

static COLOR_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^#(?:[0-9a-fA-F]{3}|[0-9a-fA-F]{6}|[0-9a-fA-F]{8})$").expect("static regex"));
static ID_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^[a-z][a-z0-9_-]{0,63}$").expect("static regex"));
static TZ_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(?:UTC|[A-Za-z]+(?:/[A-Za-z0-9_+\-]+){1,2})$").expect("static regex"));
static LOCALE_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[a-zA-Z]{2,3}(?:-[a-zA-Z0-9]{2,8}){0,3}$").expect("static regex"));

/// Environment-dependent rules (e.g. which origin user images may come from).
#[derive(Debug, Clone)]
pub struct ValidationContext {
    pub asset_origin: String,
}

/// Parses, validates and normalises a configuration document from raw JSON bytes.
pub fn parse_document(bytes: &[u8], ctx: &ValidationContext) -> Result<HomepageConfig, Vec<Violation>> {
    if bytes.len() > MAX_CONFIG_BYTES {
        return Err(vec![Violation::new("", "too_large", "The homepage configuration is larger than 256 KiB.")]);
    }
    let value: Value = serde_json::from_slice(bytes)
        .map_err(|e| vec![Violation::new("", "invalid_json", format!("Invalid JSON: {e}"))])?;
    parse_value(value, ctx)
}

pub fn parse_value(value: Value, ctx: &ValidationContext) -> Result<HomepageConfig, Vec<Violation>> {
    if !value.is_object() {
        return Err(vec![Violation::new("", "invalid_type", "The configuration must be a JSON object.")]);
    }
    let value = upgrade(value).map_err(|code| {
        vec![Violation::new("/schema_version", code, "This configuration version is not supported.")]
    })?;
    precheck_counts(&value)?;
    let mut config: HomepageConfig = serde_path_to_error::deserialize(value).map_err(|err| {
        let path = pointer_from_serde_path(&err.path().to_string());
        vec![Violation::new(path, "invalid_structure", err.inner().to_string())]
    })?;
    let mut v = Validator { ctx, out: Vec::new(), ids: HashSet::new(), total: 0, custom_html: 0, search: 0 };
    v.config(&mut config);
    if v.out.is_empty() { Ok(config) } else { Err(v.out) }
}

/// Converts serde_path_to_error paths (`sections[2].components[0].type`) to JSON Pointers.
fn pointer_from_serde_path(path: &str) -> String {
    if path == "." || path.is_empty() {
        return String::new();
    }
    let mut out = String::new();
    for part in path.split('.') {
        let mut rest = part;
        if let Some(idx) = rest.find('[') {
            let (name, idx_part) = rest.split_at(idx);
            if !name.is_empty() {
                out.push('/');
                out.push_str(name);
            }
            rest = idx_part;
            for seg in rest.split(['[', ']']).filter(|s| !s.is_empty()) {
                out.push('/');
                out.push_str(seg);
            }
        } else {
            out.push('/');
            out.push_str(rest);
        }
    }
    out
}

/// Cheap structural limits on raw JSON, before allocating typed structures.
fn precheck_counts(value: &Value) -> Result<(), Vec<Violation>> {
    let Some(sections) = value.get("sections").and_then(Value::as_array) else { return Ok(()) };
    if sections.len() > MAX_SECTIONS {
        return Err(vec![Violation::new("/sections", "too_many_sections", format!("At most {MAX_SECTIONS} sections are allowed."))]);
    }
    let mut total = 0usize;
    for (i, section) in sections.iter().enumerate() {
        if let Some(components) = section.get("components").and_then(Value::as_array) {
            if components.len() > MAX_COMPONENTS_PER_SECTION {
                return Err(vec![Violation::new(
                    format!("/sections/{i}/components"),
                    "too_many_components",
                    format!("A section can hold at most {MAX_COMPONENTS_PER_SECTION} components."),
                )]);
            }
            total += components.len();
            for c in components {
                total += c.pointer("/properties/items").and_then(Value::as_array).map_or(0, Vec::len);
            }
        }
        total += 1;
    }
    if total > MAX_TOTAL_COMPONENTS + MAX_SECTIONS {
        return Err(vec![Violation::new("/sections", "too_many_components", format!("A homepage can hold at most {MAX_TOTAL_COMPONENTS} components."))]);
    }
    Ok(())
}

struct Validator<'a> {
    ctx: &'a ValidationContext,
    out: Vec<Violation>,
    ids: HashSet<String>,
    total: usize,
    custom_html: usize,
    search: usize,
}

impl Validator<'_> {
    fn err(&mut self, path: impl Into<String>, code: &'static str, message: impl Into<String>) {
        self.out.push(Violation::new(path, code, message));
    }

    fn text(&mut self, path: &str, value: &mut String, min: usize, max: usize) {
        let trimmed = value.trim().to_owned();
        let len = trimmed.chars().count();
        if len < min {
            self.err(path, "required", "This field is required.");
        } else if len > max {
            self.err(path, "too_long", format!("Must be at most {max} characters."));
        }
        if trimmed.chars().any(|c| c.is_control() && c != '\n') {
            self.err(path, "invalid_characters", "Contains control characters.");
        }
        *value = trimmed;
    }

    fn opt_text(&mut self, path: &str, value: &mut Option<String>, max: usize) {
        if let Some(v) = value {
            self.text(path, v, 0, max);
            if v.is_empty() {
                *value = None;
            }
        }
    }

    fn range(&mut self, path: &str, value: u32, min: u32, max: u32) {
        if value < min || value > max {
            self.err(path, "out_of_range", format!("Must be between {min} and {max}."));
        }
    }

    fn color(&mut self, path: &str, value: &str) {
        if !COLOR_RE.is_match(value) {
            self.err(path, "invalid_color", "Use a hex color like #7C9CFF.");
        }
    }

    fn opt_color(&mut self, path: &str, value: &Option<String>) {
        if let Some(c) = value {
            self.color(path, c);
        }
    }

    fn font(&mut self, path: &str, value: &str) {
        if !FONTS.contains(&value) {
            self.err(path, "unsupported_font", "This font is not available.");
        }
    }

    fn id(&mut self, path: &str, id: &str) {
        if !ID_RE.is_match(id) {
            self.err(path, "invalid_id", "Invalid component id.");
        } else if !self.ids.insert(id.to_owned()) {
            self.err(path, "duplicate_id", "Component ids must be unique.");
        }
    }

    fn url(&mut self, path: &str, url: &mut String) {
        match normalize_web_url(url) {
            Ok(normalized) => *url = normalized,
            Err(e) => self.err(path, e.code(), e.message()),
        }
    }

    fn config(&mut self, c: &mut HomepageConfig) {
        if c.schema_version != CURRENT_SCHEMA_VERSION {
            self.err("/schema_version", "unsupported_schema_version", "This configuration version is not supported.");
        }
        self.text("/metadata/name", &mut c.metadata.name, 1, 100);
        self.opt_text("/metadata/description", &mut c.metadata.description, 500);
        self.theme(&c.theme);
        self.range("/layout/max_width", c.layout.max_width, 320, 3840);
        self.range("/layout/gap", c.layout.gap, 0, 96);
        for (i, section) in c.sections.iter_mut().enumerate() {
            self.section(&format!("/sections/{i}"), section);
        }
        if self.total > MAX_TOTAL_COMPONENTS {
            self.err("/sections", "too_many_components", format!("A homepage can hold at most {MAX_TOTAL_COMPONENTS} components."));
        }
        if self.custom_html > MAX_CUSTOM_HTML {
            self.err("/sections", "too_many_custom_html", format!("At most {MAX_CUSTOM_HTML} custom HTML blocks are allowed."));
        }
        if self.search > MAX_SEARCH {
            self.err("/sections", "too_many_search", format!("At most {MAX_SEARCH} search bars are allowed."));
        }
    }

    fn theme(&mut self, t: &Theme) {
        self.color("/theme/accent", &t.accent);
        self.opt_color("/theme/text_color", &t.text_color);
        self.font("/theme/font_family", &t.font_family);
        self.range("/theme/radius", t.radius, 0, 32);
        match &t.background {
            Background::Solid { value } => self.color("/theme/background/value", value),
            Background::Gradient { angle, stops } => {
                self.range("/theme/background/angle", *angle, 0, 360);
                if !(2..=5).contains(&stops.len()) {
                    self.err("/theme/background/stops", "out_of_range", "A gradient needs 2 to 5 colors.");
                }
                for (i, s) in stops.iter().enumerate() {
                    self.color(&format!("/theme/background/stops/{i}/color"), &s.color);
                    self.range(&format!("/theme/background/stops/{i}/at"), s.at, 0, 100);
                }
            }
            Background::Image { blur, overlay, .. } => {
                self.range("/theme/background/blur", *blur, 0, 20);
                if let Some(o) = overlay {
                    self.color("/theme/background/overlay/color", &o.color);
                    if !(0.0..=1.0).contains(&o.opacity) || o.opacity.is_nan() {
                        self.err("/theme/background/overlay/opacity", "out_of_range", "Must be between 0 and 1.");
                    }
                }
            }
        }
    }

    fn style(&mut self, path: &str, s: &Option<SectionStyle>) {
        if let Some(s) = s {
            self.range(&format!("{path}/padding"), s.padding, 0, 96);
            self.range(&format!("{path}/radius"), s.radius, 0, 32);
            self.opt_color(&format!("{path}/background"), &s.background);
        }
    }

    fn section_layout(&mut self, path: &str, l: &SectionLayout) {
        self.range(&format!("{path}/columns"), l.columns, 1, 12);
        self.range(&format!("{path}/gap"), l.gap, 0, 96);
        if let Some(r) = &l.responsive {
            for (name, o) in [("tablet", &r.tablet), ("mobile", &r.mobile)] {
                if let Some(o) = o {
                    if let Some(c) = o.columns {
                        self.range(&format!("{path}/responsive/{name}/columns"), c, 1, 12);
                    }
                    if let Some(g) = o.gap {
                        self.range(&format!("{path}/responsive/{name}/gap"), g, 0, 96);
                    }
                }
            }
        }
    }

    fn section(&mut self, path: &str, s: &mut Section) {
        self.id(&format!("{path}/id"), s.id());
        match s {
            Section::ShortcutGroup { title, layout, style, components, .. } => {
                self.opt_text(&format!("{path}/title"), title, 100);
                self.section_layout(&format!("{path}/layout"), layout);
                self.style(&format!("{path}/style"), style);
                for (i, c) in components.iter_mut().enumerate() {
                    self.shortcut(&format!("{path}/components/{i}"), c);
                }
            }
            Section::Content { title, layout, style, components, .. } => {
                self.opt_text(&format!("{path}/title"), title, 100);
                self.section_layout(&format!("{path}/layout"), layout);
                self.style(&format!("{path}/style"), style);
                for (i, c) in components.iter_mut().enumerate() {
                    self.component(&format!("{path}/components/{i}"), c);
                }
            }
            Section::Widget { title, style, component, .. } => {
                self.opt_text(&format!("{path}/title"), title, 100);
                self.style(&format!("{path}/style"), style);
                if matches!(**component, Component::Shortcut { .. }) {
                    self.err(format!("{path}/component/type"), "invalid_nesting", "Shortcuts belong in a shortcut group.");
                }
                self.component(&format!("{path}/component"), component);
            }
        }
    }

    fn component_layout(&mut self, path: &str, l: Option<&ComponentLayout>) {
        if let Some(l) = l {
            if let Some(c) = l.col_span {
                self.range(&format!("{path}/layout/col_span"), c, 1, 12);
            }
            if let Some(r) = l.row_span {
                self.range(&format!("{path}/layout/row_span"), r, 1, 6);
            }
        }
    }

    fn typography(&mut self, path: &str, t: &Option<Typography>) {
        if let Some(t) = t {
            if let Some(s) = t.size {
                self.range(&format!("{path}/size"), s, 10, 128);
            }
            if let Some(w) = t.weight {
                if ![300, 400, 500, 600, 700].contains(&w) {
                    self.err(format!("{path}/weight"), "out_of_range", "Weight must be 300, 400, 500, 600 or 700.");
                }
            }
            if let Some(f) = &t.font_family {
                self.font(&format!("{path}/font_family"), f);
            }
            self.opt_color(&format!("{path}/color"), &t.color);
        }
    }

    fn timezone(&mut self, path: &str, tz: &Option<String>) {
        if let Some(tz) = tz {
            if tz.len() > 64 || !TZ_RE.is_match(tz) {
                self.err(path, "invalid_timezone", "Use an IANA time zone such as Europe/Berlin.");
            }
        }
    }

    fn shortcut_props(&mut self, path: &str, p: &mut ShortcutProps) {
        self.text(&format!("{path}/title"), &mut p.title, 1, 80);
        self.url(&format!("{path}/url"), &mut p.url);
        self.opt_text(&format!("{path}/description"), &mut p.description, 200);
        self.opt_color(&format!("{path}/background"), &p.background);
        self.opt_color(&format!("{path}/icon_color"), &p.icon_color);
        if let Some(Icon::Lucide { name }) = &p.icon {
            if !ICONS.contains(&name.as_str()) {
                self.err(format!("{path}/icon/name"), "unsupported_icon", "This icon is not available.");
            }
        }
    }

    fn shortcut(&mut self, path: &str, c: &mut ShortcutComponent) {
        self.total += 1;
        let ShortcutComponent::Shortcut { id, properties, layout, .. } = c;
        self.id(&format!("{path}/id"), id);
        self.component_layout(path, layout.as_ref());
        self.shortcut_props(&format!("{path}/properties"), properties);
    }

    fn component(&mut self, path: &str, c: &mut Component) {
        self.total += 1;
        self.id(&format!("{path}/id"), c.id());
        self.component_layout(path, c.layout());
        let p = format!("{path}/properties");
        match c {
            Component::Shortcut { properties, .. } => self.shortcut_props(&p, properties),
            Component::Search { properties, .. } => {
                self.search += 1;
                self.opt_text(&format!("{p}/placeholder"), &mut properties.placeholder, 80);
            }
            Component::Clock { properties, .. } => {
                self.timezone(&format!("{p}/timezone"), &properties.timezone);
                self.typography(&format!("{p}/typography"), &properties.typography);
            }
            Component::Date { properties, .. } => {
                self.timezone(&format!("{p}/timezone"), &properties.timezone);
                if let Some(l) = &properties.locale {
                    if !LOCALE_RE.is_match(l) {
                        self.err(format!("{p}/locale"), "invalid_locale", "Use a locale such as en-US.");
                    }
                }
                self.typography(&format!("{p}/typography"), &properties.typography);
            }
            Component::Weather { properties, .. } => {
                let loc = &mut properties.location;
                self.text(&format!("{p}/location/name"), &mut loc.name, 1, 80);
                if !(-90.0..=90.0).contains(&loc.latitude) {
                    self.err(format!("{p}/location/latitude"), "out_of_range", "Latitude must be between -90 and 90.");
                }
                if !(-180.0..=180.0).contains(&loc.longitude) {
                    self.err(format!("{p}/location/longitude"), "out_of_range", "Longitude must be between -180 and 180.");
                }
            }
            Component::Text { properties, .. } => {
                if properties.blocks.len() > 50 {
                    self.err(format!("{p}/blocks"), "too_many_items", "At most 50 text blocks.");
                }
                for (i, b) in properties.blocks.iter_mut().enumerate() {
                    self.text(&format!("{p}/blocks/{i}/text"), &mut b.text, 0, 2000);
                    match (b.kind, b.level) {
                        (TextBlockKind::Heading, Some(l)) => self.range(&format!("{p}/blocks/{i}/level"), l, 1, 3),
                        (TextBlockKind::Heading, None) => b.level = Some(2),
                        (TextBlockKind::Paragraph, _) => b.level = None,
                    }
                }
                self.typography(&format!("{p}/typography"), &properties.typography);
            }
            Component::Image { properties, .. } => {
                self.text(&format!("{p}/alt"), &mut properties.alt, 0, 200);
                if properties.alt.is_empty() && !properties.decorative {
                    self.err(format!("{p}/alt"), "required", "Describe the image, or mark it as decorative.");
                }
                self.range(&format!("{p}/radius"), properties.radius, 0, 32);
                if let Some(h) = properties.max_height {
                    self.range(&format!("{p}/max_height"), h, 40, 1200);
                }
            }
            Component::Divider { properties, .. } => self.range(&format!("{p}/thickness"), properties.thickness, 1, 4),
            Component::Spacer { properties, .. } => self.range(&format!("{p}/height"), properties.height, 4, 240),
            Component::BookmarkCollection { properties, .. } => {
                self.opt_text(&format!("{p}/title"), &mut properties.title, 80);
                if properties.items.len() > MAX_BOOKMARK_ITEMS {
                    self.err(format!("{p}/items"), "too_many_items", format!("At most {MAX_BOOKMARK_ITEMS} bookmarks."));
                }
                for (i, item) in properties.items.iter_mut().enumerate() {
                    self.shortcut(&format!("{p}/items/{i}"), item);
                }
            }
            Component::CustomHtml { properties, .. } => {
                self.custom_html += 1;
                self.text(&format!("{p}/title"), &mut properties.title, 1, 100);
                self.range(&format!("{p}/height"), properties.height, 40, 2000);
                match custom_html::sanitize_html(&properties.html, &self.ctx.asset_origin) {
                    Ok(clean) => properties.html = clean,
                    Err(e) => self.err(format!("{p}/html"), e.code(), e.message()),
                }
                match custom_html::sanitize_css(&properties.css, &self.ctx.asset_origin) {
                    Ok(clean) => properties.css = clean,
                    Err(e) => self.err(format!("{p}/css"), e.code(), e.message()),
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serde_paths_become_json_pointers() {
        assert_eq!(pointer_from_serde_path("sections[2].components[0].type"), "/sections/2/components/0/type");
        assert_eq!(pointer_from_serde_path("theme.accent"), "/theme/accent");
        assert_eq!(pointer_from_serde_path("."), "");
    }
}
