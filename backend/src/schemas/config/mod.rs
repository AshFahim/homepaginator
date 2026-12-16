//! Homepage configuration: types, upgrade chain, validation and normalisation.

pub mod defaults;
pub mod types;
pub mod validate;

pub use types::HomepageConfig;
pub use validate::{ValidationContext, parse_document};

/// Current schema version written by the backend and editor.
pub const CURRENT_SCHEMA_VERSION: u32 = 1;
/// Maximum serialized configuration size.
pub const MAX_CONFIG_BYTES: usize = 256 * 1024;
pub const MAX_SECTIONS: usize = 50;
pub const MAX_COMPONENTS_PER_SECTION: usize = 200;
pub const MAX_TOTAL_COMPONENTS: usize = 500;
pub const MAX_CUSTOM_HTML: usize = 10;
pub const MAX_SEARCH: usize = 3;
pub const MAX_BOOKMARK_ITEMS: usize = 100;

/// Allowlisted font identifiers (self-hosted by the frontend).
pub const FONTS: &[&str] = &["system", "inter", "space-grotesk", "lora", "jetbrains-mono", "serif", "mono"];

/// Allowlisted Lucide icon names usable on shortcuts.
pub const ICONS: &[&str] = &[
    "globe", "link", "mail", "inbox", "calendar", "calendar-days", "clock", "book-open", "book", "bookmark", "code",
    "code-xml", "terminal", "git-branch", "server", "database", "cloud", "cpu", "bug", "rocket",
    "newspaper", "rss", "music", "headphones", "film", "tv", "gamepad-2", "camera", "image",
    "palette", "pen-tool", "shopping-cart", "shopping-bag", "credit-card", "wallet", "banknote",
    "chart-line", "chart-pie", "briefcase", "building-2", "graduation-cap", "school", "library", "notebook-pen",
    "file-text", "folder", "hard-drive", "message-circle", "messages-square", "users", "user", "heart", "star",
    "home", "map", "map-pin", "plane", "car", "train-front", "utensils", "coffee", "dumbbell", "sun", "moon",
    "cloud-sun", "search", "settings", "shield", "lock", "key", "wrench", "hammer", "lightbulb", "sparkles", "zap",
    "flame", "leaf", "trophy", "gift", "phone", "video", "mic", "podcast", 
    "monitor", "smartphone", "tablet", "laptop", "wifi", "box", "package",
    "git-merge", "play", "share-2", "at-sign", "message-square", "hash", "list-todo", "check-square", "clipboard", "kanban", "layout-dashboard", "bot", "brain", "atom", "flask-conical",
];

/// Brings an older document up to [`CURRENT_SCHEMA_VERSION`]. v1 is the first version.
pub fn upgrade(value: serde_json::Value) -> Result<serde_json::Value, &'static str> {
    let version = value.get("schema_version").and_then(serde_json::Value::as_u64).ok_or("missing_schema_version")?;
    match version {
        1 => Ok(value),
        _ => Err("unsupported_schema_version"),
    }
}
