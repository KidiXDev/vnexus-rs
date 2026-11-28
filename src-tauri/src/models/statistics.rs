use serde::{Deserialize, Serialize};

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
