use super::{HISTORY_ENTRY, LimitedWriter, json_error, package_error, zip_error};
use crate::{error::AppResult, translator::models::GameTranslatorSettings};
use rusqlite::{Connection, params};
use serde::{Deserialize, Serialize};
use std::{
    collections::{HashMap, HashSet},
    fs::File,
    io::{BufRead, BufReader, Read, Write},
};
use time::OffsetDateTime;
use zip::ZipArchive;

const MAX_HISTORY_RECORD: u64 = 4 * 1024 * 1024;

#[derive(Deserialize, Serialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
enum HistoryRecord {
    Session {
        game_id: String,
        started_at: i64,
        ended_at: i64,
        seconds: i64,
    },
    Translator {
        game_id: String,
        settings: Box<GameTranslatorSettings>,
    },
}

pub(super) fn export_history(connection: &Connection, mut writer: impl Write) -> AppResult<()> {
    let mut sessions = connection.prepare(
        "SELECT game_id,started_at,ended_at,seconds FROM play_sessions ORDER BY game_id,started_at",
    )?;
    let mut rows = sessions.query([])?;
    while let Some(row) = rows.next()? {
        write_history_record(
            &mut writer,
            &HistoryRecord::Session {
                game_id: row.get(0)?,
                started_at: row.get(1)?,
                ended_at: row.get(2)?,
                seconds: row.get(3)?,
            },
        )?;
    }
    let mut settings =
        connection.prepare("SELECT game_id,settings FROM game_translator ORDER BY game_id")?;
    let mut rows = settings.query([])?;
    while let Some(row) = rows.next()? {
        let json: String = row.get(1)?;
        write_history_record(
            &mut writer,
            &HistoryRecord::Translator {
                game_id: row.get(0)?,
                settings: serde_json::from_str(&json).map_err(json_error)?,
            },
        )?;
    }
    Ok(())
}

fn write_history_record(writer: &mut impl Write, record: &HistoryRecord) -> AppResult<()> {
    let mut limited = LimitedWriter::new(writer, MAX_HISTORY_RECORD);
    serde_json::to_writer(&mut limited, record).map_err(json_error)?;
    limited.write_all(b"\n")?;
    Ok(())
}

pub(super) fn restore_history(
    archive: &mut ZipArchive<File>,
    connection: &Connection,
    remaps: &HashMap<String, String>,
    accepted: &HashSet<&str>,
) -> AppResult<()> {
    let entry = archive.by_name(HISTORY_ENTRY).map_err(zip_error)?;
    let size = entry.size();
    let mut history = BufReader::new(entry.take(size + 1));
    let mut line = Vec::new();
    let mut sessions = connection.prepare(
        "INSERT INTO play_sessions(game_id,started_at,ended_at,seconds) VALUES (?1,?2,?3,?4)",
    )?;
    let mut settings =
        connection.prepare("INSERT INTO game_translator(game_id,settings) VALUES (?1,?2)")?;
    let mut read = 0;
    loop {
        line.clear();
        let count = (&mut history)
            .take(MAX_HISTORY_RECORD + 1)
            .read_until(b'\n', &mut line)? as u64;
        if count == 0 {
            break;
        }
        read += count;
        if count > MAX_HISTORY_RECORD || read > size || !line.ends_with(b"\n") {
            return Err(package_error(
                "A package history record exceeds its size limit or is incomplete",
            ));
        }
        let record = serde_json::from_slice(&line).map_err(json_error)?;
        let original = match &record {
            HistoryRecord::Session { game_id, .. } | HistoryRecord::Translator { game_id, .. } => {
                game_id
            }
        };
        let game_id = remaps.get(original).unwrap_or(original);
        if !accepted.contains(game_id.as_str()) {
            continue;
        }
        match &record {
            HistoryRecord::Session {
                started_at,
                ended_at,
                seconds,
                ..
            } => {
                if *seconds < 0 || OffsetDateTime::from_unix_timestamp(*started_at).is_err() {
                    return Err(package_error("A package play session is invalid"));
                }
                sessions.execute(params![game_id, started_at, ended_at, seconds])?;
            }
            HistoryRecord::Translator {
                settings: value, ..
            } => {
                settings.execute(params![
                    game_id,
                    serde_json::to_string(&value).map_err(json_error)?
                ])?;
            }
        }
    }
    if read != size {
        return Err(package_error("The package history is incomplete"));
    }
    Ok(())
}
