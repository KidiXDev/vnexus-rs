use crate::{
    app::{AppState, background},
    error::{AppError, AppResult},
    models::{Walkthrough, WalkthroughLine, WalkthroughPage},
    translator::{models::language_name, providers},
};
use std::collections::{HashMap, HashSet};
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

pub async fn translate_page(
    mut page: WalkthroughPage,
    target: String,
) -> AppResult<WalkthroughPage> {
    let originals = japanese_texts(&mut page);
    if originals.is_empty() {
        return Ok(page);
    }
    let translated = translate_walkthrough(originals.clone(), target).await?;
    apply_translations(&mut page, originals.into_iter().zip(translated).collect());
    Ok(page)
}

fn is_japanese(c: char) -> bool {
    matches!(c,
        '\u{3040}'..='\u{30FF}'
        | '\u{31F0}'..='\u{31FF}'
        | '\u{3400}'..='\u{4DBF}'
        | '\u{4E00}'..='\u{9FFF}'
        | '\u{F900}'..='\u{FAFF}'
        | '\u{FF66}'..='\u{FF9F}'
        | '\u{20000}'..='\u{2FA1F}')
}

fn page_texts(page: &mut WalkthroughPage) -> impl Iterator<Item = &mut String> {
    let spans = page
        .tables
        .iter_mut()
        .flat_map(|table| table.rows.iter_mut().flatten())
        .flat_map(|cell| cell.lines.iter_mut())
        .flat_map(|line| match line {
            WalkthroughLine::Text { spans, .. } => spans.as_mut_slice(),
            _ => Default::default(),
        })
        .map(|span| &mut span.text);
    std::iter::once(&mut page.title).chain(spans)
}

fn japanese_texts(page: &mut WalkthroughPage) -> Vec<String> {
    let mut seen = HashSet::new();
    page_texts(page)
        .map(|text| text.trim().to_owned())
        .filter(|text| text.chars().any(is_japanese) && seen.insert(text.clone()))
        .collect()
}

fn apply_translations(page: &mut WalkthroughPage, translations: HashMap<String, String>) {
    for text in page_texts(page) {
        if let Some(replacement) = translations
            .get(text.trim())
            .map(|translated| translated.trim())
            .filter(|translated| !translated.is_empty())
        {
            *text = text.replacen(text.trim(), replacement, 1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{apply_translations, japanese_texts, translate_walkthrough};
    use crate::models::{
        WalkthroughCell, WalkthroughLine, WalkthroughPage, WalkthroughSpan, WalkthroughTable,
    };

    fn span(text: &str) -> WalkthroughSpan {
        WalkthroughSpan {
            text: text.to_owned(),
            bold: false,
            tone: None,
            href: None,
        }
    }

    #[test]
    fn page_translation_dedupes_japanese_and_keeps_spacing() {
        let cell = WalkthroughCell {
            header: false,
            centered: false,
            col_span: 1,
            row_span: 1,
            lines: vec![
                WalkthroughLine::Text {
                    spans: vec![span("  セーブ  "), span("Save 01"), span("セーブ")],
                    choice: true,
                },
                WalkthroughLine::Rule,
            ],
        };
        let mut page = WalkthroughPage {
            url: "https://seiya-saiga.com/game/a/b.html".to_owned(),
            title: "攻略".to_owned(),
            tables: vec![WalkthroughTable {
                rows: vec![vec![cell]],
            }],
        };
        assert_eq!(japanese_texts(&mut page), ["攻略", "セーブ"]);
        apply_translations(
            &mut page,
            [("攻略", "Guide"), ("セーブ", " Save ")]
                .into_iter()
                .map(|(from, to)| (from.to_owned(), to.to_owned()))
                .collect(),
        );
        assert_eq!(page.title, "Guide");
        let WalkthroughLine::Text { spans, .. } = &page.tables[0].rows[0][0].lines[0] else {
            panic!("expected a text line");
        };
        let texts: Vec<&str> = spans.iter().map(|span| span.text.as_str()).collect();
        assert_eq!(texts, ["  Save  ", "Save 01", "Save"]);
    }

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
