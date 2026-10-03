use crate::translator_models::TranslatorConfig;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum LibraryFilter {
    #[default]
    All,
    Recent,
    Favorite,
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

#[derive(Debug, Clone, Copy, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum ViewMode {
    #[default]
    Grid,
    List,
}

#[derive(Debug, Clone, Copy, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum ExplicitLevel {
    Safe,
    Suggestive,
    #[default]
    Explicit,
}

#[derive(Debug, Clone, Copy, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum ViolenceLevel {
    Safe,
    #[default]
    Mild,
    Graphic,
}

#[derive(Debug, Clone, Copy, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum FilteredContent {
    Hide,
    #[default]
    Show,
}

#[derive(Debug, Clone, Copy, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum SpoilerLevel {
    #[default]
    None,
    Minor,
    Major,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VndbContentConfig {
    pub explicit: ExplicitLevel,
    pub violence: ViolenceLevel,
    pub filtered: FilteredContent,
    pub spoiler: SpoilerLevel,
}

impl Default for VndbContentConfig {
    fn default() -> Self {
        Self {
            explicit: ExplicitLevel::Explicit,
            violence: ViolenceLevel::Mild,
            filtered: FilteredContent::Show,
            spoiler: SpoilerLevel::None,
        }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LibraryViewConfig {
    pub mode: ViewMode,
    pub grid_size: u16,
    pub sort: GameSort,
    pub direction: SortDirection,
    pub filter: LibraryFilter,
}

impl Default for LibraryViewConfig {
    fn default() -> Self {
        Self {
            mode: ViewMode::Grid,
            grid_size: 150,
            sort: GameSort::LastPlayed,
            direction: SortDirection::Desc,
            filter: LibraryFilter::All,
        }
    }
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WindowConfig {
    pub x: Option<i32>,
    pub y: Option<i32>,
    pub width: u32,
    pub height: u32,
    pub maximized: bool,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum StartupMode {
    #[default]
    Off,
    Window,
    Tray,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum GameLaunchAction {
    #[default]
    None,
    Minimize,
    Hide,
}

fn enabled() -> bool {
    true
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppConfig {
    pub schema_version: u32,
    pub discord_rpc: bool,
    pub vndb_content: VndbContentConfig,
    pub library_view: LibraryViewConfig,
    pub window: WindowConfig,
    #[serde(default)]
    pub show_fps_counter: bool,
    #[serde(default)]
    pub translator: TranslatorConfig,
    #[serde(default)]
    pub startup: StartupMode,
    #[serde(default = "enabled")]
    pub close_to_tray: bool,
    #[serde(default)]
    pub on_game_launch: GameLaunchAction,
    #[serde(default = "enabled")]
    pub check_updates: bool,
    #[serde(default)]
    pub idle_detection: bool,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            schema_version: 1,
            discord_rpc: true,
            vndb_content: VndbContentConfig::default(),
            library_view: LibraryViewConfig::default(),
            window: WindowConfig {
                x: None,
                y: None,
                width: 1280,
                height: 720,
                maximized: false,
            },
            show_fps_counter: false,
            translator: TranslatorConfig::default(),
            startup: StartupMode::Off,
            close_to_tray: true,
            on_game_launch: GameLaunchAction::None,
            check_updates: true,
            idle_detection: false,
        }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize)]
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
    pub executable_configured: bool,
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
    pub running: bool,
    #[serde(default)]
    pub executable_missing: bool,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LibraryStats {
    pub game_count: u64,
    pub total_playtime_seconds: u64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Statistics {
    pub game_count: u64,
    pub played_count: u64,
    pub total_playtime_seconds: u64,
    pub session_count: u64,
    pub tracked_seconds: u64,
    pub longest_session_seconds: u64,
    pub daily: Vec<DailyPlaytime>,
    pub by_weekday: Vec<u64>,
    pub by_hour: Vec<u64>,
    pub top_games: Vec<GamePlaytime>,
    pub top_tags: Vec<TagPlaytime>,
    pub recent_sessions: Vec<PlaySession>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DailyPlaytime {
    pub date: String,
    pub seconds: u64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GamePlaytime {
    pub game_id: String,
    pub title: String,
    pub cover_320: Option<String>,
    pub playtime_seconds: u64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TagPlaytime {
    pub tag: String,
    pub game_count: u64,
    pub playtime_seconds: u64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlaySession {
    pub game_id: String,
    pub title: String,
    pub cover_320: Option<String>,
    pub started_at: i64,
    pub seconds: u64,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VndbImage {
    pub url: String,
    pub thumbnail_url: Option<String>,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub sexual: f32,
    pub violence: f32,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VndbSearchItem {
    pub vndb_id: String,
    pub title: String,
    pub alternate_title: Option<String>,
    pub released: Option<String>,
    pub rating: Option<f32>,
    pub developers: Vec<String>,
    pub image: Option<VndbImage>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VndbExternalLink {
    pub label: String,
    pub url: String,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Walkthrough {
    pub title: String,
    pub url: String,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LinkedGame {
    pub id: String,
    pub title: String,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WalkthroughPage {
    pub url: String,
    pub title: String,
    pub tables: Vec<WalkthroughTable>,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WalkthroughTable {
    pub rows: Vec<Vec<WalkthroughCell>>,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WalkthroughCell {
    pub header: bool,
    pub centered: bool,
    pub col_span: u16,
    pub row_span: u16,
    pub lines: Vec<WalkthroughLine>,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum WalkthroughLine {
    Text {
        spans: Vec<WalkthroughSpan>,
        choice: bool,
    },
    Gap,
    Rule,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WalkthroughSpan {
    pub text: String,
    pub bold: bool,
    pub tone: Option<WalkthroughTone>,
    pub href: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum WalkthroughTone {
    Red,
    Orange,
    Yellow,
    Green,
    Cyan,
    Blue,
    Purple,
    Pink,
    Muted,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VndbOverview {
    pub vndb_id: String,
    pub title: String,
    pub alternate_title: Option<String>,
    pub description: String,
    pub released: Option<String>,
    pub rating: Option<f32>,
    pub developers: Vec<String>,
    pub platforms: Vec<String>,
    pub tags: Vec<String>,
    pub image: Option<VndbImage>,
    pub external_links: Vec<VndbExternalLink>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VndbScreenshot {
    pub image: VndbImage,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VndbVoiceActor {
    pub staff_id: String,
    pub name: String,
    pub note: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VndbTrait {
    pub id: String,
    pub name: String,
    pub group_name: Option<String>,
    pub spoiler: u8,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VndbCharacter {
    pub vndb_id: String,
    pub name: String,
    pub original_name: Option<String>,
    pub description: String,
    pub image: Option<VndbImage>,
    pub role: String,
    pub spoiler: u8,
    pub sex: Option<String>,
    pub gender: Option<String>,
    pub age: Option<u16>,
    pub birthday: Option<Vec<u8>>,
    pub height: Option<u16>,
    pub weight: Option<u16>,
    pub blood_type: Option<String>,
    pub measurements: Option<Vec<u16>>,
    pub traits: Vec<VndbTrait>,
    pub voice_actors: Vec<VndbVoiceActor>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RunningGame {
    pub game_id: String,
    pub title: String,
    pub pid: u32,
    pub started_at: i64,
    pub total_playtime_seconds: u64,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(
    tag = "type",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum GameSessionEvent {
    Started {
        running: RunningGame,
    },
    Checkpoint {
        game_id: String,
        session_seconds: u64,
        total_playtime_seconds: u64,
        last_played_at: i64,
    },
    Stopped {
        game_id: String,
        session_seconds: u64,
        total_playtime_seconds: u64,
        last_played_at: i64,
        reason: String,
    },
    Error {
        game_id: Option<String>,
        code: String,
        message: String,
    },
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TransferWarning {
    pub category: String,
    pub message: String,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TransferReport {
    pub imported: u64,
    pub replaced: u64,
    pub skipped: u64,
    pub warnings: Vec<TransferWarning>,
}

#[derive(Debug, Clone, Copy, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum ConflictPolicy {
    #[default]
    KeepExisting,
    Replace,
    ImportAsCopy,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PackagePreview {
    pub version: u32,
    pub game_count: u64,
    pub conflict_count: u64,
    pub warnings: Vec<TransferWarning>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BootstrapData {
    pub app_version: String,
    pub config: AppConfig,
    pub stats: LibraryStats,
    pub running_games: Vec<RunningGame>,
    pub config_warning: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TransferProgress {
    pub phase: String,
    pub completed: u64,
    pub total: u64,
}

#[cfg(test)]
mod tests {
    use super::GameSessionEvent;

    #[test]
    fn session_event_fields_are_camel_case() {
        let event = GameSessionEvent::Checkpoint {
            game_id: "g".into(),
            session_seconds: 1,
            total_playtime_seconds: 2,
            last_played_at: 3,
        };
        let json = serde_json::to_value(event).unwrap();
        assert_eq!(json["type"], "checkpoint");
        assert_eq!(json["gameId"], "g");
        assert_eq!(json["totalPlaytimeSeconds"], 2);
        assert_eq!(json["lastPlayedAt"], 3);
    }
}
