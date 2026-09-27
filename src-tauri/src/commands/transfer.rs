use super::AppState;
use crate::{
    error::{AppError, AppResult},
    models::{ConflictPolicy, PackagePreview, TransferProgress, TransferReport},
};
use std::path::PathBuf;
use tauri::{State, ipc::Channel};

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
