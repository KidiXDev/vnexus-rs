use crate::{
    app::{AppState, background},
    error::AppResult,
    models::{PairedDevice, PairingCode, RemotePlayStatus},
};
use tauri::{AppHandle, Manager};

#[tauri::command]
pub async fn remote_play_status(app: AppHandle) -> AppResult<RemotePlayStatus> {
    background(move || app.state::<AppState>().remote_play.status()).await
}

#[tauri::command]
pub async fn remote_play_devices(app: AppHandle) -> AppResult<Vec<PairedDevice>> {
    background(move || app.state::<AppState>().remote_play.devices()).await
}

#[tauri::command]
pub async fn remote_play_forget_device(app: AppHandle, fingerprint: String) -> AppResult<()> {
    background(move || {
        app.state::<AppState>()
            .remote_play
            .forget_device(fingerprint)
    })
    .await
}

#[tauri::command]
pub async fn remote_play_start_pairing(app: AppHandle) -> AppResult<PairingCode> {
    background(move || app.state::<AppState>().remote_play.start_pairing()).await
}

#[tauri::command]
pub async fn remote_play_stop_pairing(app: AppHandle) -> AppResult<()> {
    background(move || {
        app.state::<AppState>().remote_play.stop_pairing();
        Ok(())
    })
    .await
}
