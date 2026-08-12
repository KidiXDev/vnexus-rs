use super::{AppState, background, save_config};
use crate::{
    error::{AppError, AppResult},
    models::{
        ConflictPolicy, LegacyMigrationPreview, PackagePreview, TransferProgress, TransferReport,
    },
};
use std::path::PathBuf;
use tauri::{State, ipc::Channel};

#[tauri::command]
pub async fn detect_legacy_library(
    state: State<'_, AppState>,
) -> AppResult<LegacyMigrationPreview> {
    let dismissed_fingerprint = state
        .config
        .read()
        .expect("config lock poisoned")
        .legacy_prompt_dismissed
        .clone();
    state.transfers.detect(dismissed_fingerprint).await
}

#[tauri::command]
pub async fn migrate_legacy_library(
    state: State<'_, AppState>,
    source_dir: Option<String>,
    progress: Channel<TransferProgress>,
) -> AppResult<TransferReport> {
    let report = state
        .transfers
        .migrate(source_dir, move |value| {
            progress
                .send(value)
                .map_err(|_| AppError::new("io", "The migration was cancelled"))
        })
        .await?;
    let store = state.config_store.clone();
    let loaded = background(move || store.load()).await?;
    *state.config.write().expect("config lock poisoned") = loaded.config;
    *state
        .config_warning
        .write()
        .expect("config warning lock poisoned") = loaded.warning;
    Ok(report)
}

#[tauri::command]
pub async fn dismiss_legacy_prompt(state: State<'_, AppState>, permanent: bool) -> AppResult<()> {
    if permanent {
        let fingerprint = state.transfers.fingerprint().await?;
        let mut config = state.config.read().expect("config lock poisoned").clone();
        config.legacy_prompt_dismissed = fingerprint;
        save_config(&state, config).await?;
    }
    Ok(())
}

#[tauri::command]
pub async fn inspect_library_package(
    state: State<'_, AppState>,
    path: String,
) -> AppResult<PackagePreview> {
    state.transfers.inspect(PathBuf::from(path)).await
}

#[tauri::command]
pub async fn import_library_package(
    state: State<'_, AppState>,
    path: String,
    policy: ConflictPolicy,
    progress: Channel<TransferProgress>,
) -> AppResult<TransferReport> {
    let busy_game_ids = state
        .sessions
        .list()
        .into_iter()
        .map(|game| game.game_id)
        .collect();
    state
        .transfers
        .import(PathBuf::from(path), policy, busy_game_ids, move |value| {
            progress
                .send(value)
                .map_err(|_| AppError::new("io", "The package import was cancelled"))
        })
        .await
}

#[tauri::command]
pub async fn export_library_package(
    state: State<'_, AppState>,
    path: String,
    progress: Channel<TransferProgress>,
) -> AppResult<()> {
    state
        .transfers
        .export(PathBuf::from(path), move |value| {
            progress
                .send(value)
                .map_err(|_| AppError::new("io", "The package export was cancelled"))
        })
        .await
}
