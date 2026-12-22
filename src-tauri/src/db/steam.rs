use super::Database;
use crate::{error::AppResult, models::LinkedGame};
use std::collections::HashMap;

#[derive(Debug, Default)]
pub struct ImportIndex {
    pub by_steam_app: HashMap<u32, LinkedGame>,
    pub by_vndb: HashMap<String, LinkedGame>,
}

impl ImportIndex {
    pub fn existing(&self, app_id: u32, vndb_ids: &[&str]) -> Option<LinkedGame> {
        self.by_steam_app
            .get(&app_id)
            .or_else(|| vndb_ids.iter().find_map(|id| self.by_vndb.get(*id)))
            .cloned()
    }
}

impl Database {
    pub fn import_index(&self) -> AppResult<ImportIndex> {
        let connection = self.connect()?;
        let mut statement = connection
            .prepare("SELECT id,title,steam_app_id,vndb_id,hidden FROM games ORDER BY hidden,date_added_at,id")?;
        let rows = statement.query_map([], |row| {
            Ok((
                LinkedGame {
                    id: row.get(0)?,
                    title: row.get(1)?,
                    hidden: row.get(4)?,
                },
                row.get::<_, Option<u32>>(2)?,
                row.get::<_, Option<String>>(3)?,
            ))
        })?;
        let mut index = ImportIndex::default();
        for row in rows {
            let (game, app_id, vndb_id) = row?;
            if let Some(app_id) = app_id {
                index
                    .by_steam_app
                    .entry(app_id)
                    .or_insert_with(|| game.clone());
            }
            if let Some(vndb_id) = vndb_id {
                index.by_vndb.entry(vndb_id).or_insert(game);
            }
        }
        Ok(index)
    }

    pub fn steam_games_with_vndb_cover(&self) -> AppResult<Vec<(String, u32)>> {
        self.connect()?
            .prepare(
                "SELECT id,steam_app_id FROM games WHERE steam_app_id IS NOT NULL
                 AND cover_provenance='vndb' AND cover_source LIKE 'https://%.vndb.org/%'",
            )?
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?
            .collect::<Result<_, _>>()
            .map_err(Into::into)
    }
}

#[cfg(test)]
mod tests {
    use crate::{db::test_database, models::GameInput};

    #[test]
    fn existing_games_are_found_by_steam_app_or_vndb_id() {
        let db = test_database("steam-index");
        let steam = db
            .create_game(&GameInput {
                title: "Imported".into(),
                steam_app_id: Some(1340140),
                ..GameInput::default()
            })
            .unwrap();
        let manual = db
            .create_game(&GameInput {
                title: "Manual copy".into(),
                vndb_id: Some("v2002".into()),
                ..GameInput::default()
            })
            .unwrap();
        let index = db.import_index().unwrap();
        assert_eq!(index.existing(1340140, &[]).unwrap().id, steam.id);
        assert_eq!(
            index.existing(412830, &["v1", "v2002"]).unwrap().id,
            manual.id
        );
        assert!(index.existing(3418570, &["v1"]).is_none());
    }

    #[test]
    fn only_automatic_vndb_covers_of_steam_games_can_switch_to_steam() {
        const VNDB: &str = "https://t.vndb.org/cv/63/79663.jpg";
        const STEAM: &str = "https://shared.steamstatic.com/capsule.jpg";
        let db = test_database("steam-covers");
        let add = |app_id, source, provenance| {
            let game = db
                .create_game(&GameInput {
                    title: "Game".into(),
                    steam_app_id: app_id,
                    ..GameInput::default()
                })
                .unwrap();
            db.set_cover(&game.id, Some(source), provenance, None, None, None)
                .unwrap();
            game.id
        };
        let automatic = add(Some(1), VNDB, "vndb");
        add(Some(2), VNDB, "custom");
        add(Some(3), STEAM, "vndb");
        add(None, VNDB, "vndb");
        assert_eq!(
            db.steam_games_with_vndb_cover().unwrap(),
            vec![(automatic, 1)]
        );
    }
}
