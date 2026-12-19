mod bundle;
mod cache;
mod query;
mod schema;
mod stats;
mod steam;
mod translator;

pub(crate) use bundle::ImportResult;
pub(crate) use cache::VndbCacheRecord;
pub(crate) use steam::ImportIndex;
pub(crate) use translator::GameExecutable;

use crate::error::{AppError, AppResult};
use crate::models::{ConflictPolicy, GameDetail, GameInput, LinkedGame, VndbOverview};
use crate::validation::normalized_rating;
use rusqlite::{Connection, OptionalExtension, Row, params};
use serde::{Serialize, de::DeserializeOwned};
use std::path::PathBuf;
use time::OffsetDateTime;
use uuid::Uuid;

#[derive(Clone, Debug)]
pub struct Database {
    path: PathBuf,
}

#[cfg(test)]
pub(crate) fn test_database(label: &str) -> Database {
    Database::open(std::env::temp_dir().join(format!("vnexus-{label}-{}.sqlite3", Uuid::new_v4())))
        .unwrap()
}

#[derive(Clone, Debug)]
pub struct CoverRecord {
    pub source: Option<String>,
    pub provenance: String,
    pub original: Option<String>,
    pub cover_320: Option<String>,
    pub cover_640: Option<String>,
}

impl Database {
    pub fn open(path: impl Into<PathBuf>) -> AppResult<Self> {
        let path = path.into();
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let database = Self { path };
        let connection = database.connect()?;
        schema::initialize(&connection)?;
        Ok(database)
    }

    pub(crate) fn connect(&self) -> AppResult<Connection> {
        let connection = Connection::open(&self.path)?;
        connection.busy_timeout(std::time::Duration::from_secs(5))?;
        connection.execute_batch(
            "PRAGMA foreign_keys=ON; PRAGMA journal_mode=WAL; PRAGMA synchronous=NORMAL;",
        )?;
        Ok(connection)
    }

    pub fn create_game(&self, input: &GameInput) -> AppResult<GameDetail> {
        if input.title.trim().is_empty() {
            return Err(AppError::invalid("title", "Title is required"));
        }
        let now = OffsetDateTime::now_utc().unix_timestamp();
        let game = GameDetail {
            id: Uuid::new_v4().to_string(),
            vndb_id: input.vndb_id.clone(),
            title: input.title.trim().to_owned(),
            alternate_title: clean_optional(input.alternate_title.as_deref()),
            developer: input.developer.trim().to_owned(),
            description: input.description.trim().to_owned(),
            release_date: clean_optional(input.release_date.as_deref()),
            executable_path: clean_optional(input.executable_path.as_deref()),
            launch_arguments: input.launch_arguments.clone(),
            launch_in_japanese: input.launch_in_japanese,
            custom_tags: clean_vec(&input.custom_tags),
            remote_tags: Vec::new(),
            platforms: Vec::new(),
            rating: None,
            cover_source: clean_optional(input.cover_source.as_deref()),
            cover_provenance: if input
                .cover_source
                .as_deref()
                .is_some_and(|value| !value.trim().is_empty())
            {
                "custom"
            } else {
                "none"
            }
            .into(),
            cover_original: None,
            cover_320: None,
            cover_640: None,
            favorite: false,
            hidden: false,
            discord_disabled: input.discord_disabled,
            discord_hide_cover: input.discord_hide_cover,
            playtime_seconds: 0,
            last_played_at: None,
            date_added_at: now,
            updated_at: now,
            install_size_bytes: None,
            walkthrough_url: clean_optional(input.walkthrough_url.as_deref()),
            steam_app_id: input.steam_app_id,
            running: false,
            executable_missing: false,
        };
        let connection = self.connect()?;
        Self::insert_detail(
            &mut connection.prepare(&insert_game_sql(ConflictPolicy::KeepExisting, false))?,
            &game,
        )?;
        Ok(game)
    }

    pub fn update_game_with_cover(
        &self,
        id: &str,
        input: &GameInput,
        cover: Option<&CoverRecord>,
    ) -> AppResult<GameDetail> {
        if input.title.trim().is_empty() {
            return Err(AppError::invalid("title", "Title is required"));
        }
        let connection = self.connect()?;
        let changed = connection.execute(
            "UPDATE games SET vndb_id=?1,title=?2,alternate_title=?3,developer=?4,
             description=?5,release_date=?6,executable_path=?7,launch_arguments=?8,
             launch_in_japanese=?9,custom_tags=?10,cover_source=CASE WHEN ?14 THEN ?15 ELSE ?11 END,
             discord_disabled=?12,discord_hide_cover=?13,
             cover_provenance=CASE WHEN ?14 THEN ?16 ELSE cover_provenance END,
             cover_original=CASE WHEN ?14 THEN ?17 ELSE cover_original END,
             cover_320=CASE WHEN ?14 THEN ?18 ELSE cover_320 END,
             cover_640=CASE WHEN ?14 THEN ?19 ELSE cover_640 END,updated_at=?20,
             walkthrough_url=?22,steam_app_id=?23 WHERE id=?21",
            params![
                input.vndb_id,
                input.title.trim(),
                clean_optional(input.alternate_title.as_deref()),
                input.developer.trim(),
                input.description.trim(),
                clean_optional(input.release_date.as_deref()),
                clean_optional(input.executable_path.as_deref()),
                json(&input.launch_arguments)?,
                input.launch_in_japanese,
                json(&clean_vec(&input.custom_tags))?,
                clean_optional(input.cover_source.as_deref()),
                input.discord_disabled,
                input.discord_hide_cover,
                cover.is_some(),
                cover.and_then(|cover| cover.source.as_deref()),
                cover.map(|cover| cover.provenance.as_str()),
                cover.and_then(|cover| cover.original.as_deref()),
                cover.and_then(|cover| cover.cover_320.as_deref()),
                cover.and_then(|cover| cover.cover_640.as_deref()),
                OffsetDateTime::now_utc().unix_timestamp(),
                id,
                clean_optional(input.walkthrough_url.as_deref()),
                input.steam_app_id,
            ],
        )?;
        if changed == 0 {
            return Err(AppError::not_found("Game"));
        }
        Self::get_game_with(&connection, id)
    }

    pub fn get_game(&self, id: &str) -> AppResult<GameDetail> {
        Self::get_game_with(&self.connect()?, id)
    }

    fn get_game_with(connection: &Connection, id: &str) -> AppResult<GameDetail> {
        connection
            .query_row(
                &format!("SELECT {DETAIL_COLUMNS} FROM games WHERE id=?1"),
                [id],
                map_detail,
            )
            .optional()?
            .ok_or_else(|| AppError::not_found("Game"))
    }

    pub fn game_inventory(&self) -> AppResult<std::collections::HashMap<String, bool>> {
        let connection = self.connect()?;
        let mut statement =
            connection.prepare("SELECT id,cover_original IS NOT NULL FROM games")?;
        statement
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?
            .collect::<Result<_, _>>()
            .map_err(Into::into)
    }

    pub fn game_linked_to(&self, vndb_id: &str) -> AppResult<Option<LinkedGame>> {
        self.connect()?
            .query_row(
                "SELECT id,title,hidden FROM games WHERE vndb_id=?1 ORDER BY hidden,date_added_at,id LIMIT 1",
                [vndb_id],
                |row| {
                    Ok(LinkedGame {
                        id: row.get(0)?,
                        title: row.get(1)?,
                        hidden: row.get(2)?,
                    })
                },
            )
            .optional()
            .map_err(Into::into)
    }

    pub fn set_favorite(&self, id: &str, favorite: bool) -> AppResult<()> {
        changed(
            self.connect()?.execute(
                "UPDATE games SET favorite=?1,updated_at=?2 WHERE id=?3",
                params![favorite, OffsetDateTime::now_utc().unix_timestamp(), id],
            )?,
            "Game",
        )
    }

    pub fn set_hidden(&self, id: &str, hidden: bool) -> AppResult<()> {
        changed(
            self.connect()?.execute(
                "UPDATE games SET hidden=?1,updated_at=?2 WHERE id=?3",
                params![hidden, OffsetDateTime::now_utc().unix_timestamp(), id],
            )?,
            "Game",
        )
    }

    pub fn set_cover(
        &self,
        id: &str,
        source: Option<&str>,
        provenance: &str,
        original: Option<&str>,
        cover_320: Option<&str>,
        cover_640: Option<&str>,
    ) -> AppResult<()> {
        changed(self.connect()?.execute(
            "UPDATE games SET cover_source=?1,cover_provenance=?2,cover_original=?3,cover_320=?4,cover_640=?5,updated_at=?6 WHERE id=?7",
            params![source, provenance, original, cover_320, cover_640, OffsetDateTime::now_utc().unix_timestamp(), id],
        )?, "Game")
    }

    pub fn set_install_size(&self, id: &str, bytes: Option<u64>) -> AppResult<()> {
        changed(
            self.connect()?.execute(
                "UPDATE games SET install_size_bytes=?1,updated_at=?2 WHERE id=?3",
                params![
                    bytes.map(to_i64).transpose()?,
                    OffsetDateTime::now_utc().unix_timestamp(),
                    id
                ],
            )?,
            "Game",
        )
    }

    pub fn update_playtime(
        &self,
        id: &str,
        session_started_at: i64,
        delta_seconds: u64,
        last_played_at: i64,
    ) -> AppResult<u64> {
        let delta = to_i64(delta_seconds)?;
        let mut connection = self.connect()?;
        let transaction = connection.transaction()?;
        let total = transaction.query_row(
            "UPDATE games SET playtime_seconds=playtime_seconds+?1,last_played_at=?2,updated_at=?2 WHERE id=?3 RETURNING playtime_seconds",
            params![delta, last_played_at, id],
            |row| row.get::<_, i64>(0),
        ).optional()?.map(|value| value as u64).ok_or_else(|| AppError::not_found("Game"))?;
        transaction.execute(
            "INSERT INTO play_sessions(game_id,started_at,ended_at,seconds) VALUES(?1,?2,?3,?4)
             ON CONFLICT(game_id,started_at) DO UPDATE SET ended_at=excluded.ended_at,seconds=seconds+excluded.seconds",
            params![id, session_started_at, last_played_at, delta],
        )?;
        transaction.commit()?;
        Ok(total)
    }

    pub fn apply_vndb_overview_with_cover(
        &self,
        id: &str,
        overview: &VndbOverview,
        cover: Option<&CoverRecord>,
    ) -> AppResult<GameDetail> {
        let mut connection = self.connect()?;
        let transaction = connection.transaction()?;
        changed(transaction.execute(
            "UPDATE games SET vndb_id=?1,title=?2,alternate_title=?3,developer=?4,description=?5,
             release_date=?6,remote_tags=?7,platforms=?8,rating=?9,updated_at=?10 WHERE id=?11",
            params![overview.vndb_id, overview.title, overview.alternate_title,
                overview.developers.join(", "), overview.description, overview.released,
                json(&overview.tags)?, json(&overview.platforms)?,
                overview.rating.and_then(|rating| normalized_rating(rating.into())),
                OffsetDateTime::now_utc().unix_timestamp(), id],
        )?, "Game")?;
        if let Some(cover) = cover {
            transaction.execute(
                "UPDATE games SET cover_source=?1,cover_provenance=?2,cover_original=?3,cover_320=?4,cover_640=?5 WHERE id=?6",
                params![cover.source, cover.provenance, cover.original, cover.cover_320, cover.cover_640, id],
            )?;
        }
        self.set_cache_on(
            &transaction,
            &VndbCacheRecord {
                game_id: id.into(),
                section: "overview".into(),
                value: serde_json::to_value(overview)
                    .map_err(|_| AppError::new("database", "Could not serialize VNDB metadata"))?,
                fetched_at: OffsetDateTime::now_utc().unix_timestamp(),
            },
        )?;
        let game = Self::get_game_with(&transaction, id)?;
        transaction.commit()?;
        Ok(game)
    }

    pub fn delete_game(&self, id: &str) -> AppResult<()> {
        changed(
            self.connect()?
                .execute("DELETE FROM games WHERE id=?1", [id])?,
            "Game",
        )
    }

    pub fn clear(&self) -> AppResult<()> {
        let mut connection = self.connect()?;
        let transaction = connection.transaction()?;
        transaction.execute("DELETE FROM games_fts", [])?;
        transaction.execute("DELETE FROM games", [])?;
        transaction.commit()?;
        Ok(())
    }

    fn insert_detail(statement: &mut rusqlite::Statement<'_>, game: &GameDetail) -> AppResult<()> {
        statement.execute(params![
            game.id,
            game.vndb_id,
            game.title,
            game.alternate_title,
            game.developer,
            game.description,
            game.release_date,
            game.executable_path,
            json(&game.launch_arguments)?,
            game.launch_in_japanese,
            json(&game.custom_tags)?,
            json(&game.remote_tags)?,
            json(&game.platforms)?,
            game.rating,
            game.cover_source,
            game.cover_provenance,
            game.cover_original,
            game.cover_320,
            game.cover_640,
            game.favorite,
            game.discord_disabled,
            game.discord_hide_cover,
            to_i64(game.playtime_seconds)?,
            game.last_played_at,
            game.date_added_at,
            game.updated_at,
            game.install_size_bytes.map(to_i64).transpose()?,
            game.walkthrough_url,
            game.steam_app_id,
            game.hidden
        ])?;
        Ok(())
    }
}

const DETAIL_COLUMNS: &str = "id,vndb_id,title,alternate_title,developer,description,release_date,executable_path,launch_arguments,launch_in_japanese,custom_tags,remote_tags,platforms,rating,cover_source,cover_provenance,cover_original,cover_320,cover_640,favorite,discord_disabled,discord_hide_cover,playtime_seconds,last_played_at,date_added_at,updated_at,install_size_bytes,walkthrough_url,steam_app_id,hidden";

fn insert_game_sql(policy: ConflictPolicy, has_history: bool) -> String {
    use std::fmt::Write;
    let mut sql = format!(
        "INSERT INTO games ({DETAIL_COLUMNS}) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,?15,?16,?17,?18,?19,?20,?21,?22,?23,?24,?25,?26,?27,?28,?29,?30)"
    );
    if matches!(policy, ConflictPolicy::Replace) {
        sql.push_str(" ON CONFLICT(id) DO UPDATE SET ");
        for column in DETAIL_COLUMNS.split(',').skip(1) {
            match (has_history, column) {
                (false, "playtime_seconds") => sql.push_str("playtime_seconds=max(games.playtime_seconds,excluded.playtime_seconds),"),
                (false, "last_played_at") => sql.push_str("last_played_at=coalesce(max(games.last_played_at,excluded.last_played_at),games.last_played_at,excluded.last_played_at),"),
                _ => write!(sql, "{column}=excluded.{column},").expect("writing to String"),
            }
        }
        sql.pop();
    }
    sql
}
struct GameIdentity {
    id: String,
    vndb_id: Option<String>,
    title: String,
    alternate_title: Option<String>,
    developer: String,
}

fn map_game_identity(row: &Row<'_>) -> rusqlite::Result<GameIdentity> {
    // List and detail projections start with the same five columns.
    Ok(GameIdentity {
        id: row.get(0)?,
        vndb_id: row.get(1)?,
        title: row.get(2)?,
        alternate_title: row.get(3)?,
        developer: row.get(4)?,
    })
}

fn map_detail(row: &Row<'_>) -> rusqlite::Result<GameDetail> {
    let GameIdentity {
        id,
        vndb_id,
        title,
        alternate_title,
        developer,
    } = map_game_identity(row)?;
    Ok(GameDetail {
        id,
        vndb_id,
        title,
        alternate_title,
        developer,
        description: row.get(5)?,
        release_date: row.get(6)?,
        executable_path: row.get(7)?,
        launch_arguments: row_json(row, 8)?,
        launch_in_japanese: row.get(9)?,
        custom_tags: row_json(row, 10)?,
        remote_tags: row_json(row, 11)?,
        platforms: row_json(row, 12)?,
        rating: row.get(13)?,
        cover_source: row.get(14)?,
        cover_provenance: row.get(15)?,
        cover_original: row.get(16)?,
        cover_320: row.get(17)?,
        cover_640: row.get(18)?,
        favorite: row.get(19)?,
        discord_disabled: row.get(20)?,
        discord_hide_cover: row.get(21)?,
        playtime_seconds: row.get::<_, i64>(22)? as u64,
        last_played_at: row.get(23)?,
        date_added_at: row.get(24)?,
        updated_at: row.get(25)?,
        install_size_bytes: row.get::<_, Option<i64>>(26)?.map(|v| v as u64),
        walkthrough_url: row.get(27)?,
        steam_app_id: row.get(28)?,
        hidden: row.get(29)?,
        running: false,
        executable_missing: false,
    })
}

fn row_json<T: DeserializeOwned>(row: &Row<'_>, index: usize) -> rusqlite::Result<T> {
    let text: String = row.get(index)?;
    serde_json::from_str(&text).map_err(|error| {
        rusqlite::Error::FromSqlConversionFailure(
            index,
            rusqlite::types::Type::Text,
            Box::new(error),
        )
    })
}

fn json<T: Serialize + ?Sized>(value: &T) -> AppResult<String> {
    serde_json::to_string(value).map_err(|error| {
        AppError::new(
            "database",
            format!("Could not serialize library data: {error}"),
        )
    })
}

fn changed(count: usize, entity: &str) -> AppResult<()> {
    if count == 0 {
        Err(AppError::not_found(entity))
    } else {
        Ok(())
    }
}

fn clean_optional(value: Option<&str>) -> Option<String> {
    value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
}

fn clean_vec(values: &[String]) -> Vec<String> {
    let mut result = Vec::new();
    for value in values.iter().map(|value| value.trim()) {
        if !value.is_empty() && !result.iter().any(|existing| existing == value) {
            result.push(value.to_owned());
        }
    }
    result
}

fn to_i64(value: u64) -> AppResult<i64> {
    i64::try_from(value).map_err(|_| AppError::invalid("value", "The numeric value is too large"))
}

#[cfg(test)]
mod acceptance_tests;
