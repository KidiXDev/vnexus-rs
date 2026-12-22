use super::{Library, blocking};
use crate::{error::AppResult, steam};

impl Library {
    pub async fn steam_cover(&self, app_id: Option<u32>) -> AppResult<Option<String>> {
        let Some(app_id) = app_id else {
            return Ok(None);
        };
        Ok(steam::library_capsules(self.assets.client(), &[app_id])
            .await?
            .remove(&app_id))
    }

    pub async fn adopt_steam_covers(&self) -> AppResult<usize> {
        let db = self.db.clone();
        let games = blocking(move || db.steam_games_with_vndb_cover()).await?;
        let app_ids: Vec<u32> = games.iter().map(|(_, app_id)| *app_id).collect();
        let capsules = steam::library_capsules(self.assets.client(), &app_ids).await?;
        let mut adopted = 0;
        for (id, app_id) in games {
            let Some(url) = capsules.get(&app_id) else {
                continue;
            };
            match self.adopt_steam_cover(&id, app_id, url).await {
                Ok(true) => adopted += 1,
                Ok(false) => {}
                Err(error) => log::warn!("Steam cover for {id} could not be applied: {error}"),
            }
        }
        Ok(adopted)
    }

    async fn adopt_steam_cover(&self, id: &str, app_id: u32, url: &str) -> AppResult<bool> {
        let _changes = self.assets.changes.lock().await;
        let candidate = (id.to_owned(), app_id);
        let db = self.db.clone();
        if !blocking(move || Ok(db.steam_games_with_vndb_cover()?.contains(&candidate))).await? {
            return Ok(false);
        }
        let cover = self.assets.ingest_source(id, url).await?;
        let db = self.db.clone();
        let assets = self.assets.clone();
        let id = id.to_owned();
        blocking(move || {
            db.set_cover(
                &id,
                Some(&cover.source),
                "vndb",
                Some(&cover.original),
                Some(&cover.cover_320),
                Some(&cover.cover_640),
            )?;
            if let Err(error) =
                assets.prune_game(&id, &[&cover.original, &cover.cover_320, &cover.cover_640])
            {
                log::warn!("old cover cleanup failed: {error}");
            }
            Ok(true)
        })
        .await
    }
}
