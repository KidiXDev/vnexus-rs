use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum LibraryFilter {
    #[default]
    All,
    Recent,
    Favorite,
    Steam,
    Hidden,
    HighPlaytime,
}

#[derive(Debug, Clone, Copy, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum GameSort {
    #[default]
    LastPlayed,
    Title,
    Playtime,
    DateAdded,
    ReleaseDate,
}

#[derive(Debug, Clone, Copy, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum SortDirection {
    Asc,
    #[default]
    Desc,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[cfg_attr(test, derive(Default))]
#[serde(rename_all = "camelCase")]
pub struct GameInput {
    pub title: String,
    pub alternate_title: Option<String>,
    pub developer: String,
    pub description: String,
    pub release_date: Option<String>,
    pub executable_path: Option<String>,
    #[serde(default)]
    pub launch_arguments: Vec<String>,
    #[serde(default)]
    pub launch_in_japanese: bool,
    #[serde(default)]
    pub custom_tags: Vec<String>,
    pub cover_source: Option<String>,
    pub vndb_id: Option<String>,
    #[serde(default)]
    pub discord_disabled: bool,
    #[serde(default)]
    pub discord_hide_cover: bool,
    #[serde(default)]
    pub walkthrough_url: Option<String>,
    #[serde(default)]
    pub steam_app_id: Option<u32>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameListQuery {
    pub cursor: Option<String>,
    #[serde(default = "default_page_limit")]
    pub limit: u16,
    #[serde(default)]
    pub search: String,
    #[serde(default)]
    pub filter: LibraryFilter,
    #[serde(default)]
    pub sort: GameSort,
    #[serde(default)]
    pub direction: SortDirection,
}

fn default_page_limit() -> u16 {
    60
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameListItem {
    pub id: String,
    pub vndb_id: Option<String>,
    pub title: String,
    pub alternate_title: Option<String>,
    pub developer: String,
    pub tags: Vec<String>,
    pub cover_320: Option<String>,
    pub cover_640: Option<String>,
    pub playtime_seconds: u64,
    pub last_played_at: Option<i64>,
    pub favorite: bool,
    pub hidden: bool,
    pub executable_configured: bool,
    #[serde(default)]
    pub steam: bool,
    #[serde(default)]
    pub running: bool,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GamePage {
    pub items: Vec<GameListItem>,
    pub next_cursor: Option<String>,
    pub filtered_count: Option<u64>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameDetail {
    pub id: String,
    pub vndb_id: Option<String>,
    pub title: String,
    pub alternate_title: Option<String>,
    pub developer: String,
    pub description: String,
    pub release_date: Option<String>,
    pub executable_path: Option<String>,
    pub launch_arguments: Vec<String>,
    pub launch_in_japanese: bool,
    pub custom_tags: Vec<String>,
    pub remote_tags: Vec<String>,
    pub platforms: Vec<String>,
    pub rating: Option<f32>,
    pub cover_source: Option<String>,
    pub cover_provenance: String,
    pub cover_original: Option<String>,
    pub cover_320: Option<String>,
    pub cover_640: Option<String>,
    pub favorite: bool,
    #[serde(default)]
    pub hidden: bool,
    pub discord_disabled: bool,
    pub discord_hide_cover: bool,
    pub playtime_seconds: u64,
    pub last_played_at: Option<i64>,
    pub date_added_at: i64,
    pub updated_at: i64,
    pub install_size_bytes: Option<u64>,
    #[serde(default)]
    pub walkthrough_url: Option<String>,
    #[serde(default)]
    pub steam_app_id: Option<u32>,
    #[serde(default)]
    pub running: bool,
    #[serde(default)]
    pub executable_missing: bool,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LinkedGame {
    pub id: String,
    pub title: String,
    #[serde(skip)]
    pub hidden: bool,
}
