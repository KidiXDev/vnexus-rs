use super::Database;
use crate::{
    error::AppResult,
    models::{DailyPlaytime, GamePlaytime, LibraryStats, PlaySession, Statistics, TagPlaytime},
};
use rusqlite::{Connection, Params, Row};

const TOP_GAMES: i64 = 10;
const TOP_TAGS: i64 = 10;
const RECENT_SESSIONS: i64 = 8;

impl Database {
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

    // ponytail: sessions count toward the local day and hour they started in; split at midnight if long overnight sessions skew charts.
    pub fn statistics(&self, daily_since: i64) -> AppResult<Statistics> {
        let connection = self.connect()?;
        let (game_count, played_count, total_playtime_seconds) = connection.query_row(
            "SELECT count(*),count(*) FILTER (WHERE playtime_seconds>0),coalesce(sum(playtime_seconds),0) FROM games",
            [],
            |row| Ok((unsigned(row, 0)?, unsigned(row, 1)?, unsigned(row, 2)?)),
        )?;
        let (session_count, tracked_seconds, longest_session_seconds) = connection.query_row(
            "SELECT count(*),coalesce(sum(seconds),0),coalesce(max(seconds),0) FROM play_sessions",
            [],
            |row| Ok((unsigned(row, 0)?, unsigned(row, 1)?, unsigned(row, 2)?)),
        )?;
        Ok(Statistics {
            game_count,
            played_count,
            total_playtime_seconds,
            session_count,
            tracked_seconds,
            longest_session_seconds,
            daily: collect(
                &connection,
                "SELECT date(started_at,'unixepoch','localtime') AS day,sum(seconds)
                 FROM play_sessions WHERE started_at>=?1 GROUP BY day ORDER BY day",
                [daily_since],
                |row| {
                    Ok(DailyPlaytime {
                        date: row.get(0)?,
                        seconds: unsigned(row, 1)?,
                    })
                },
            )?,
            by_weekday: buckets(&connection, "%w", 7)?,
            by_hour: buckets(&connection, "%H", 24)?,
            top_games: collect(
                &connection,
                "SELECT id,title,cover_320,playtime_seconds FROM games
                 WHERE hidden=0 AND playtime_seconds>0 ORDER BY playtime_seconds DESC,title LIMIT ?1",
                [TOP_GAMES],
                |row| {
                    Ok(GamePlaytime {
                        game_id: row.get(0)?,
                        title: row.get(1)?,
                        cover_320: row.get(2)?,
                        playtime_seconds: unsigned(row, 3)?,
                    })
                },
            )?,
            top_tags: collect(
                &connection,
                "SELECT tag,count(*),sum(playtime_seconds) FROM (
                    SELECT DISTINCT g.id,g.playtime_seconds,tags.value AS tag
                    FROM games g,json_each(json_array(json(g.custom_tags),json(g.remote_tags))) lists,
                         json_each(lists.value) tags
                    WHERE g.playtime_seconds>0 AND trim(tags.value)<>''
                 ) GROUP BY tag ORDER BY sum(playtime_seconds) DESC,tag LIMIT ?1",
                [TOP_TAGS],
                |row| {
                    Ok(TagPlaytime {
                        tag: row.get(0)?,
                        game_count: unsigned(row, 1)?,
                        playtime_seconds: unsigned(row, 2)?,
                    })
                },
            )?,
            recent_sessions: collect(
                &connection,
                "SELECT s.game_id,g.title,g.cover_320,s.started_at,s.seconds
                 FROM play_sessions s JOIN games g ON g.id=s.game_id
                 WHERE g.hidden=0
                 ORDER BY s.started_at DESC LIMIT ?1",
                [RECENT_SESSIONS],
                |row| {
                    Ok(PlaySession {
                        game_id: row.get(0)?,
                        title: row.get(1)?,
                        cover_320: row.get(2)?,
                        started_at: row.get(3)?,
                        seconds: unsigned(row, 4)?,
                    })
                },
            )?,
        })
    }
}

fn buckets(connection: &Connection, format: &str, size: usize) -> AppResult<Vec<u64>> {
    let mut totals = vec![0; size];
    let rows = collect(
        connection,
        "SELECT CAST(strftime(?1,started_at,'unixepoch','localtime') AS INTEGER),sum(seconds)
         FROM play_sessions GROUP BY 1",
        [format],
        |row| Ok((unsigned(row, 0)?, unsigned(row, 1)?)),
    )?;
    for (bucket, seconds) in rows {
        if let Some(total) = totals.get_mut(bucket as usize) {
            *total = seconds;
        }
    }
    Ok(totals)
}

fn collect<T>(
    connection: &Connection,
    sql: &str,
    params: impl Params,
    map: impl FnMut(&Row<'_>) -> rusqlite::Result<T>,
) -> AppResult<Vec<T>> {
    let mut statement = connection.prepare(sql)?;
    statement
        .query_map(params, map)?
        .collect::<Result<_, _>>()
        .map_err(Into::into)
}

fn unsigned(row: &Row<'_>, index: usize) -> rusqlite::Result<u64> {
    Ok(row.get::<_, i64>(index)?.max(0) as u64)
}
