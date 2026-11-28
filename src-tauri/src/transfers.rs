use crate::{
    assets::AssetStore,
    db::Database,
    error::AppResult,
    library::blocking,
    models::{ConflictPolicy, PackagePreview, TransferProgress, TransferReport},
    session::SessionManager,
};
use std::path::PathBuf;

mod package;

use package::{export_package_with_progress, import_package_with_progress, inspect_package};

#[derive(Clone, Debug)]
pub struct Transfers {
    db: Database,
    assets: AssetStore,
}

impl Transfers {
    pub fn new(db: Database, assets: AssetStore) -> Self {
        Self { db, assets }
    }

    pub async fn inspect(&self, path: PathBuf) -> AppResult<PackagePreview> {
        let db = self.db.clone();
        blocking(move || inspect_package(&path, &db)).await
    }

    pub async fn import<F>(
        &self,
        path: PathBuf,
        policy: ConflictPolicy,
        sessions: SessionManager,
        progress: F,
    ) -> AppResult<TransferReport>
    where
        F: FnMut(TransferProgress) -> AppResult<()> + Send + 'static,
    {
        self.with_asset_changes(move |db, assets| {
            import_package_with_progress(
                &path,
                &db,
                &assets,
                policy,
                |games| sessions.reserve_replacements(games),
                progress,
            )
        })
        .await
    }

    pub async fn export<F>(&self, path: PathBuf, progress: F) -> AppResult<()>
    where
        F: FnMut(TransferProgress) -> AppResult<()> + Send + 'static,
    {
        self.with_asset_changes(move |db, assets| {
            export_package_with_progress(&path, &db, &assets, progress).map(|_| ())
        })
        .await
    }

    async fn with_asset_changes<T: Send + 'static>(
        &self,
        task: impl FnOnce(Database, AssetStore) -> AppResult<T> + Send + 'static,
    ) -> AppResult<T> {
        let db = self.db.clone();
        let assets = self.assets.clone();
        let changes = assets.changes.clone().lock_owned().await;
        blocking(move || {
            let _changes = changes;
            task(db, assets)
        })
        .await
    }
}
