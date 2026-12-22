use super::*;
use crate::{db::Database, models::GameInput, walkthrough::WalkthroughFinder};
use uuid::Uuid;

fn temp(name: &str) -> PathBuf {
    std::env::temp_dir().join(format!("vnexus-companion-{name}-{}", Uuid::new_v4()))
}

fn database() -> Database {
    Database::open(temp("db").with_extension("sqlite3")).unwrap()
}

fn game(db: &Database, title: &str) -> GameDetail {
    db.create_game(&GameInput {
        title: title.into(),
        developer: "Dev".into(),
        ..GameInput::default()
    })
    .unwrap()
}

#[test]
fn unknown_methods_and_fields_are_refused() {
    for body in [
        json!({ "method": "game.delete", "id": "x" }),
        json!({ "method": "settings.get" }),
        json!({ "method": "game.get", "id": "x", "path": "C:/Windows" }),
        json!({ "id": "x" }),
        json!("library.list"),
    ] {
        let error = parse(body.clone()).unwrap_err();
        assert_eq!(error.code, "unsupported", "{body}");
    }
    assert!(matches!(
        parse(json!({ "method": "walkthrough.find", "gameId": "g" })).unwrap(),
        Request::WalkthroughFind { game_id } if game_id == "g"
    ));
    assert!(matches!(
        parse(json!({ "method": "library.list", "search": "ever", "filter": "favorite", "sort": "title" })).unwrap(),
        Request::LibraryList { search, filter: LibraryFilter::Favorite, sort: GameSort::Title, cursor: None, .. } if search == "ever"
    ));
    assert!(matches!(
        parse(json!({ "method": "game.cover", "id": "g", "size": "large" })).unwrap(),
        Request::GameCover { id, size: CoverSize::Large } if id == "g"
    ));
    assert!(matches!(
        parse(json!({ "method": "game.favorite", "id": "g", "favorite": true })).unwrap(),
        Request::GameFavorite { id, favorite: true } if id == "g"
    ));
    assert!(matches!(
        parse(json!({ "method": "vndb.overview", "vndbId": "v17" })).unwrap(),
        Request::VndbOverview { vndb_id } if vndb_id == "v17"
    ));
    assert!(matches!(
        parse(json!({ "method": "vndb.screenshots", "vndbId": "v17" })).unwrap(),
        Request::VndbScreenshots { vndb_id, refresh: false } if vndb_id == "v17"
    ));
    assert!(matches!(
        parse(json!({ "method": "vndb.characters", "vndbId": "v17", "refresh": true })).unwrap(),
        Request::VndbCharacters { vndb_id, refresh: true } if vndb_id == "v17"
    ));
    assert!(matches!(
        parse(json!({ "method": "walkthrough.translate", "url": "u", "target": "en" })).unwrap(),
        Request::WalkthroughTranslate { url, target } if url == "u" && target == "en"
    ));
    assert!(matches!(
        parse(json!({ "method": "magpie.toggle" })).unwrap(),
        Request::MagpieToggle
    ));
    assert!(matches!(
        parse(json!({ "method": "screenshot.take" })).unwrap(),
        Request::ScreenshotTake
    ));
}

#[test]
fn only_four_translator_actions_are_reachable() {
    for action in [
        "toggleTranslator",
        "togglePause",
        "retranslate",
        "toggleOverlay",
    ] {
        assert!(
            parse(json!({ "method": "translator.action", "action": action })).is_ok(),
            "{action}"
        );
    }
    for action in [
        "openHistory",
        "selectProcess",
        "magpieFullscreen",
        "copyOriginal",
        "resetContext",
    ] {
        assert!(
            parse(json!({ "method": "translator.action", "action": action })).is_err(),
            "{action}"
        );
    }
    assert_eq!(
        TranslatorAction::from(PhoneAction::ToggleOverlay),
        TranslatorAction::ToggleOverlay
    );
}

#[test]
fn library_items_and_details_are_slim() {
    let db = database();
    let created = game(&db, "Ever17");
    let page = db
        .list_games(&GameListQuery {
            cursor: None,
            limit: PAGE_SIZE,
            search: String::new(),
            filter: LibraryFilter::All,
            sort: GameSort::Title,
            direction: SortDirection::Asc,
        })
        .unwrap();
    let mut item = page.items[0].clone();
    item.cover_320 = Some("C:/data/covers/abc/0123abcd-320.webp".into());
    let slim = slim_item(&item, true);
    assert_eq!(
        slim,
        json!({
            "id": created.id,
            "title": "Ever17",
            "developer": "Dev",
            "coverKey": "0123abcd-320.webp",
            "running": true,
            "favorite": false,
            "steam": false,
            "playtimeSecs": 0,
            "lastPlayedAt": null,
        })
    );

    let detail = db.get_game(&created.id).unwrap();
    let slim = slim_detail(&detail, false, &VndbContentConfig::default());
    assert_eq!(slim["developer"], "Dev");
    assert_eq!(slim["missing"], false);
    assert_eq!(slim["steam"], false);
    assert_eq!(slim["favorite"], false);
    assert_eq!(slim["vndbContent"]["spoiler"], "none");
    assert!(slim.get("executablePath").is_none(), "paths stay on the PC");
}

#[test]
fn covers_are_read_only_from_the_covers_folder() {
    let root = temp("covers");
    let game_dir = root.join("game");
    std::fs::create_dir_all(&game_dir).unwrap();
    let cover = game_dir.join("feed-320.webp");
    std::fs::write(&cover, b"RIFFwebp").unwrap();
    let outside = temp("outside").with_extension("webp");
    std::fs::write(&outside, b"secret").unwrap();

    let read = read_cover(&root, cover.to_str());
    assert_eq!(read["key"], "feed-320.webp");
    assert_eq!(read["webpBase64"], STANDARD.encode(b"RIFFwebp"));
    assert_eq!(read_cover(&root, outside.to_str()), Value::Null);
    assert_eq!(
        read_cover(&root, game_dir.join("../../outside.webp").to_str()),
        Value::Null
    );
    assert_eq!(read_cover(&root, None), Value::Null);
}

#[test]
fn a_game_walkthrough_link_overrides_the_lookup() {
    let db = database();
    let mut detail = game(&db, "Guide");
    assert!(walkthrough_override(&detail).is_none());
    detail.walkthrough_url = Some("https://example.com/guide".into());
    assert_eq!(
        walkthrough_override(&detail).map(|walkthrough| walkthrough.url),
        Some("https://example.com/guide".into())
    );
}

#[tokio::test]
async fn walkthrough_pages_outside_seiya_saiga_are_rejected() {
    let finder = WalkthroughFinder::new(temp("walkthroughs").with_extension("json")).unwrap();
    for url in [
        "https://example.com/game/a/b.html",
        "file:///C:/Windows/win.ini",
    ] {
        assert_eq!(
            finder.page(url).await.unwrap_err().field.as_deref(),
            Some("url")
        );
    }
}
