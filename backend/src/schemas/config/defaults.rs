//! Starter document for new homepages.

use serde_json::{Value, json};

pub fn starter_configuration(name: &str) -> Value {
    json!({
        "schema_version": 1,
        "metadata": { "name": name },
        "theme": {
            "mode": "dark",
            "background": { "type": "gradient", "angle": 160, "stops": [
                { "color": "#0f1117", "at": 0 }, { "color": "#1a1f35", "at": 100 }
            ] },
            "accent": "#7c9cff",
            "font_family": "inter",
            "radius": 14
        },
        "layout": { "type": "stack", "max_width": 1040, "gap": 28 },
        "sections": [
            { "id": "section-clock", "type": "widget",
              "component": { "id": "clock-main", "type": "clock",
                  "properties": { "format": "24h", "show_seconds": false, "align": "center",
                                  "typography": { "size": 64, "weight": 600 } } } },
            { "id": "section-search", "type": "widget",
              "component": { "id": "search-main", "type": "search",
                  "properties": { "provider": "duckduckgo", "placeholder": "Search the web", "autofocus": true } } },
            { "id": "section-favorites", "type": "shortcut_group", "title": "Favorites",
              "layout": { "type": "grid", "columns": 4, "gap": 14,
                          "responsive": { "tablet": { "columns": 3 }, "mobile": { "columns": 2 } } },
              "components": [
                { "id": "shortcut-github", "type": "shortcut",
                  "properties": { "title": "GitHub", "url": "https://github.com/", "icon": { "kind": "lucide", "name": "git-branch" } } },
                { "id": "shortcut-mail", "type": "shortcut",
                  "properties": { "title": "Mail", "url": "https://mail.google.com/", "icon": { "kind": "lucide", "name": "mail" } } },
                { "id": "shortcut-calendar", "type": "shortcut",
                  "properties": { "title": "Calendar", "url": "https://calendar.google.com/", "icon": { "kind": "lucide", "name": "calendar" } } },
                { "id": "shortcut-news", "type": "shortcut",
                  "properties": { "title": "News", "url": "https://news.ycombinator.com/", "icon": { "kind": "lucide", "name": "newspaper" } } }
              ] }
        ]
    })
}
