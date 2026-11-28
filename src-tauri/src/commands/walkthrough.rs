use crate::{
    app::{AppState, background},
    error::{AppError, AppResult},
    models::{Walkthrough, WalkthroughPage},
    translator::{models::language_name, providers},
};
use tauri::State;

#[tauri::command]
pub async fn find_walkthrough(
    state: State<'_, AppState>,
    game_id: String,
) -> AppResult<Option<Walkthrough>> {
    let library = state.library.clone();
    let game = background(move || library.get(&game_id)).await?;
    let titles: Vec<&str> = [game.alternate_title.as_deref(), Some(game.title.as_str())]
        .into_iter()
        .flatten()
        .collect();
    state.walkthroughs.find(&titles).await
}

#[tauri::command]
pub async fn get_walkthrough_page(
    state: State<'_, AppState>,
    url: String,
) -> AppResult<WalkthroughPage> {
    state.walkthroughs.page(&url).await
}

#[tauri::command]
pub async fn translate_walkthrough(texts: Vec<String>, target: String) -> AppResult<Vec<String>> {
    if target == "ja" || language_name(&target).is_none() {
        return Err(AppError::invalid("target", "Choose a translation language"));
    }
    if texts.len() > 4096
        || texts.iter().map(String::len).sum::<usize>() > 256 * 1024
        || texts
            .iter()
            .any(|text| text.is_empty() || text.len() > 8 * 1024)
    {
        return Err(AppError::invalid(
            "texts",
            "This walkthrough is too large to translate",
        ));
    }
    let client = providers::client()?;
    let mut translated = Vec::with_capacity(texts.len());
    for batch in texts.chunks(32) {
        let escaped: Vec<String> = batch
            .iter()
            .map(|text| {
                text.replace('&', "&amp;")
                    .replace('<', "&lt;")
                    .replace('>', "&gt;")
            })
            .collect();
        translated.extend(providers::google_batch(&client, &escaped, "ja", &target).await?);
    }
    Ok(translated)
}

#[cfg(test)]
mod tests {
    use super::translate_walkthrough;

    #[tokio::test]
    async fn walkthrough_translation_validates_inputs_before_sending() {
        let unsupported = translate_walkthrough(vec![], "unknown".to_owned())
            .await
            .unwrap_err();
        assert_eq!(unsupported.field.as_deref(), Some("target"));

        let oversized = translate_walkthrough(vec!["あ".repeat(4096)], "id".to_owned())
            .await
            .unwrap_err();
        assert_eq!(oversized.field.as_deref(), Some("texts"));
    }
}
