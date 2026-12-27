# Homepage configuration (schema version 1)

Homepages are stored as validated JSON documents (`draft_configuration`,
`published_configuration`, `homepage_versions.configuration`), never as HTML. The contract is
enforced identically by the backend (`backend/src/schemas/config/`, authoritative) and the
frontend (`frontend/src/lib/schemas/config.ts`, instant editor feedback); both run the fixtures
in `shared/schemas/fixtures/{valid,invalid}`.

```jsonc
{
  "schema_version": 1,
  "metadata": { "name": "My Workspace", "description": "optional" },
  "theme": {
    "mode": "dark",                         // light | dark | system
    "background": { "type": "solid", "value": "#101218" },
    //  or { "type": "gradient", "angle": 0-360, "stops": [{ "color", "at": 0-100 }] (2–5) }
    //  or { "type": "image", "asset_id", "position", "size": cover|contain, "blur": 0-20, "overlay"? }
    "accent": "#7c9cff", "text_color": "#e8eaf0",   // hex colours only
    "font_family": "inter",                  // system|inter|space-grotesk|lora|jetbrains-mono|serif|mono
    "radius": 12                             // 0-32
  },
  "layout": { "type": "stack", "max_width": 1040, "gap": 24 },   // stack | grid
  "sections": [ /* ≤ 50 */ ]
}
```

## Sections

| type | fields |
|---|---|
| `shortcut_group` | `id`, `title?`, `layout`, `style?`, `visibility?`, `components`: shortcuts only (≤ 200) |
| `content` | `id`, `title?`, `layout`, `style?`, `visibility?`, `components`: any component (≤ 200) |
| `widget` | `id`, `title?`, `style?`, `visibility?`, `component`: one non-shortcut component |

`layout`: `{ "type": grid|horizontal|vertical, "columns": 1-12, "gap": 0-96, "responsive"?: { "tablet"?: { columns?, gap? }, "mobile"?: {…} } }`.
`style`: `{ padding 0-96, background? colour, radius 0-32, border bool }`.
`visibility`: `{ desktop, tablet, mobile }` booleans (default true).

## Components

Common: `id` (`^[a-z][a-z0-9_-]{0,63}$`, unique in the document), `type`, `properties`,
`layout?` (`col_span` 1-12, `row_span` 1-6, `align` start|center|end), `visibility?`.

| type | properties |
|---|---|
| `shortcut` | `title` 1-80, `url` (http/https only, normalised), `icon?` (`{kind:"lucide",name}` from the allowlist, `{kind:"favicon"|"asset",asset_id}`), `description?` ≤ 200, `open_in_new_tab`, `background?`, `icon_color?` |
| `search` | `provider` google\|bing\|duckduckgo\|brave, `placeholder?`, `autofocus` |
| `clock` | `format` 12h\|24h, `show_seconds`, `timezone?` (IANA), `typography?`, `align?` |
| `date` | `format` full\|long\|medium\|short, `locale?` (BCP 47), `timezone?`, `typography?`, `align?` |
| `weather` | `location { name, latitude, longitude }`, `units` metric\|imperial, `show_forecast` |
| `text` | `blocks` (≤ 50) of `{ kind: heading\|paragraph, level? 1-3, text ≤ 2000 }` — plain text only |
| `image` | `asset_id` (must be the author's upload), `alt` (required unless `decorative`), `fit`, `radius`, `max_height?` |
| `divider` | `style` solid\|dashed\|dotted, `thickness` 1-4 |
| `spacer` | `height` 4-240 |
| `bookmark_collection` | `title?`, `layout` list\|grid, `items`: shortcuts (≤ 100) |
| `custom_html` | `title`, `html` ≤ 64 KiB, `css` ≤ 64 KiB, `height` 40-2000 (sanitised server-side; rendered only in the sandbox) |

## Limits

256 KiB per document · 50 sections · 200 components per section · 500 components total ·
3 search bars · 10 custom HTML blocks. Unknown keys and unknown component types are rejected.

## Versioning

`schema_version` is checked first; upgrades are chained functions (`upgrade()` in
`backend/src/schemas/config/mod.rs`). Version 1 is current; a future v2 adds an upgrade step
in both validators plus `shared/schemas` fixtures, and old published snapshots are upgraded on read.
