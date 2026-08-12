use crate::{
    error::{AppError, AppResult},
    models::{GameSort, LibraryFilter, SortDirection},
};
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use rusqlite::types::Value;
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;

#[derive(Debug, Deserialize, Serialize)]
pub(crate) struct PageCursor {
    pub sort: String,
    pub direction: String,
    pub value: CursorValue,
    pub id: String,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(tag = "type", content = "value", rename_all = "camelCase")]
pub(crate) enum CursorValue {
    Integer(i64),
    Text(String),
}

pub fn add_filter(filter: LibraryFilter, conditions: &mut Vec<String>, values: &mut Vec<Value>) {
    match filter {
        LibraryFilter::All => {}
        LibraryFilter::Recent => {
            conditions.push("g.last_played_at >= ?".into());
            values.push(Value::Integer(
                OffsetDateTime::now_utc().unix_timestamp() - 7 * 86_400,
            ));
        }
        LibraryFilter::Favorite => conditions.push("g.favorite=1".into()),
        LibraryFilter::HighPlaytime => conditions.push("g.playtime_seconds>60000".into()),
    }
}

pub fn add_search(search: &str, conditions: &mut Vec<String>, values: &mut Vec<Value>) {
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

pub fn where_clause(conditions: &[String]) -> String {
    if conditions.is_empty() {
        String::new()
    } else {
        format!(" WHERE {}", conditions.join(" AND "))
    }
}

pub fn sort_expression(sort: GameSort) -> (&'static str, &'static str, bool) {
    match sort {
        GameSort::LastPlayed => ("coalesce(g.last_played_at,-1)", "lastPlayed", true),
        GameSort::Title => ("g.title COLLATE NOCASE", "title", false),
        GameSort::Playtime => ("g.playtime_seconds", "playtime", true),
        GameSort::DateAdded => ("g.date_added_at", "dateAdded", true),
        GameSort::ReleaseDate => ("coalesce(g.release_date,'')", "releaseDate", false),
    }
}

pub fn direction_name(direction: SortDirection) -> &'static str {
    match direction {
        SortDirection::Asc => "ASC",
        SortDirection::Desc => "DESC",
    }
}

pub fn encode_cursor(cursor: PageCursor) -> AppResult<String> {
    serde_json::to_vec(&cursor)
        .map(|bytes| URL_SAFE_NO_PAD.encode(bytes))
        .map_err(|_| AppError::new("database", "Could not create a paging cursor"))
}

pub fn decode_cursor(cursor: &str) -> AppResult<PageCursor> {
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

pub fn clean_optional(value: Option<&str>) -> Option<String> {
    value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
}

pub fn clean_vec(values: &[String]) -> Vec<String> {
    let mut result = Vec::new();
    for value in values.iter().map(|value| value.trim()) {
        if !value.is_empty() && !result.iter().any(|existing| existing == value) {
            result.push(value.to_owned());
        }
    }
    result
}

pub fn checked_i64(value: u64) -> AppResult<i64> {
    i64::try_from(value).map_err(|_| AppError::invalid("value", "The numeric value is too large"))
}
