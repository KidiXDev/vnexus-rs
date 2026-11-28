use super::{Database, json, row_json};
use crate::{
    error::{AppError, AppResult},
    models::VndbScreenshot,
    validation::validate_cache_section,
};
use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize, de::DeserializeOwned};

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VndbCacheRecord {
    pub game_id: String,
    pub section: String,
    pub value: serde_json::Value,
    pub fetched_at: i64,
}

impl Database {
    pub(super) fn set_cache_on(
        &self,
        connection: &Connection,
        item: &VndbCacheRecord,
    ) -> AppResult<()> {
        validate_cache_section(&item.section)?;
        connection.execute(
            "INSERT INTO vndb_cache(game_id,section,schema_version,value,fetched_at) VALUES(?1,?2,1,?3,?4)
             ON CONFLICT(game_id,section) DO UPDATE SET schema_version=1,value=excluded.value,fetched_at=excluded.fetched_at",
            params![item.game_id, item.section, json(&item.value)?, item.fetched_at],
        )?;
        Ok(())
    }

    pub(crate) fn all_vndb_cache(connection: &Connection) -> AppResult<Vec<VndbCacheRecord>> {
        let mut statement = connection.prepare("SELECT game_id,section,value,fetched_at FROM vndb_cache WHERE schema_version=1 ORDER BY game_id,section")?;
        let rows = statement.query_map([], |row| {
            Ok(VndbCacheRecord {
                game_id: row.get(0)?,
                section: row.get(1)?,
                value: row_json(row, 2)?,
                fetched_at: row.get(3)?,
            })
        })?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    pub fn latest_vndb_cache<T: DeserializeOwned>(
        &self,
        vndb_id: &str,
        section: &str,
        minimum_fetched_at: Option<i64>,
    ) -> AppResult<Option<T>> {
        validate_cache_section(section)?;
        let row = self
            .connect()?
            .query_row(
                "SELECT c.value FROM vndb_cache c
                 JOIN games g ON g.id=c.game_id
                 WHERE g.vndb_id=?1 AND c.section=?2 AND c.schema_version=1
                   AND (?3 IS NULL OR c.fetched_at>=?3)
                 ORDER BY c.fetched_at DESC LIMIT 1",
                params![vndb_id, section, minimum_fetched_at],
                |row| row.get::<_, String>(0),
            )
            .optional()?;
        row.map(|value| {
            serde_json::from_str(&value)
                .map_err(|_| AppError::new("database", "Cached VNDB data is invalid"))
        })
        .transpose()
    }

    pub fn exclusive_screenshot_urls(&self, game_id: &str) -> AppResult<Vec<String>> {
        let value = self
            .connect()?
            .query_row(
                "SELECT c.value FROM vndb_cache c
                 JOIN games g ON g.id=c.game_id
                 WHERE c.game_id=?1 AND c.section='screenshots' AND NOT EXISTS
                   (SELECT 1 FROM games other WHERE other.vndb_id=g.vndb_id AND other.id<>g.id)",
                [game_id],
                |row| row.get::<_, String>(0),
            )
            .optional()?;
        let Some(value) = value else {
            return Ok(Vec::new());
        };
        let screenshots: Vec<VndbScreenshot> = serde_json::from_str(&value)
            .map_err(|_| AppError::new("database", "Cached VNDB data is invalid"))?;
        Ok(screenshots
            .into_iter()
            .map(|screenshot| screenshot.image.url)
            .collect())
    }

    pub fn set_vndb_cache_for_linked<T: Serialize>(
        &self,
        vndb_id: &str,
        section: &str,
        value: &T,
        fetched_at: i64,
    ) -> AppResult<()> {
        validate_cache_section(section)?;
        let value = serde_json::to_string(value)
            .map_err(|_| AppError::new("database", "Could not serialize VNDB data"))?;
        self.connect()?.execute(
            "INSERT INTO vndb_cache(game_id,section,schema_version,value,fetched_at)
             SELECT id,?2,1,?3,?4 FROM games WHERE vndb_id=?1
             ON CONFLICT(game_id,section) DO UPDATE SET
               schema_version=1,value=excluded.value,fetched_at=excluded.fetched_at",
            params![vndb_id, section, value, fetched_at],
        )?;
        Ok(())
    }

    pub fn refresh_linked_vndb_cache<T: Serialize>(
        &self,
        vndb_id: &str,
        overview: &T,
        fetched_at: i64,
    ) -> AppResult<()> {
        let overview = serde_json::to_string(overview)
            .map_err(|_| AppError::new("database", "Could not serialize VNDB data"))?;
        let mut connection = self.connect()?;
        let transaction = connection.transaction()?;
        transaction.execute(
            "INSERT INTO vndb_cache(game_id,section,schema_version,value,fetched_at)
             SELECT id,'overview',1,?2,?3 FROM games WHERE vndb_id=?1
             ON CONFLICT(game_id,section) DO UPDATE SET
               schema_version=1,value=excluded.value,fetched_at=excluded.fetched_at",
            params![vndb_id, overview, fetched_at],
        )?;
        transaction.execute(
            "DELETE FROM vndb_cache
             WHERE section IN ('screenshots','characters')
               AND game_id IN (SELECT id FROM games WHERE vndb_id=?1)",
            [vndb_id],
        )?;
        transaction.commit()?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::GameInput;
    use uuid::Uuid;

    fn input(vndb_id: &str) -> GameInput {
        GameInput {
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
            vndb_id: Some(vndb_id.into()),
            discord_disabled: false,
            discord_hide_cover: false,
            walkthrough_url: None,
        }
    }

    #[test]
    fn screenshot_urls_are_exclusive_only_without_other_linked_installs() {
        let path = std::env::temp_dir().join(format!("vnexus-cache-{}.sqlite3", Uuid::new_v4()));
        let database = Database::open(path).unwrap();
        let first = database.create_game(&input("v1")).unwrap();
        let second = database.create_game(&input("v1")).unwrap();
        let url = "https://t.vndb.org/sf/01/1.jpg";
        let screenshots =
            serde_json::json!([{ "image": { "url": url, "sexual": 0.0, "violence": 0.0 } }]);
        database
            .set_vndb_cache_for_linked("v1", "screenshots", &screenshots, 1)
            .unwrap();

        assert!(
            database
                .exclusive_screenshot_urls(&first.id)
                .unwrap()
                .is_empty()
        );
        database.delete_game(&first.id).unwrap();
        assert_eq!(
            database.exclusive_screenshot_urls(&second.id).unwrap(),
            [url]
        );
    }

    #[test]
    fn linked_installs_share_the_freshest_cache() {
        let path = std::env::temp_dir().join(format!("vnexus-cache-{}.sqlite3", Uuid::new_v4()));
        let database = Database::open(path).unwrap();
        database.create_game(&input("v1")).unwrap();
        database.create_game(&input("v1")).unwrap();
        database
            .set_vndb_cache_for_linked("v1", "characters", &vec!["fresh"], 20)
            .unwrap();

        assert_eq!(
            database
                .latest_vndb_cache::<Vec<String>>("v1", "characters", Some(10))
                .unwrap(),
            Some(vec!["fresh".into()])
        );
        assert!(
            database
                .latest_vndb_cache::<Vec<String>>("v1", "characters", Some(21))
                .unwrap()
                .is_none()
        );
    }
}
