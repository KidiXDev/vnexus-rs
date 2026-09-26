use crate::error::AppResult;
use rusqlite::{Connection, OptionalExtension};

const SCHEMA_VERSION: i64 = 5;

pub fn initialize(connection: &Connection) -> AppResult<()> {
    // ponytail: FTS rowids mirror games.rowid; rebuild FTS before adding VACUUM support.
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
            install_size_bytes INTEGER CHECK(install_size_bytes IS NULL OR install_size_bytes >= 0),
            walkthrough_url TEXT
        );
        CREATE INDEX IF NOT EXISTS games_vndb_id ON games(vndb_id);
        CREATE INDEX IF NOT EXISTS games_title ON games(title COLLATE NOCASE, id);
        CREATE INDEX IF NOT EXISTS games_playtime ON games(playtime_seconds, id);
        CREATE INDEX IF NOT EXISTS games_last_played ON games(last_played_at, id);
        CREATE INDEX IF NOT EXISTS games_last_played_sort ON games(coalesce(last_played_at,-1), id);
        CREATE INDEX IF NOT EXISTS games_date_added ON games(date_added_at, id);
        DROP INDEX IF EXISTS games_release_date;
        CREATE INDEX IF NOT EXISTS games_release_date_sort ON games(coalesce(release_date,''), id);
        CREATE TABLE IF NOT EXISTS vndb_cache (
            game_id TEXT NOT NULL REFERENCES games(id) ON DELETE CASCADE,
            section TEXT NOT NULL CHECK(section IN ('overview','screenshots','characters')),
            schema_version INTEGER NOT NULL DEFAULT 1,
            value TEXT NOT NULL CHECK(json_valid(value)),
            fetched_at INTEGER NOT NULL,
            PRIMARY KEY(game_id, section)
        );
        CREATE TABLE IF NOT EXISTS play_sessions (
            game_id TEXT NOT NULL REFERENCES games(id) ON DELETE CASCADE,
            started_at INTEGER NOT NULL,
            ended_at INTEGER NOT NULL,
            seconds INTEGER NOT NULL CHECK(seconds >= 0),
            PRIMARY KEY(game_id, started_at)
        );
        CREATE INDEX IF NOT EXISTS play_sessions_started ON play_sessions(started_at);
        CREATE TABLE IF NOT EXISTS game_translator (
            game_id TEXT PRIMARY KEY REFERENCES games(id) ON DELETE CASCADE,
            settings TEXT NOT NULL CHECK(json_valid(settings))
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
            INSERT INTO games_fts(rowid,game_id,title,alternate_title,developer,tags)
            VALUES(new.rowid,new.id,new.title,coalesce(new.alternate_title,''),new.developer,new.custom_tags || ' ' || new.remote_tags);
        END;
        DROP TRIGGER IF EXISTS games_fts_update;
        CREATE TRIGGER games_fts_update AFTER UPDATE OF title,alternate_title,developer,custom_tags,remote_tags ON games BEGIN
            DELETE FROM games_fts WHERE rowid=old.rowid;
            INSERT INTO games_fts(rowid,game_id,title,alternate_title,developer,tags)
            VALUES(new.rowid,new.id,new.title,coalesce(new.alternate_title,''),new.developer,new.custom_tags || ' ' || new.remote_tags);
        END;
        DROP TRIGGER IF EXISTS games_fts_delete;
        CREATE TRIGGER games_fts_delete AFTER DELETE ON games BEGIN
            DELETE FROM games_fts WHERE rowid=old.rowid;
        END;",
    )?;
    add_missing_column(
        connection,
        "cover_provenance",
        "TEXT NOT NULL DEFAULT 'none' CHECK(cover_provenance IN ('none','custom','vndb'))",
    )?;
    add_missing_column(connection, "walkthrough_url", "TEXT")?;
    if previous_version < 4 {
        connection.execute_batch(
            "BEGIN IMMEDIATE;
             DROP TRIGGER IF EXISTS games_fts_insert;
             DROP TRIGGER IF EXISTS games_fts_update;
             DROP TRIGGER IF EXISTS games_fts_delete;
             DROP TABLE IF EXISTS games_fts;
             CREATE VIRTUAL TABLE games_fts USING fts5(
                game_id UNINDEXED, title, alternate_title, developer, tags, tokenize='trigram'
             );
             INSERT INTO games_fts(rowid,game_id,title,alternate_title,developer,tags)
             SELECT rowid,id,title,coalesce(alternate_title,''),developer,custom_tags || ' ' || remote_tags FROM games;
             CREATE TRIGGER games_fts_insert AFTER INSERT ON games BEGIN
                INSERT INTO games_fts(rowid,game_id,title,alternate_title,developer,tags)
                VALUES(new.rowid,new.id,new.title,coalesce(new.alternate_title,''),new.developer,new.custom_tags || ' ' || new.remote_tags);
             END;
             CREATE TRIGGER games_fts_update AFTER UPDATE OF title,alternate_title,developer,custom_tags,remote_tags ON games BEGIN
                DELETE FROM games_fts WHERE rowid=old.rowid;
                INSERT INTO games_fts(rowid,game_id,title,alternate_title,developer,tags)
                VALUES(new.rowid,new.id,new.title,coalesce(new.alternate_title,''),new.developer,new.custom_tags || ' ' || new.remote_tags);
             END;
             CREATE TRIGGER games_fts_delete AFTER DELETE ON games BEGIN
                DELETE FROM games_fts WHERE rowid=old.rowid;
             END;
             PRAGMA user_version=4;
             COMMIT;",
        )?;
    }
    if previous_version < 5 {
        connection.execute(
            "UPDATE games SET rating = CASE WHEN rating <= 100 THEN rating / 10.0 END WHERE rating > 10",
            [],
        )?;
    }
    connection.pragma_update(None, "user_version", SCHEMA_VERSION)?;
    Ok(())
}

fn add_missing_column(connection: &Connection, name: &str, definition: &str) -> AppResult<()> {
    let exists = connection
        .query_row(
            "SELECT 1 FROM pragma_table_info('games') WHERE name=?1",
            [name],
            |_| Ok(()),
        )
        .optional()?
        .is_some();
    if !exists {
        connection.execute(
            &format!("ALTER TABLE games ADD COLUMN {name} {definition}"),
            [],
        )?;
    }
    Ok(())
}
