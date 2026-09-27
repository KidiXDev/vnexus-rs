use crate::{
    assets::AssetStore,
    db::Database,
    error::AppResult,
    library::blocking,
    models::{ConflictPolicy, PackagePreview, TransferProgress, TransferReport},
    packages::{export_package_with_progress, import_package_with_progress, inspect_package},
};
use std::{collections::HashSet, path::PathBuf};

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
        busy_game_ids: HashSet<String>,
        progress: F,
    ) -> AppResult<TransferReport>
    where
        F: FnMut(TransferProgress) -> AppResult<()> + Send + 'static,
    {
        let db = self.db.clone();
        let assets = self.assets.clone();
        blocking(move || {
            import_package_with_progress(&path, &db, &assets, policy, &busy_game_ids, progress)
        })
        .await
    }

    pub async fn export<F>(&self, path: PathBuf, progress: F) -> AppResult<()>
    where
        F: FnMut(TransferProgress) -> AppResult<()> + Send + 'static,
    {
        let db = self.db.clone();
        let assets = self.assets.clone();
        blocking(move || export_package_with_progress(&path, &db, &assets, progress).map(|_| ()))
            .await
    }
}
