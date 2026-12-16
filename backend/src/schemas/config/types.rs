//! Homepage configuration document, schema version 1.
//!
//! Mirrors `shared/schemas/homepage-config.v1.schema.json` and the frontend Zod schema.
//! Unknown keys and unknown component types are rejected by serde.

use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct HomepageConfig {
    pub schema_version: u32,
    pub metadata: Metadata,
    pub theme: Theme,
    pub layout: PageLayout,
    pub sections: Vec<Section>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Metadata {
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ThemeMode {
    Light,
    Dark,
    System,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Theme {
    pub mode: ThemeMode,
    pub background: Background,
    pub accent: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text_color: Option<String>,
    pub font_family: String,
    pub radius: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum Background {
    Solid { value: String },
    Gradient { angle: u32, stops: Vec<GradientStop> },
    Image {
        asset_id: Uuid,
        position: BackgroundPosition,
        size: BackgroundSize,
        blur: u32,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        overlay: Option<Overlay>,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct GradientStop {
    pub color: String,
    pub at: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Overlay {
    pub color: String,
    pub opacity: f64,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum BackgroundPosition {
    Center,
    Top,
    Bottom,
    Left,
    Right,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum BackgroundSize {
    Cover,
    Contain,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum PageLayoutType {
    Grid,
    Stack,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct PageLayout {
    #[serde(rename = "type")]
    pub kind: PageLayoutType,
    pub max_width: u32,
    pub gap: u32,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Visibility {
    #[serde(default = "yes")]
    pub desktop: bool,
    #[serde(default = "yes")]
    pub tablet: bool,
    #[serde(default = "yes")]
    pub mobile: bool,
}

fn yes() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct SectionStyle {
    #[serde(default)]
    pub padding: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub background: Option<String>,
    #[serde(default)]
    pub radius: u32,
    #[serde(default)]
    pub border: bool,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum SectionLayoutType {
    Grid,
    Horizontal,
    Vertical,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ResponsiveOverride {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub columns: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gap: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Responsive {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tablet: Option<ResponsiveOverride>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mobile: Option<ResponsiveOverride>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct SectionLayout {
    #[serde(rename = "type")]
    pub kind: SectionLayoutType,
    pub columns: u32,
    pub gap: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub responsive: Option<Responsive>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum Section {
    ShortcutGroup {
        id: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        title: Option<String>,
        layout: SectionLayout,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        style: Option<SectionStyle>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        visibility: Option<Visibility>,
        components: Vec<ShortcutComponent>,
    },
    Content {
        id: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        title: Option<String>,
        layout: SectionLayout,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        style: Option<SectionStyle>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        visibility: Option<Visibility>,
        components: Vec<Component>,
    },
    Widget {
        id: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        title: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        style: Option<SectionStyle>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        visibility: Option<Visibility>,
        component: Box<Component>,
    },
}

impl Section {
    pub fn id(&self) -> &str {
        match self {
            Self::ShortcutGroup { id, .. } | Self::Content { id, .. } | Self::Widget { id, .. } => id,
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Align {
    Start,
    Center,
    End,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ComponentLayout {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub col_span: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub row_span: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub align: Option<Align>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Typography {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub size: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub weight: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub font_family: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Icon {
    Lucide { name: String },
    Favicon { asset_id: Uuid },
    Asset { asset_id: Uuid },
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ShortcutProps {
    pub title: String,
    pub url: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<Icon>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(default)]
    pub open_in_new_tab: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub background: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon_color: Option<String>,
}

/// A shortcut as stored inside shortcut groups and bookmark collections.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum ShortcutComponent {
    Shortcut {
        id: String,
        properties: ShortcutProps,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        layout: Option<ComponentLayout>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        visibility: Option<Visibility>,
    },
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum SearchProvider {
    Google,
    Bing,
    Duckduckgo,
    Brave,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct SearchProps {
    pub provider: SearchProvider,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub placeholder: Option<String>,
    #[serde(default)]
    pub autofocus: bool,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum ClockFormat {
    #[serde(rename = "12h")]
    TwelveHour,
    #[serde(rename = "24h")]
    TwentyFourHour,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ClockProps {
    pub format: ClockFormat,
    #[serde(default)]
    pub show_seconds: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timezone: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub typography: Option<Typography>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub align: Option<Align>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum DateFormat {
    Full,
    Long,
    Medium,
    Short,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct DateProps {
    pub format: DateFormat,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub locale: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timezone: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub typography: Option<Typography>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub align: Option<Align>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct WeatherLocation {
    pub name: String,
    pub latitude: f64,
    pub longitude: f64,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Units {
    Metric,
    Imperial,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct WeatherProps {
    pub location: WeatherLocation,
    pub units: Units,
    #[serde(default)]
    pub show_forecast: bool,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum TextBlockKind {
    Heading,
    Paragraph,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct TextBlock {
    pub kind: TextBlockKind,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub level: Option<u32>,
    pub text: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct TextProps {
    pub blocks: Vec<TextBlock>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub align: Option<Align>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub typography: Option<Typography>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ImageFit {
    Cover,
    Contain,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ImageProps {
    pub asset_id: Uuid,
    pub alt: String,
    #[serde(default)]
    pub decorative: bool,
    pub fit: ImageFit,
    #[serde(default)]
    pub radius: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_height: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub align: Option<Align>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum LineStyle {
    Solid,
    Dashed,
    Dotted,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct DividerProps {
    pub style: LineStyle,
    pub thickness: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct SpacerProps {
    pub height: u32,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum CollectionLayout {
    List,
    Grid,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct BookmarkCollectionProps {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    pub layout: CollectionLayout,
    pub items: Vec<ShortcutComponent>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct CustomHtmlProps {
    pub title: String,
    pub html: String,
    pub css: String,
    pub height: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum Component {
    Shortcut {
        id: String,
        properties: ShortcutProps,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        layout: Option<ComponentLayout>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        visibility: Option<Visibility>,
    },
    Search {
        id: String,
        properties: SearchProps,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        layout: Option<ComponentLayout>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        visibility: Option<Visibility>,
    },
    Clock {
        id: String,
        properties: ClockProps,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        layout: Option<ComponentLayout>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        visibility: Option<Visibility>,
    },
    Date {
        id: String,
        properties: DateProps,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        layout: Option<ComponentLayout>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        visibility: Option<Visibility>,
    },
    Weather {
        id: String,
        properties: WeatherProps,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        layout: Option<ComponentLayout>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        visibility: Option<Visibility>,
    },
    Text {
        id: String,
        properties: TextProps,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        layout: Option<ComponentLayout>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        visibility: Option<Visibility>,
    },
    Image {
        id: String,
        properties: ImageProps,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        layout: Option<ComponentLayout>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        visibility: Option<Visibility>,
    },
    Divider {
        id: String,
        properties: DividerProps,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        layout: Option<ComponentLayout>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        visibility: Option<Visibility>,
    },
    Spacer {
        id: String,
        properties: SpacerProps,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        layout: Option<ComponentLayout>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        visibility: Option<Visibility>,
    },
    BookmarkCollection {
        id: String,
        properties: BookmarkCollectionProps,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        layout: Option<ComponentLayout>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        visibility: Option<Visibility>,
    },
    CustomHtml {
        id: String,
        properties: CustomHtmlProps,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        layout: Option<ComponentLayout>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        visibility: Option<Visibility>,
    },
}

impl Component {
    pub fn id(&self) -> &str {
        match self {
            Self::Shortcut { id, .. }
            | Self::Search { id, .. }
            | Self::Clock { id, .. }
            | Self::Date { id, .. }
            | Self::Weather { id, .. }
            | Self::Text { id, .. }
            | Self::Image { id, .. }
            | Self::Divider { id, .. }
            | Self::Spacer { id, .. }
            | Self::BookmarkCollection { id, .. }
            | Self::CustomHtml { id, .. } => id,
        }
    }

    pub fn layout(&self) -> Option<&ComponentLayout> {
        match self {
            Self::Shortcut { layout, .. }
            | Self::Search { layout, .. }
            | Self::Clock { layout, .. }
            | Self::Date { layout, .. }
            | Self::Weather { layout, .. }
            | Self::Text { layout, .. }
            | Self::Image { layout, .. }
            | Self::Divider { layout, .. }
            | Self::Spacer { layout, .. }
            | Self::BookmarkCollection { layout, .. }
            | Self::CustomHtml { layout, .. } => layout.as_ref(),
        }
    }
}
