use crate::error::{AppError, AppResult};
use crate::library::{
    CursorValue, PageCursor, SqlValueExt, add_filter, add_search, checked_i64 as to_i64,
    clean_optional, clean_vec, decode_cursor, direction_name, encode_cursor, sort_expression,
    validate_cache_section as validate_section, where_clause,
};
use crate::models::{
    ConflictPolicy, GameDetail, GameInput, GameListItem, GameListQuery, GamePage, LibraryStats,
    SortDirection, VndbOverview,
};
use rusqlite::{Connection, OptionalExtension, Row, params, params_from_iter, types::Value};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use std::path::{Path, PathBuf};
use time::OffsetDateTime;
use uuid::Uuid;

const SCHEMA_VERSION: i64 = 3;

#[derive(Clone, Debug)]
pub struct Database {
    path: PathBuf,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ImportResult {
    Imported,
    Replaced,
    Skipped,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VndbCacheRecord {
    pub game_id: String,
    pub section: String,
    pub value: serde_json::Value,
    pub fetched_at: i64,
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
        database.initialize(&connection)?;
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

    fn initialize(&self, connection: &Connection) -> AppResult<()> {
        let previous_version: i64 =
            connection.pragma_query_value(None, "user_version", |row| row.get(0))?;
        connection.execute_batch(
            "CREATE TABLE IF NOT EXISTS games (
                id TEXT PRIMARY KEY,
                vndb_id TEXT,
                title TEXT NOT NULL CHECK(length(trim(title)) > 0),
                alternate_title TEXT,
                developer TEXT NOT NULL DEFAULT '',
                description TEXT NOT NULL DEFAULT '',
                release_date TEXT,
                executable_path TEXT,
                launch_arguments TEXT NOT NULL DEFAULT '[]' CHECK(json_valid(launch_arguments)),
                launch_in_japanese INTEGER NOT NULL DEFAULT 0 CHECK(launch_in_japanese IN (0,1)),
                custom_tags TEXT NOT NULL DEFAULT '[]' CHECK(json_valid(custom_tags)),
                remote_tags TEXT NOT NULL DEFAULT '[]' CHECK(json_valid(remote_tags)),
                platforms TEXT NOT NULL DEFAULT '[]' CHECK(json_valid(platforms)),
                rating REAL,
                cover_source TEXT,
                cover_provenance TEXT NOT NULL DEFAULT 'none' CHECK(cover_provenance IN ('none','custom','vndb')),
                cover_original TEXT,
                cover_320 TEXT,
                cover_640 TEXT,
                favorite INTEGER NOT NULL DEFAULT 0 CHECK(favorite IN (0,1)),
                discord_disabled INTEGER NOT NULL DEFAULT 0 CHECK(discord_disabled IN (0,1)),
                discord_hide_cover INTEGER NOT NULL DEFAULT 0 CHECK(discord_hide_cover IN (0,1)),
                playtime_seconds INTEGER NOT NULL DEFAULT 0 CHECK(playtime_seconds >= 0),
                last_played_at INTEGER,
                date_added_at INTEGER NOT NULL,
                updated_at INTEGER NOT NULL,
                install_size_bytes INTEGER CHECK(install_size_bytes IS NULL OR install_size_bytes >= 0)
            );
            CREATE INDEX IF NOT EXISTS games_vndb_id ON games(vndb_id);
            CREATE INDEX IF NOT EXISTS games_title ON games(title COLLATE NOCASE, id);
            CREATE INDEX IF NOT EXISTS games_playtime ON games(playtime_seconds, id);
            CREATE INDEX IF NOT EXISTS games_last_played ON games(last_played_at, id);
            CREATE INDEX IF NOT EXISTS games_date_added ON games(date_added_at, id);
            CREATE INDEX IF NOT EXISTS games_release_date ON games(release_date, id);
            CREATE TABLE IF NOT EXISTS vndb_cache (
                game_id TEXT NOT NULL REFERENCES games(id) ON DELETE CASCADE,
                section TEXT NOT NULL CHECK(section IN ('overview','screenshots','characters')),
                schema_version INTEGER NOT NULL DEFAULT 1,
                value TEXT NOT NULL CHECK(json_valid(value)),
                fetched_at INTEGER NOT NULL,
                PRIMARY KEY(game_id, section)
            );
            CREATE TABLE IF NOT EXISTS legacy_migrations (
                fingerprint TEXT PRIMARY KEY,
                source TEXT NOT NULL,
                status TEXT NOT NULL,
                imported INTEGER NOT NULL DEFAULT 0,
                skipped INTEGER NOT NULL DEFAULT 0,
                completed_at INTEGER NOT NULL
            );
            CREATE VIRTUAL TABLE IF NOT EXISTS games_fts USING fts5(
                game_id UNINDEXED, title, alternate_title, developer, tags, tokenize='trigram'
            );
            CREATE TRIGGER IF NOT EXISTS games_fts_insert AFTER INSERT ON games BEGIN
                INSERT INTO games_fts(game_id,title,alternate_title,developer,tags)
                VALUES(new.id,new.title,coalesce(new.alternate_title,''),new.developer,new.custom_tags || ' ' || new.remote_tags);
            END;
            DROP TRIGGER IF EXISTS games_fts_update;
            CREATE TRIGGER games_fts_update AFTER UPDATE OF title,alternate_title,developer,custom_tags,remote_tags ON games BEGIN
                DELETE FROM games_fts WHERE game_id=old.id;
                INSERT INTO games_fts(game_id,title,alternate_title,developer,tags)
                VALUES(new.id,new.title,coalesce(new.alternate_title,''),new.developer,new.custom_tags || ' ' || new.remote_tags);
            END;
            CREATE TRIGGER IF NOT EXISTS games_fts_delete AFTER DELETE ON games BEGIN
                DELETE FROM games_fts WHERE game_id=old.id;
            END;",
        )?;
        let has_provenance = connection
            .query_row(
                "SELECT 1 FROM pragma_table_info('games') WHERE name='cover_provenance'",
                [],
                |_| Ok(()),
            )
            .optional()?
            .is_some();
        if !has_provenance {
            connection.execute("ALTER TABLE games ADD COLUMN cover_provenance TEXT NOT NULL DEFAULT 'none' CHECK(cover_provenance IN ('none','custom','vndb'))", [])?;
        }
        if previous_version < SCHEMA_VERSION {
            connection.execute_batch(
                "DELETE FROM games_fts;
                 INSERT INTO games_fts(game_id,title,alternate_title,developer,tags)
                 SELECT id,title,coalesce(alternate_title,''),developer,custom_tags || ' ' || remote_tags FROM games;",
            )?;
        }
        connection.pragma_update(None, "user_version", SCHEMA_VERSION)?;
        Ok(())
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
            discord_disabled: input.discord_disabled,
            discord_hide_cover: input.discord_hide_cover,
            playtime_seconds: 0,
            last_played_at: None,
            date_added_at: now,
            updated_at: now,
            install_size_bytes: None,
            running: false,
        };
        self.insert_detail(&self.connect()?, &game)?;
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
             cover_640=CASE WHEN ?14 THEN ?19 ELSE cover_640 END,updated_at=?20 WHERE id=?21",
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

    pub fn list_games(&self, query: &GameListQuery) -> AppResult<GamePage> {
        let connection = self.connect()?;
        let limit = query.limit.clamp(1, 100) as usize;
        let mut conditions = Vec::new();
        let mut values = Vec::<Value>::new();
        add_filter(query.filter, &mut conditions, &mut values);
        add_search(&query.search, &mut conditions, &mut values);

        let count_sql = format!("SELECT count(*) FROM games g{}", where_clause(&conditions));
        let filtered_count: i64 =
            connection.query_row(&count_sql, params_from_iter(values.clone()), |row| {
                row.get(0)
            })?;

        let (sort_expression, sort_name, numeric) = sort_expression(query.sort);
        if let Some(cursor_text) = query.cursor.as_deref() {
            let cursor = decode_cursor(cursor_text)?;
            if cursor.sort != sort_name || cursor.direction != direction_name(query.direction) {
                return Err(AppError::invalid(
                    "cursor",
                    "The cursor does not match this query",
                ));
            }
            let comparison = match query.direction {
                SortDirection::Asc => ">",
                SortDirection::Desc => "<",
            };
            conditions.push(format!(
                "({sort_expression} {comparison} ? OR ({sort_expression} = ? AND g.id {comparison} ?))"
            ));
            match (numeric, cursor.value) {
                (true, CursorValue::Integer(value)) => {
                    values.extend([
                        Value::Integer(value),
                        Value::Integer(value),
                        Value::Text(cursor.id),
                    ]);
                }
                (false, CursorValue::Text(value)) => {
                    values.extend([
                        Value::Text(value.clone()),
                        Value::Text(value),
                        Value::Text(cursor.id),
                    ]);
                }
                _ => return Err(AppError::invalid("cursor", "The cursor value is invalid")),
            }
        }

        let direction = direction_name(query.direction);
        let sql = format!(
            "SELECT {LIST_COLUMNS}, {sort_expression} AS sort_key FROM games g{} \
             ORDER BY {sort_expression} {direction}, g.id {direction} LIMIT ?",
            where_clause(&conditions)
        );
        values.push(Value::Integer((limit + 1) as i64));
        let mut statement = connection.prepare(&sql)?;
        let rows = statement.query_map(params_from_iter(values), |row| {
            Ok((map_list(row)?, row.get::<_, Value>(13)?))
        })?;
        let mut entries = rows.collect::<Result<Vec<_>, _>>()?;
        let has_more = entries.len() > limit;
        entries.truncate(limit);
        let next_cursor = if has_more {
            entries
                .last()
                .map(|(item, value)| {
                    encode_cursor(PageCursor {
                        sort: sort_name.to_owned(),
                        direction: direction.to_owned(),
                        value: if numeric {
                            CursorValue::Integer(value.as_i64().unwrap_or_default())
                        } else {
                            CursorValue::Text(value.as_str().unwrap_or_default().to_owned())
                        },
                        id: item.id.clone(),
                    })
                })
                .transpose()?
        } else {
            None
        };
        Ok(GamePage {
            items: entries.into_iter().map(|entry| entry.0).collect(),
            next_cursor,
            filtered_count: filtered_count as u64,
        })
    }

    pub fn stats(&self) -> AppResult<LibraryStats> {
        self.connect()?
            .query_row(
                "SELECT count(*),coalesce(sum(playtime_seconds),0) FROM games",
                [],
                |row| {
                    Ok(LibraryStats {
                        game_count: row.get::<_, i64>(0)? as u64,
                        total_playtime_seconds: row.get::<_, i64>(1)? as u64,
                    })
                },
            )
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
        delta_seconds: u64,
        last_played_at: i64,
    ) -> AppResult<u64> {
        let delta = to_i64(delta_seconds)?;
        self.connect()?.query_row(
            "UPDATE games SET playtime_seconds=playtime_seconds+?1,last_played_at=?2,updated_at=?2 WHERE id=?3 RETURNING playtime_seconds",
            params![delta, last_played_at, id],
            |row| row.get::<_, i64>(0),
        ).optional()?.map(|value| value as u64).ok_or_else(|| AppError::not_found("Game"))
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
                json(&overview.tags)?, json(&overview.platforms)?, overview.rating,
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
        self.connect()?.execute("DELETE FROM games", [])?;
        Ok(())
    }

    pub fn all_games(&self) -> AppResult<Vec<GameDetail>> {
        let connection = self.connect()?;
        let mut statement =
            connection.prepare(&format!("SELECT {DETAIL_COLUMNS} FROM games ORDER BY id"))?;
        Ok(statement
            .query_map([], map_detail)?
            .collect::<Result<Vec<_>, _>>()?)
    }

    pub fn import_bundle(
        &self,
        games: &[GameDetail],
        cache: &[VndbCacheRecord],
        policy: ConflictPolicy,
    ) -> AppResult<Vec<ImportResult>> {
        let mut connection = self.connect()?;
        let transaction = connection.transaction()?;
        let results = self.import_games_on(&transaction, games, policy)?;
        let accepted = games
            .iter()
            .zip(&results)
            .filter_map(|(game, result)| {
                (*result != ImportResult::Skipped).then_some(game.id.as_str())
            })
            .collect::<std::collections::HashSet<_>>();
        for item in cache
            .iter()
            .filter(|item| accepted.contains(item.game_id.as_str()))
        {
            self.set_cache_on(&transaction, item)?;
        }
        transaction.commit()?;
        Ok(results)
    }

    pub fn commit_migration(
        &self,
        games: &[GameDetail],
        cache: &[VndbCacheRecord],
        fingerprint: &str,
        source: &Path,
    ) -> AppResult<Vec<ImportResult>> {
        let mut connection = self.connect()?;
        let transaction = connection.transaction()?;
        let mut results =
            self.import_games_on(&transaction, games, ConflictPolicy::KeepExisting)?;
        for (game, result) in games.iter().zip(&mut results) {
            if *result == ImportResult::Skipped
                && game.cover_original.is_some()
                && transaction.execute(
                    "UPDATE games SET cover_source=?1,cover_provenance=?2,cover_original=?3,cover_320=?4,cover_640=?5 WHERE id=?6 AND cover_original IS NULL",
                    params![game.cover_source, game.cover_provenance, game.cover_original, game.cover_320, game.cover_640, game.id],
                )? > 0
            {
                *result = ImportResult::Replaced;
            }
        }
        let accepted = games
            .iter()
            .zip(&results)
            .filter_map(|(game, result)| {
                (*result == ImportResult::Imported).then_some(game.id.as_str())
            })
            .collect::<std::collections::HashSet<_>>();
        for item in cache
            .iter()
            .filter(|item| accepted.contains(item.game_id.as_str()))
        {
            self.set_cache_on(&transaction, item)?;
        }
        let imported = results
            .iter()
            .filter(|result| **result == ImportResult::Imported)
            .count() as u64;
        let skipped = results
            .iter()
            .filter(|result| **result == ImportResult::Skipped)
            .count() as u64;
        transaction.execute(
            "INSERT OR REPLACE INTO legacy_migrations(fingerprint,source,status,imported,skipped,completed_at) VALUES(?1,?2,'library_complete',?3,?4,?5)",
            params![fingerprint, source.to_string_lossy(), to_i64(imported)?, to_i64(skipped)?, OffsetDateTime::now_utc().unix_timestamp()],
        )?;
        transaction.commit()?;
        Ok(results)
    }

    fn import_games_on(
        &self,
        connection: &Connection,
        games: &[GameDetail],
        policy: ConflictPolicy,
    ) -> AppResult<Vec<ImportResult>> {
        let mut results = Vec::with_capacity(games.len());
        for source in games {
            let exists = connection
                .query_row("SELECT 1 FROM games WHERE id=?1", [&source.id], |_| Ok(()))
                .optional()?
                .is_some();
            let mut game = source.clone();
            let result = if exists {
                match policy {
                    ConflictPolicy::KeepExisting => ImportResult::Skipped,
                    ConflictPolicy::Replace => {
                        connection.execute("DELETE FROM games WHERE id=?1", [&game.id])?;
                        self.insert_detail(connection, &game)?;
                        ImportResult::Replaced
                    }
                    ConflictPolicy::ImportAsCopy => {
                        game.id = Uuid::new_v4().to_string();
                        self.insert_detail(connection, &game)?;
                        ImportResult::Imported
                    }
                }
            } else {
                self.insert_detail(connection, &game)?;
                ImportResult::Imported
            };
            results.push(result);
        }
        Ok(results)
    }

    fn insert_detail(&self, connection: &Connection, game: &GameDetail) -> AppResult<()> {
        connection.execute(&format!(
            "INSERT INTO games ({DETAIL_COLUMNS}) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,?15,?16,?17,?18,?19,?20,?21,?22,?23,?24,?25,?26,?27)"
        ), params![game.id,game.vndb_id,game.title,game.alternate_title,game.developer,game.description,
            game.release_date,game.executable_path,json(&game.launch_arguments)?,game.launch_in_japanese,
            json(&game.custom_tags)?,json(&game.remote_tags)?,json(&game.platforms)?,game.rating,
            game.cover_source,game.cover_provenance,game.cover_original,game.cover_320,game.cover_640,game.favorite,
            game.discord_disabled,game.discord_hide_cover,to_i64(game.playtime_seconds)?,game.last_played_at,
            game.date_added_at,game.updated_at,game.install_size_bytes.map(to_i64).transpose()?])?;
        Ok(())
    }

    fn set_cache_on(&self, connection: &Connection, item: &VndbCacheRecord) -> AppResult<()> {
        validate_section(&item.section)?;
        connection.execute(
            "INSERT INTO vndb_cache(game_id,section,schema_version,value,fetched_at) VALUES(?1,?2,1,?3,?4)
             ON CONFLICT(game_id,section) DO UPDATE SET schema_version=1,value=excluded.value,fetched_at=excluded.fetched_at",
            params![item.game_id, item.section, json(&item.value)?, item.fetched_at],
        )?;
        Ok(())
    }

    pub fn all_vndb_cache(&self) -> AppResult<Vec<VndbCacheRecord>> {
        let connection = self.connect()?;
        let mut statement = connection.prepare("SELECT game_id,section,value,fetched_at FROM vndb_cache WHERE schema_version=1 ORDER BY game_id,section")?;
        let rows = statement.query_map([], |row| {
            let text: String = row.get(2)?;
            let value = serde_json::from_str(&text).map_err(|error| {
                rusqlite::Error::FromSqlConversionFailure(
                    2,
                    rusqlite::types::Type::Text,
                    Box::new(error),
                )
            })?;
            Ok(VndbCacheRecord {
                game_id: row.get(0)?,
                section: row.get(1)?,
                value,
                fetched_at: row.get(3)?,
            })
        })?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    pub fn migration_completed(&self, fingerprint: &str) -> AppResult<bool> {
        Ok(self
            .connect()?
            .query_row(
                "SELECT 1 FROM legacy_migrations WHERE fingerprint=?1 AND status='completed'",
                [fingerprint],
                |_| Ok(()),
            )
            .optional()?
            .is_some())
    }

    pub fn migration_library_completed(&self, fingerprint: &str) -> AppResult<bool> {
        Ok(self.connect()?.query_row("SELECT 1 FROM legacy_migrations WHERE fingerprint=?1 AND status IN ('library_complete','completed')", [fingerprint], |_| Ok(())).optional()?.is_some())
    }

    pub fn finish_migration(&self, fingerprint: &str) -> AppResult<()> {
        changed(self.connect()?.execute("UPDATE legacy_migrations SET status='completed',completed_at=?2 WHERE fingerprint=?1", params![fingerprint, OffsetDateTime::now_utc().unix_timestamp()])?, "Migration")?;
        Ok(())
    }
}

const DETAIL_COLUMNS: &str = "id,vndb_id,title,alternate_title,developer,description,release_date,executable_path,launch_arguments,launch_in_japanese,custom_tags,remote_tags,platforms,rating,cover_source,cover_provenance,cover_original,cover_320,cover_640,favorite,discord_disabled,discord_hide_cover,playtime_seconds,last_played_at,date_added_at,updated_at,install_size_bytes";
const LIST_COLUMNS: &str = "g.id,g.vndb_id,g.title,g.alternate_title,g.developer,g.custom_tags,g.cover_320,g.cover_640,g.playtime_seconds,g.last_played_at,g.favorite,(g.executable_path IS NOT NULL),g.remote_tags";

fn map_detail(row: &Row<'_>) -> rusqlite::Result<GameDetail> {
    Ok(GameDetail {
        id: row.get(0)?,
        vndb_id: row.get(1)?,
        title: row.get(2)?,
        alternate_title: row.get(3)?,
        developer: row.get(4)?,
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
        running: false,
    })
}

fn map_list(row: &Row<'_>) -> rusqlite::Result<GameListItem> {
    let mut tags: Vec<String> = row_json(row, 5)?;
    tags.extend(row_json::<Vec<String>>(row, 12)?);
    Ok(GameListItem {
        id: row.get(0)?,
        vndb_id: row.get(1)?,
        title: row.get(2)?,
        alternate_title: row.get(3)?,
        developer: row.get(4)?,
        tags,
        cover_320: row.get(6)?,
        cover_640: row.get(7)?,
        playtime_seconds: row.get::<_, i64>(8)? as u64,
        last_played_at: row.get(9)?,
        favorite: row.get(10)?,
        executable_configured: row.get(11)?,
        running: false,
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

#[cfg(test)]
#[path = "db_acceptance_tests.rs"]
mod acceptance_tests;
