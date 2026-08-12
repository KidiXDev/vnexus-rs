use crate::{
    assets::AssetStore,
    config::ConfigStore,
    db::Database,
    error::AppResult,
    library::blocking,
    migration::{LegacyPaths, detect_legacy, legacy_fingerprint, migrate_legacy_with_progress},
    models::{
        ConflictPolicy, LegacyMigrationPreview, PackagePreview, TransferProgress, TransferReport,
    },
    packages::{export_package_with_progress, import_package_with_progress, inspect_package},
};
use std::{collections::HashSet, path::PathBuf};

#[derive(Clone, Debug)]
pub struct Transfers {
    db: Database,
    assets: AssetStore,
    config_store: ConfigStore,
    legacy: LegacyPaths,
}

impl Transfers {
    pub fn new(
        db: Database,
        assets: AssetStore,
        config_store: ConfigStore,
        legacy: LegacyPaths,
    ) -> Self {
        Self {
            db,
            assets,
            config_store,
            legacy,
        }
    }

    pub async fn detect(
        &self,
        dismissed_fingerprint: Option<String>,
    ) -> AppResult<LegacyMigrationPreview> {
        let paths = self.legacy.clone();
        let db = self.db.clone();
        blocking(move || {
            let dismissed = legacy_fingerprint(&paths)?
                .is_some_and(|fingerprint| Some(fingerprint) == dismissed_fingerprint);
            detect_legacy(&paths, &db, dismissed)
        })
        .await
    }

    pub async fn fingerprint(&self) -> AppResult<Option<String>> {
        let paths = self.legacy.clone();
        blocking(move || legacy_fingerprint(&paths)).await
    }

    pub async fn migrate<F>(
        &self,
        source_dir: Option<String>,
        progress: F,
    ) -> AppResult<TransferReport>
    where
        F: FnMut(TransferProgress) -> AppResult<()> + Send + 'static,
    {
        let paths = source_dir.map_or_else(|| self.legacy.clone(), LegacyPaths::from_root);
        let db = self.db.clone();
        let assets = self.assets.clone();
        let config = self.config_store.clone();
        blocking(move || migrate_legacy_with_progress(&paths, &db, &assets, &config, progress))
            .await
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
