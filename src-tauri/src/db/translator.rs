use crate::{
    db::Database,
    error::{AppError, AppResult},
    translator::models::GameTranslatorSettings,
};
use rusqlite::{OptionalExtension, params};

impl Database {
    pub fn game_translator(&self, game_id: &str) -> AppResult<GameTranslatorSettings> {
        let value = self
            .connect()?
            .query_row(
                "SELECT settings FROM game_translator WHERE game_id=?1",
                [game_id],
                |row| row.get::<_, String>(0),
            )
            .optional()?;
        Ok(value
            .and_then(|value| serde_json::from_str(&value).ok())
            .unwrap_or_default())
    }

    pub fn set_game_translator(
        &self,
        game_id: &str,
        settings: &GameTranslatorSettings,
    ) -> AppResult<()> {
        let value = serde_json::to_string(settings)
            .map_err(|_| AppError::new("database", "Could not serialize translator settings"))?;
        let changed = self.connect()?.execute(
            "INSERT INTO game_translator(game_id,settings)
             SELECT id,?2 FROM games WHERE id=?1
             ON CONFLICT(game_id) DO UPDATE SET settings=excluded.settings",
            params![game_id, value],
        )?;
        if changed == 0 {
            return Err(AppError::not_found("Game"));
        }
        Ok(())
    }

    pub fn game_executables(&self) -> AppResult<Vec<GameExecutable>> {
        let connection = self.connect()?;
        let mut statement = connection.prepare(
            "SELECT id,title,executable_path FROM games WHERE executable_path IS NOT NULL",
        )?;
        let rows = statement.query_map([], |row| {
            Ok(GameExecutable {
                game_id: row.get(0)?,
                title: row.get(1)?,
                path: row.get(2)?,
            })
        })?;
        Ok(rows.collect::<Result<_, _>>()?)
    }
}

#[derive(Debug, Clone)]
pub struct GameExecutable {
    pub game_id: String,
    pub title: String,
    pub path: String,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::GameInput;
    use uuid::Uuid;

    #[test]
    fn settings_round_trip_and_follow_game_deletion() {
        let path =
            std::env::temp_dir().join(format!("vnexus-translator-{}.sqlite3", Uuid::new_v4()));
        let database = Database::open(path).unwrap();
        let game = database
            .create_game(&GameInput {
                title: "Game".into(),
                alternate_title: None,
                developer: String::new(),
                description: String::new(),
                release_date: None,
                executable_path: None,
                launch_arguments: vec![],
                launch_in_japanese: false,
                custom_tags: vec![],
                cover_source: None,
                vndb_id: None,
                discord_disabled: false,
                discord_hide_cover: false,
                walkthrough_url: None,
            })
            .unwrap();
        assert!(!database.game_translator(&game.id).unwrap().enabled);

        let mut settings = GameTranslatorSettings {
            enabled: true,
            ..GameTranslatorSettings::default()
        };
        settings.hook.hook_codes.push("HS0@0:game.exe".into());
        database.set_game_translator(&game.id, &settings).unwrap();
        let loaded = database.game_translator(&game.id).unwrap();
        assert!(loaded.enabled);
        assert_eq!(loaded.hook.hook_codes, vec!["HS0@0:game.exe"]);

        assert!(database.set_game_translator("missing", &settings).is_err());
        database.delete_game(&game.id).unwrap();
        assert!(!database.game_translator(&game.id).unwrap().enabled);
    }
}
