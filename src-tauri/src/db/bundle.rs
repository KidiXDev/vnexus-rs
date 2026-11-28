use super::{DETAIL_COLUMNS, Database, VndbCacheRecord, insert_game_sql, map_detail};
use crate::{
    error::AppResult,
    models::{ConflictPolicy, GameDetail},
};
use rusqlite::{Connection, OptionalExtension, TransactionBehavior};
use std::collections::HashSet;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ImportResult {
    Imported,
    Replaced,
    Skipped,
}

impl Database {
    pub(crate) fn all_games(connection: &Connection) -> AppResult<Vec<GameDetail>> {
        let mut statement =
            connection.prepare(&format!("SELECT {DETAIL_COLUMNS} FROM games ORDER BY id"))?;
        Ok(statement
            .query_map([], map_detail)?
            .collect::<Result<Vec<_>, _>>()?)
    }

    pub(crate) fn import_bundle(
        &self,
        games: &[GameDetail],
        cache: &[VndbCacheRecord],
        policy: ConflictPolicy,
        has_history: bool,
        restore_history: impl FnOnce(&Connection, &HashSet<&str>) -> AppResult<()>,
    ) -> AppResult<Vec<ImportResult>> {
        let mut connection = self.connect()?;
        let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let mut results = Vec::with_capacity(games.len());
        let mut accepted = HashSet::with_capacity(games.len());
        let sql = insert_game_sql(policy, has_history);
        let mut write_game = transaction.prepare(&sql)?;
        let mut existing = transaction.prepare("SELECT 1 FROM games WHERE id=?1")?;
        let mut clear_cache = transaction.prepare("DELETE FROM vndb_cache WHERE game_id=?1")?;
        let mut clear_sessions =
            transaction.prepare("DELETE FROM play_sessions WHERE game_id=?1")?;
        let mut clear_settings =
            transaction.prepare("DELETE FROM game_translator WHERE game_id=?1")?;
        for game in games {
            let exists = existing
                .query_row([&game.id], |_| Ok(()))
                .optional()?
                .is_some();
            if exists && !matches!(policy, ConflictPolicy::Replace) {
                results.push(ImportResult::Skipped);
                continue;
            }
            Self::insert_detail(&mut write_game, game)?;
            accepted.insert(game.id.as_str());
            results.push(if exists {
                ImportResult::Replaced
            } else {
                ImportResult::Imported
            });
            if exists {
                clear_cache.execute([&game.id])?;
                if has_history {
                    clear_sessions.execute([&game.id])?;
                    clear_settings.execute([&game.id])?;
                }
            }
        }
        drop((
            write_game,
            existing,
            clear_cache,
            clear_sessions,
            clear_settings,
        ));
        for item in cache
            .iter()
            .filter(|item| accepted.contains(item.game_id.as_str()))
        {
            self.set_cache_on(&transaction, item)?;
        }
        restore_history(&transaction, &accepted)?;
        transaction.commit()?;
        Ok(results)
    }
}
