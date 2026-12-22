use super::*;
use crate::translator::models::GameTranslatorSettings;
use crate::{db::test_database, models::GameInput};

fn game() -> GameDetail {
    let db = test_database("package");
    create_game(&db)
}

fn create_game(db: &Database) -> GameDetail {
    db.create_game(&GameInput {
        title: "Game".into(),
        ..GameInput::default()
    })
    .unwrap()
}

fn write_legacy_package(output: &Path, game: serde_json::Value) {
    let mut writer = ZipWriter::new(File::create(output).unwrap());
    writer
        .start_file("manifest.json", SimpleFileOptions::default())
        .unwrap();
    serde_json::to_writer(
        &mut writer,
        &Manifest {
            version: LEGACY_PACKAGE_VERSION,
            format: PACKAGE_FORMAT.into(),
            exported_at: "2025-01-01T00:00:00Z".into(),
            game_count: 1,
        },
    )
    .unwrap();
    writer
        .start_file("data/games.json", SimpleFileOptions::default())
        .unwrap();
    serde_json::to_writer(
        &mut writer,
        &serde_json::json!({ "games": [game], "vndbCache": [] }),
    )
    .unwrap();
    writer.finish().unwrap();
}

#[test]
fn history_and_translator_settings_survive_transfer_and_copy() {
    let root = std::env::temp_dir().join(format!("vnexus-transfer-{}", Uuid::new_v4()));
    let source = Database::open(root.join("source.sqlite3")).unwrap();
    let destination = Database::open(root.join("destination.sqlite3")).unwrap();
    let assets = AssetStore::new(root.join("covers"), reqwest::Client::new()).unwrap();
    let output = root.join("library.vnxpkg");
    let game = create_game(&source);
    source.update_playtime(&game.id, 10, 12, 22).unwrap();
    source
        .set_game_translator(
            &game.id,
            &GameTranslatorSettings {
                enabled: true,
                ..Default::default()
            },
        )
        .unwrap();

    export_package_with_progress(&output, &source, &assets, |_| Ok(())).unwrap();
    let import = |policy| {
        import_package_with_progress(
            &output,
            &destination,
            &assets,
            policy,
            |_| Ok(()),
            |_| Ok(()),
        )
        .unwrap()
    };
    assert_eq!(import(ConflictPolicy::KeepExisting).imported, 1);
    destination.update_playtime(&game.id, 30, 5, 35).unwrap();
    assert_eq!(import(ConflictPolicy::KeepExisting).skipped, 1);
    assert_eq!(destination.statistics(0).unwrap().tracked_seconds, 17);
    assert_eq!(import(ConflictPolicy::Replace).replaced, 1);
    assert_eq!(destination.statistics(0).unwrap().tracked_seconds, 12);
    assert_eq!(import(ConflictPolicy::ImportAsCopy).imported, 1);
    assert_eq!(destination.statistics(0).unwrap().tracked_seconds, 24);
    let connection = destination.connect().unwrap();
    for restored in Database::all_games(&connection).unwrap() {
        assert_eq!(restored.playtime_seconds, 12);
        assert!(destination.game_translator(&restored.id).unwrap().enabled);
    }
}

#[test]
fn replacing_from_version_two_preserves_local_history() {
    let root = std::env::temp_dir().join(format!("vnexus-legacy-{}", Uuid::new_v4()));
    let db = Database::open(root.join("library.sqlite3")).unwrap();
    let assets = AssetStore::new(root.join("covers"), reqwest::Client::new()).unwrap();
    let output = root.join("library.vnxpkg");
    let mut game = create_game(&db);
    db.update_playtime(&game.id, 10, 12, 22).unwrap();
    db.set_game_translator(
        &game.id,
        &GameTranslatorSettings {
            enabled: true,
            ..Default::default()
        },
    )
    .unwrap();
    game.title = "Imported title".into();
    write_legacy_package(&output, serde_json::to_value(&game).unwrap());

    assert_eq!(
        inspect_package(&output, &db).unwrap().version,
        LEGACY_PACKAGE_VERSION
    );
    let report = import_package_with_progress(
        &output,
        &db,
        &assets,
        ConflictPolicy::Replace,
        |_| Ok(()),
        |_| Ok(()),
    )
    .unwrap();
    assert_eq!(report.replaced, 1);
    let replaced = db.get_game(&game.id).unwrap();
    assert_eq!(replaced.title, "Imported title");
    assert_eq!(replaced.playtime_seconds, 12);
    assert_eq!(db.statistics(0).unwrap().tracked_seconds, 12);
    assert!(db.game_translator(&game.id).unwrap().enabled);
}

#[test]
fn packages_that_start_programs_are_flagged_and_undated_games_import() {
    let root = std::env::temp_dir().join(format!("vnexus-program-{}", Uuid::new_v4()));
    let db = Database::open(root.join("library.sqlite3")).unwrap();
    let assets = AssetStore::new(root.join("covers"), reqwest::Client::new()).unwrap();
    let output = root.join("library.vnxpkg");
    let mut game = game();
    game.release_date = Some("TBA".into());
    let flagged = |game: &GameDetail| {
        write_legacy_package(&output, serde_json::to_value(game).unwrap());
        inspect_package(&output, &db)
            .unwrap()
            .warnings
            .iter()
            .any(|warning| warning.category == "executable")
    };
    assert!(!flagged(&game));
    game.cover_source = Some(r"\\server\share\cover.png".into());
    game.executable_path = Some(r"C:\Windows\System32\cmd.exe".into());
    assert!(flagged(&game));

    let report = import_package_with_progress(
        &output,
        &db,
        &assets,
        ConflictPolicy::KeepExisting,
        |_| Ok(()),
        |_| Ok(()),
    )
    .unwrap();
    assert_eq!(report.imported, 1);
    let imported = db.get_game(&game.id).unwrap();
    assert_eq!(imported.release_date.as_deref(), Some("TBA"));
    assert_eq!(imported.cover_source, None);
}

#[test]
fn traversal_names_are_rejected() {
    let path = std::env::temp_dir().join(format!("vnexus-unsafe-{}.zip", Uuid::new_v4()));
    let mut writer = ZipWriter::new(File::create(&path).unwrap());
    writer
        .start_file("../escape", SimpleFileOptions::default())
        .unwrap();
    writer.write_all(b"x").unwrap();
    writer.finish().unwrap();
    let mut archive = open_archive(&path).unwrap();
    assert!(validate_archive(&mut archive).is_err());
}

#[test]
fn duplicate_and_invalid_package_ids_are_rejected() {
    let first = game();
    assert!(validate_package_ids(&[first.clone(), first.clone()]).is_err());
    let mut invalid = first;
    invalid.id = "not-a-uuid".into();
    assert!(validate_package_ids(&[invalid]).is_err());
}

#[test]
fn export_metadata_does_not_expose_asset_paths() {
    let mut game = game();
    game.cover_source = Some(r"C:\private\cover.png".into());
    game.cover_original = Some(r"C:\appdata\original.png".into());
    game.cover_320 = Some(r"C:\appdata\320.webp".into());
    game.cover_640 = Some(r"C:\appdata\640.webp".into());
    let data = serde_json::to_vec(&ExportGames(&[game])).unwrap();
    let clean = serde_json::from_slice::<Vec<GameDetail>>(&data)
        .unwrap()
        .pop()
        .unwrap();
    assert!(clean.cover_source.is_none() && clean.cover_original.is_none());
    assert!(clean.cover_320.is_none() && clean.cover_640.is_none());
}

#[test]
fn export_limit_is_rejected() {
    let mut total = MAX_TOTAL;
    assert!(account_export(&mut total, 1).is_err());
}

#[test]
fn canceled_export_removes_its_partial_file() {
    let root = std::env::temp_dir().join(format!("vnexus-export-{}", Uuid::new_v4()));
    let db = Database::open(root.join("library.sqlite3")).unwrap();
    let assets = AssetStore::new(root.join("covers"), reqwest::Client::new()).unwrap();
    let output = root.join("library.vnxpkg");
    let result = export_package_with_progress(&output, &db, &assets, |_| {
        Err(AppError::new("io", "channel closed"))
    });
    assert!(result.is_err() && !output.exists());
    assert!(!std::fs::read_dir(root).unwrap().flatten().any(|entry| {
        entry
            .file_name()
            .to_string_lossy()
            .starts_with("library.partial-")
    }));
}

#[test]
fn export_overwrites_an_existing_package() {
    let root = std::env::temp_dir().join(format!("vnexus-export-{}", Uuid::new_v4()));
    let db = Database::open(root.join("library.sqlite3")).unwrap();
    let assets = AssetStore::new(root.join("covers"), reqwest::Client::new()).unwrap();
    let output = root.join("library.vnxpkg");
    export_package_with_progress(&output, &db, &assets, |_| Ok(())).unwrap();
    export_package_with_progress(&output, &db, &assets, |_| Ok(())).unwrap();
    assert!(open_archive(&output).is_ok());
}

#[test]
fn steam_app_id_survives_export_and_older_packages_still_import() {
    let root = std::env::temp_dir().join(format!("vnexus-steam-{}", Uuid::new_v4()));
    let source = Database::open(root.join("source.sqlite3")).unwrap();
    let destination = Database::open(root.join("destination.sqlite3")).unwrap();
    let assets = AssetStore::new(root.join("covers"), reqwest::Client::new()).unwrap();
    let output = root.join("library.vnxpkg");
    let game = source
        .create_game(&GameInput {
            title: "Steam Game".into(),
            steam_app_id: Some(1340140),
            ..GameInput::default()
        })
        .unwrap();
    source.set_hidden(&game.id, true).unwrap();
    export_package_with_progress(&output, &source, &assets, |_| Ok(())).unwrap();
    import_package_with_progress(
        &output,
        &destination,
        &assets,
        ConflictPolicy::KeepExisting,
        |_| Ok(()),
        |_| Ok(()),
    )
    .unwrap();
    let imported = destination.get_game(&game.id).unwrap();
    assert_eq!(imported.steam_app_id, Some(1340140));
    assert!(imported.hidden);

    let mut legacy_game = serde_json::to_value(&game).unwrap();
    legacy_game.as_object_mut().unwrap().remove("steamAppId");
    legacy_game.as_object_mut().unwrap().remove("hidden");
    let legacy = root.join("legacy.vnxpkg");
    write_legacy_package(&legacy, legacy_game);
    let fresh = Database::open(root.join("fresh.sqlite3")).unwrap();
    let report = import_package_with_progress(
        &legacy,
        &fresh,
        &assets,
        ConflictPolicy::KeepExisting,
        |_| Ok(()),
        |_| Ok(()),
    )
    .unwrap();
    assert_eq!(report.imported, 1);
    let imported = fresh.get_game(&game.id).unwrap();
    assert_eq!(imported.steam_app_id, None);
    assert!(!imported.hidden);
}
