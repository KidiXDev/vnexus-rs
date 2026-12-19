use crate::{
    app::{AppState, background},
    error::{AppError, AppResult},
    models::SteamCandidate,
    steam,
};
use tauri::State;

#[tauri::command]
pub async fn scan_steam_library(state: State<'_, AppState>) -> AppResult<Vec<SteamCandidate>> {
    let apps = background(|| {
        let steam_path = steam::steam_path()
            .ok_or_else(|| AppError::new("steam_not_found", "Steam was not found"))?;
        Ok(steam::installed_apps(&steam_path))
    })
    .await?;
    let app_ids: Vec<u32> = apps.iter().map(|app| app.app_id).collect();
    let mut matches = state.vndb.releases_by_steam_ids(&app_ids).await?;
    let library = state.library.clone();
    background(move || {
        let index = library.import_index()?;
        Ok(apps
            .into_iter()
            .filter_map(|app| {
                let vns = matches.remove(&app.app_id)?;
                let vndb_ids: Vec<&str> = vns.iter().map(|vn| vn.vndb_id.as_str()).collect();
                let existing = index.existing(app.app_id, &vndb_ids);
                if existing.as_ref().is_some_and(|game| game.hidden) {
                    return None;
                }
                let folder_name = app
                    .install_dir
                    .file_name()
                    .map(|name| name.to_string_lossy().into_owned())
                    .unwrap_or_default();
                let guess = steam::detect_executable(&app.install_dir, &[&folder_name, &app.name]);
                Some(SteamCandidate {
                    existing,
                    app_id: app.app_id,
                    name: app.name,
                    install_dir: app.install_dir.to_string_lossy().into_owned(),
                    executable_uncertain: guess.as_ref().is_some_and(|guess| guess.uncertain),
                    executable_path: guess.map(|guess| guess.path.to_string_lossy().into_owned()),
                    size_on_disk: app.size_on_disk,
                    vns,
                })
            })
            .collect())
    })
    .await
}
