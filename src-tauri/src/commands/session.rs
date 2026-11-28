use crate::{app::AppState, error::AppResult, game_window, models::RunningGame};
use std::time::{Duration, Instant};
use tauri::State;

#[tauri::command]
pub async fn launch_game(state: State<'_, AppState>, game_id: String) -> AppResult<RunningGame> {
    state.sessions.launch(&game_id).await
}

#[tauri::command]
pub async fn wait_for_game_window(state: State<'_, AppState>, game_id: String) -> AppResult<bool> {
    let deadline = Instant::now() + GAME_WINDOW_TIMEOUT;
    while Instant::now() < deadline && state.sessions.is_running(&game_id) {
        if game_window::main_window_for(&state.sessions.process_ids(&game_id)).is_some() {
            return Ok(true);
        }
        tokio::time::sleep(GAME_WINDOW_POLL).await;
    }
    Ok(false)
}

const GAME_WINDOW_TIMEOUT: Duration = Duration::from_secs(30);
const GAME_WINDOW_POLL: Duration = Duration::from_millis(200);

#[tauri::command]
pub async fn stop_game(state: State<'_, AppState>, game_id: String) -> AppResult<()> {
    state.sessions.stop(&game_id).await
}

#[tauri::command]
pub fn list_running_games(state: State<'_, AppState>) -> Vec<RunningGame> {
    state.sessions.list()
}
