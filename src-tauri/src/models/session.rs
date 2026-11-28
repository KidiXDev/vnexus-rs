use serde::{Deserialize, Serialize};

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
