use super::{GameSort, LibraryFilter, LibraryStats, RunningGame, SortDirection};
use crate::translator::models::TranslatorConfig;
use serde::{Deserialize, Serialize};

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

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum RemotePlayQuality {
    Low,
    #[default]
    Medium,
    High,
    Ultra,
}

impl RemotePlayQuality {
    pub fn bitrate_kbps(self) -> u32 {
        match self {
            Self::Low => 6_000,
            Self::Medium => 12_000,
            Self::High => 20_000,
            Self::Ultra => 35_000,
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum RemotePlayInputMode {
    #[default]
    SendInput,
    PostMessage,
}

fn default_remote_play_fps() -> u32 {
    60
}

fn default_remote_play_port() -> u16 {
    48010
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase")]
pub struct RemotePlayConfig {
    pub enabled: bool,
    pub audio: bool,
    pub quality: RemotePlayQuality,
    #[serde(default = "default_remote_play_fps")]
    pub fps: u32,
    #[serde(default = "enabled")]
    pub hardware_encoder: bool,
    #[serde(default)]
    pub input_mode: RemotePlayInputMode,
    #[serde(default = "enabled")]
    pub discovery: bool,
    #[serde(default = "enabled")]
    pub allow_keyboard: bool,
    #[serde(default)]
    pub allow_system_keys: bool,
    #[serde(default = "default_remote_play_port")]
    pub port: u16,
    #[serde(default)]
    pub server_name: Option<String>,
}

impl Default for RemotePlayConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            audio: true,
            quality: RemotePlayQuality::Medium,
            fps: default_remote_play_fps(),
            hardware_encoder: true,
            input_mode: RemotePlayInputMode::SendInput,
            discovery: true,
            allow_keyboard: true,
            allow_system_keys: false,
            port: default_remote_play_port(),
            server_name: None,
        }
    }
}

fn enabled() -> bool {
    true
}

fn default_screenshot_hotkey() -> String {
    "Shift+F11".into()
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppConfig {
    pub schema_version: u32,
    pub discord_rpc: bool,
    #[serde(default = "enabled")]
    pub discord_buttons: bool,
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
    #[serde(default = "default_screenshot_hotkey")]
    pub screenshot_hotkey: String,
    #[serde(default)]
    pub remote_play: RemotePlayConfig,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            schema_version: 1,
            discord_rpc: true,
            discord_buttons: true,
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
            screenshot_hotkey: default_screenshot_hotkey(),
            remote_play: RemotePlayConfig::default(),
        }
    }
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

#[cfg(test)]
mod tests {
    use super::AppConfig;

    #[test]
    fn older_config_files_get_the_default_screenshot_shortcut() {
        let mut saved = serde_json::to_value(AppConfig::default()).unwrap();
        saved.as_object_mut().unwrap().remove("screenshotHotkey");
        let config: AppConfig = serde_json::from_value(saved).unwrap();
        assert_eq!(config.screenshot_hotkey, "Shift+F11");
    }
}
