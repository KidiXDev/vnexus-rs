use super::{Database, GameIdentity, map_game_identity, row_json};
use crate::{
    error::{AppError, AppResult},
    models::{GameListItem, GameListQuery, GamePage, GameSort, LibraryFilter, SortDirection},
};
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use rusqlite::{Row, params_from_iter, types::Value};
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;

impl Database {
    pub fn list_games(&self, query: &GameListQuery) -> AppResult<GamePage> {
        let connection = self.connect()?;
        if query.search.chars().count() > 200 {
            return Err(AppError::invalid(
                "search",
                "Search must contain at most 200 characters",
            ));
        }
        let limit = query.limit.clamp(1, 100) as usize;
        let visibility = if matches!(query.filter, LibraryFilter::Hidden) {
            "g.hidden=1"
        } else {
            "g.hidden=0"
        };
        let mut conditions = vec![visibility.to_owned()];
        let mut values = Vec::<Value>::new();
        add_filter(query.filter, &mut conditions, &mut values);
        add_search(&query.search, &mut conditions, &mut values);

        let filtered_count = if query.cursor.is_none() {
            let count_sql = format!("SELECT count(*) FROM games g{}", where_clause(&conditions));
            Some(
                connection.query_row(&count_sql, params_from_iter(values.clone()), |row| {
                    row.get::<_, i64>(0)
                })? as u64,
            )
        } else {
            None
        };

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
            Ok((map_list(row)?, row.get::<_, Value>("sort_key")?))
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
                        value: match (numeric, value) {
                            (true, Value::Integer(value)) => CursorValue::Integer(*value),
                            (false, Value::Text(value)) => CursorValue::Text(value.clone()),
                            _ => unreachable!("sort expressions return a stable SQLite type"),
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
            filtered_count,
        })
    }
}

const LIST_COLUMNS: &str = "g.id,g.vndb_id,g.title,g.alternate_title,g.developer,g.custom_tags,g.cover_320,g.cover_640,g.playtime_seconds,g.last_played_at,g.favorite,(g.executable_path IS NOT NULL),g.remote_tags,g.hidden,(g.steam_app_id IS NOT NULL)";

fn map_list(row: &Row<'_>) -> rusqlite::Result<GameListItem> {
    let mut tags: Vec<String> = row_json(row, 5)?;
    tags.extend(row_json::<Vec<String>>(row, 12)?);
    let GameIdentity {
        id,
        vndb_id,
        title,
        alternate_title,
        developer,
    } = map_game_identity(row)?;
    Ok(GameListItem {
        id,
        vndb_id,
        title,
        alternate_title,
        developer,
        tags,
        cover_320: row.get(6)?,
        cover_640: row.get(7)?,
        playtime_seconds: row.get::<_, i64>(8)? as u64,
        last_played_at: row.get(9)?,
        favorite: row.get(10)?,
        hidden: row.get(13)?,
        executable_configured: row.get(11)?,
        steam: row.get(14)?,
        running: false,
    })
}

#[derive(Debug, Deserialize, Serialize)]
struct PageCursor {
    sort: String,
    direction: String,
    value: CursorValue,
    id: String,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(tag = "type", content = "value", rename_all = "camelCase")]
enum CursorValue {
    Integer(i64),
    Text(String),
}

fn add_filter(filter: LibraryFilter, conditions: &mut Vec<String>, values: &mut Vec<Value>) {
    match filter {
        LibraryFilter::All | LibraryFilter::Hidden => {}
        LibraryFilter::Recent => {
            conditions.push("g.last_played_at >= ?".into());
            values.push(Value::Integer(
                OffsetDateTime::now_utc().unix_timestamp() - 7 * 86_400,
            ));
        }
        LibraryFilter::Favorite => conditions.push("g.favorite=1".into()),
        LibraryFilter::Steam => conditions.push("g.steam_app_id IS NOT NULL".into()),
        LibraryFilter::HighPlaytime => conditions.push("g.playtime_seconds>60000".into()),
    }
}

fn add_search(search: &str, conditions: &mut Vec<String>, values: &mut Vec<Value>) {
    let search = search.trim();
    if search.is_empty() {
        return;
    }
    if search.chars().count() >= 3 {
        conditions.push("g.rowid IN (SELECT rowid FROM games_fts WHERE games_fts MATCH ?)".into());
        values.push(Value::Text(format!("\"{}\"", search.replace('"', "\"\""))));
    } else {
        let escaped = search
            .replace('\\', "\\\\")
            .replace('%', "\\%")
            .replace('_', "\\_");
        conditions.push("(g.title LIKE ? ESCAPE '\\' OR g.alternate_title LIKE ? ESCAPE '\\' OR g.developer LIKE ? ESCAPE '\\' OR g.custom_tags LIKE ? ESCAPE '\\' OR g.remote_tags LIKE ? ESCAPE '\\')".into());
        let value = Value::Text(format!("%{escaped}%"));
        values.extend([
            value.clone(),
            value.clone(),
            value.clone(),
            value.clone(),
            value,
        ]);
    }
}

fn where_clause(conditions: &[String]) -> String {
    format!(" WHERE {}", conditions.join(" AND "))
}

fn sort_expression(sort: GameSort) -> (&'static str, &'static str, bool) {
    match sort {
        GameSort::LastPlayed => ("coalesce(g.last_played_at,-1)", "lastPlayed", true),
        GameSort::Title => ("g.title COLLATE NOCASE", "title", false),
        GameSort::Playtime => ("g.playtime_seconds", "playtime", true),
        GameSort::DateAdded => ("g.date_added_at", "dateAdded", true),
        GameSort::ReleaseDate => ("coalesce(g.release_date,'')", "releaseDate", false),
    }
}

fn direction_name(direction: SortDirection) -> &'static str {
    match direction {
        SortDirection::Asc => "ASC",
        SortDirection::Desc => "DESC",
    }
}

fn encode_cursor(cursor: PageCursor) -> AppResult<String> {
    serde_json::to_vec(&cursor)
        .map(|bytes| URL_SAFE_NO_PAD.encode(bytes))
        .map_err(|_| AppError::new("database", "Could not create a paging cursor"))
}

fn decode_cursor(cursor: &str) -> AppResult<PageCursor> {
    if cursor.len() > 4_096 {
        return Err(AppError::invalid(
            "cursor",
            "The paging cursor is too large",
        ));
    }
    let bytes = URL_SAFE_NO_PAD
        .decode(cursor)
        .map_err(|_| AppError::invalid("cursor", "The paging cursor is invalid"))?;
    serde_json::from_slice(&bytes)
        .map_err(|_| AppError::invalid("cursor", "The paging cursor is invalid"))
}
