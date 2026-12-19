use super::{Database, insert_game_sql, test_database};
use crate::models::{
    ConflictPolicy, GameDetail, GameListQuery, GameSort, LibraryFilter, SortDirection,
};
use std::collections::HashSet;
use std::time::{Duration, Instant};
use time::OffsetDateTime;
use uuid::Uuid;

fn database() -> Database {
    test_database("db")
}

fn game(index: u128, title: impl Into<String>) -> GameDetail {
    let timestamp = i64::try_from(index).unwrap();
    GameDetail {
        id: Uuid::from_u128(index).to_string(),
        vndb_id: None,
        title: title.into(),
        alternate_title: None,
        developer: String::new(),
        description: String::new(),
        release_date: None,
        executable_path: None,
        launch_arguments: vec![],
        launch_in_japanese: false,
        custom_tags: vec![],
        remote_tags: vec![],
        platforms: vec![],
        rating: None,
        cover_source: None,
        cover_provenance: "none".into(),
        cover_original: None,
        cover_320: None,
        cover_640: None,
        favorite: false,
        hidden: false,
        discord_disabled: false,
        discord_hide_cover: false,
        playtime_seconds: 0,
        last_played_at: None,
        date_added_at: timestamp,
        updated_at: timestamp,
        install_size_bytes: None,
        walkthrough_url: None,
        steam_app_id: None,
        running: false,
        executable_missing: false,
    }
}

fn insert_games(db: &Database, games: impl IntoIterator<Item = GameDetail>) {
    let mut connection = db.connect().unwrap();
    let transaction = connection.transaction().unwrap();
    {
        let sql = insert_game_sql(ConflictPolicy::KeepExisting, false);
        let mut insert = transaction.prepare(&sql).unwrap();
        for game in games {
            Database::insert_detail(&mut insert, &game).unwrap();
        }
    }
    transaction.commit().unwrap();
}

fn query(sort: GameSort, direction: SortDirection) -> GameListQuery {
    GameListQuery {
        cursor: None,
        limit: 100,
        search: String::new(),
        filter: LibraryFilter::All,
        sort,
        direction,
    }
}

fn titles(db: &Database, query: &GameListQuery) -> Vec<String> {
    db.list_games(query)
        .unwrap()
        .items
        .into_iter()
        .map(|game| game.title)
        .collect()
}

fn paged_ids(db: &Database, mut query: GameListQuery) -> Vec<String> {
    let mut ids = Vec::new();
    for page_index in 0..100 {
        let page = db.list_games(&query).unwrap();
        assert_eq!(page.filtered_count.is_some(), page_index == 0);
        ids.extend(page.items.into_iter().map(|game| game.id));
        let Some(cursor) = page.next_cursor else {
            return ids;
        };
        query.cursor = Some(cursor);
    }
    panic!("keyset pagination did not terminate")
}

fn query_plan(db: &Database, sql: &str) -> String {
    let connection = db.connect().unwrap();
    let mut statement = connection.prepare(sql).unwrap();
    statement
        .query_map([], |row| row.get::<_, String>(3))
        .unwrap()
        .collect::<Result<Vec<_>, _>>()
        .unwrap()
        .join("\n")
}

#[test]
fn list_and_detail_decode_the_same_game_identity() {
    let db = database();
    let mut expected = game(1, "Main title");
    expected.vndb_id = Some("v10".into());
    expected.alternate_title = Some("Alternate title".into());
    expected.developer = "Developer".into();
    insert_games(&db, [expected.clone()]);

    let detail = db.get_game(&expected.id).unwrap();
    let page = db
        .list_games(&query(GameSort::Title, SortDirection::Asc))
        .unwrap();
    let [list] = page.items.as_slice() else {
        panic!("expected exactly one game");
    };
    assert_eq!(list.id, expected.id);
    assert_eq!(list.vndb_id, expected.vndb_id);
    assert_eq!(list.title, expected.title);
    assert_eq!(list.alternate_title, expected.alternate_title);
    assert_eq!(list.developer, expected.developer);
    assert_eq!(detail.id, list.id);
    assert_eq!(detail.vndb_id, list.vndb_id);
    assert_eq!(detail.title, list.title);
    assert_eq!(detail.alternate_title, list.alternate_title);
    assert_eq!(detail.developer, list.developer);
}

#[test]
fn expression_sorts_use_indexes_without_temporary_ordering() {
    let db = database();
    insert_games(
        &db,
        (1..=100).map(|index| game(index, format!("Game {index}"))),
    );
    for (sql, index) in [
        (
            "EXPLAIN QUERY PLAN SELECT id FROM games g ORDER BY coalesce(g.last_played_at,-1),g.id LIMIT 100",
            "games_last_played_sort",
        ),
        (
            "EXPLAIN QUERY PLAN SELECT id FROM games g ORDER BY coalesce(g.release_date,''),g.id LIMIT 100",
            "games_release_date_sort",
        ),
    ] {
        let plan = query_plan(&db, sql);
        assert!(plan.contains(index), "unexpected plan: {plan}");
        assert!(!plan.contains("TEMP B-TREE"), "unexpected plan: {plan}");
    }
}

#[test]
fn paging_inputs_and_inventory_are_bounded() {
    let db = database();
    let mut covered = game(1, "Covered");
    covered.cover_original = Some("cover.png".into());
    insert_games(&db, [covered, game(2, "Plain")]);
    assert_eq!(
        db.game_inventory()
            .unwrap()
            .get(&Uuid::from_u128(1).to_string()),
        Some(&true)
    );

    let mut request = query(GameSort::Title, SortDirection::Asc);
    request.search = "x".repeat(201);
    assert_eq!(
        db.list_games(&request).unwrap_err().field.as_deref(),
        Some("search")
    );
    request.search.clear();
    request.cursor = Some("x".repeat(4_097));
    assert_eq!(
        db.list_games(&request).unwrap_err().field.as_deref(),
        Some("cursor")
    );
}

#[test]
fn opening_an_older_library_adds_the_walkthrough_column() {
    let db = database();
    insert_games(&db, [game(1, "Before walkthroughs")]);
    db.connect()
        .unwrap()
        .execute("ALTER TABLE games DROP COLUMN walkthrough_url", [])
        .unwrap();
    let reopened = Database::open(db.path.clone()).unwrap();
    let kept = reopened.get_game(&Uuid::from_u128(1).to_string()).unwrap();
    assert_eq!(kept.title, "Before walkthroughs");
    assert_eq!(kept.walkthrough_url, None);
}

#[test]
fn version_four_rebuilds_rowid_fts_without_losing_data() {
    let db = database();
    insert_games(&db, [game(1, "Migration needle")]);
    db.connect()
        .unwrap()
        .pragma_update(None, "user_version", 3)
        .unwrap();
    let reopened = Database::open(db.path.clone()).unwrap();
    let mut request = query(GameSort::Title, SortDirection::Asc);
    request.search = "needle".into();
    assert_eq!(reopened.list_games(&request).unwrap().items.len(), 1);

    let mut updated = reopened.get_game(&Uuid::from_u128(1).to_string()).unwrap();
    updated.title = "Updated searchable".into();
    reopened
        .import_bundle(&[updated], &[], ConflictPolicy::Replace, false, |_, _| {
            Ok(())
        })
        .unwrap();
    request.search = "searchable".into();
    assert_eq!(reopened.list_games(&request).unwrap().items.len(), 1);
    reopened.clear().unwrap();
    assert!(reopened.list_games(&request).unwrap().items.is_empty());
}

#[test]
fn version_five_rescales_raw_vndb_ratings() {
    let db = database();
    insert_games(&db, [game(1, "Raw"), game(2, "Scaled")]);
    let connection = db.connect().unwrap();
    connection
        .execute("UPDATE games SET rating = 67.1 WHERE title = 'Raw'", [])
        .unwrap();
    connection
        .execute("UPDATE games SET rating = 7.5 WHERE title = 'Scaled'", [])
        .unwrap();
    connection.pragma_update(None, "user_version", 4).unwrap();
    let reopened = Database::open(db.path.clone()).unwrap();
    let rating = |id| {
        reopened
            .get_game(&Uuid::from_u128(id).to_string())
            .unwrap()
            .rating
    };
    assert!((rating(1).unwrap() - 6.71).abs() < 1e-4);
    assert_eq!(rating(2), Some(7.5));
}

#[test]
fn every_library_filter_has_the_expected_membership() {
    let db = database();
    let now = OffsetDateTime::now_utc().unix_timestamp();
    let mut recent_favorite_high = game(1, "Recent favorite high");
    recent_favorite_high.last_played_at = Some(now);
    recent_favorite_high.favorite = true;
    recent_favorite_high.playtime_seconds = 60_001;
    let mut recent = game(2, "Recent");
    recent.last_played_at = Some(now - 60);
    recent.steam_app_id = Some(1340140);
    let mut old_favorite = game(3, "Old favorite");
    old_favorite.last_played_at = Some(now - 8 * 86_400);
    old_favorite.favorite = true;
    let mut hidden = recent_favorite_high.clone();
    hidden.id = Uuid::from_u128(5).to_string();
    hidden.title = "Hidden favorite".into();
    hidden.steam_app_id = Some(3418570);
    insert_games(
        &db,
        [
            recent_favorite_high,
            recent,
            old_favorite,
            game(4, "Plain"),
            hidden,
        ],
    );
    db.set_hidden(&Uuid::from_u128(5).to_string(), true)
        .unwrap();

    let cases = [
        (
            LibraryFilter::All,
            4,
            vec!["Old favorite", "Plain", "Recent", "Recent favorite high"],
        ),
        (
            LibraryFilter::Recent,
            2,
            vec!["Recent", "Recent favorite high"],
        ),
        (
            LibraryFilter::Favorite,
            2,
            vec!["Old favorite", "Recent favorite high"],
        ),
        (LibraryFilter::Steam, 1, vec!["Recent"]),
        (LibraryFilter::Hidden, 1, vec!["Hidden favorite"]),
        (LibraryFilter::HighPlaytime, 1, vec!["Recent favorite high"]),
    ];
    for (filter, count, expected) in cases {
        let mut request = query(GameSort::Title, SortDirection::Asc);
        request.filter = filter;
        let page = db.list_games(&request).unwrap();
        assert_eq!(page.filtered_count, Some(count));
        assert_eq!(
            page.items
                .into_iter()
                .map(|game| game.title)
                .collect::<Vec<_>>(),
            expected
        );
    }
}

#[test]
fn hidden_games_stay_out_of_search_and_statistics_until_unhidden() {
    let db = database();
    let game = db
        .create_game(&crate::models::GameInput {
            title: "Moonlit Game".into(),
            ..Default::default()
        })
        .unwrap();
    db.update_playtime(&game.id, 10, 60, 70).unwrap();
    db.set_hidden(&game.id, true).unwrap();

    let db = Database::open(db.path.clone()).unwrap();
    assert!(db.get_game(&game.id).unwrap().hidden);
    let mut request = query(GameSort::Title, SortDirection::Asc);
    for search in ["Mo", "Moonlit"] {
        request.search = search.into();
        request.filter = LibraryFilter::All;
        assert_eq!(db.list_games(&request).unwrap().filtered_count, Some(0));
        request.filter = LibraryFilter::Hidden;
        let page = db.list_games(&request).unwrap();
        assert_eq!(page.filtered_count, Some(1));
        assert_eq!(page.items[0].id, game.id);
        assert!(page.items[0].hidden);
    }
    let stats = db.statistics(0).unwrap();
    assert!(stats.top_games.is_empty());
    assert!(stats.recent_sessions.is_empty());
    assert_eq!(stats.total_playtime_seconds, 60);

    db.set_hidden(&game.id, false).unwrap();
    assert_eq!(db.list_games(&request).unwrap().filtered_count, Some(0));
    request.filter = LibraryFilter::All;
    let visible = db.list_games(&request).unwrap();
    assert_eq!(visible.items[0].id, game.id);
    assert!(!visible.items[0].hidden);
    let stats = db.statistics(0).unwrap();
    assert_eq!(stats.top_games[0].game_id, game.id);
    assert_eq!(stats.recent_sessions[0].game_id, game.id);
}

#[test]
fn every_sort_field_orders_both_directions() {
    let db = database();
    let mut zulu = game(1, "Zulu");
    zulu.playtime_seconds = 300;
    zulu.last_played_at = Some(10);
    zulu.date_added_at = 100;
    zulu.release_date = Some("2022-01-01".into());
    let mut alpha = game(2, "Alpha");
    alpha.playtime_seconds = 100;
    alpha.last_played_at = Some(30);
    alpha.date_added_at = 300;
    alpha.release_date = Some("2020-01-01".into());
    let mut middle = game(3, "Middle");
    middle.playtime_seconds = 200;
    middle.last_played_at = Some(20);
    middle.date_added_at = 200;
    middle.release_date = Some("2021-01-01".into());
    insert_games(&db, [zulu, alpha, middle]);

    let cases = [
        (GameSort::LastPlayed, vec!["Zulu", "Middle", "Alpha"]),
        (GameSort::Title, vec!["Alpha", "Middle", "Zulu"]),
        (GameSort::Playtime, vec!["Alpha", "Middle", "Zulu"]),
        (GameSort::DateAdded, vec!["Zulu", "Middle", "Alpha"]),
        (GameSort::ReleaseDate, vec!["Alpha", "Middle", "Zulu"]),
    ];
    for (sort, ascending) in cases {
        assert_eq!(titles(&db, &query(sort, SortDirection::Asc)), ascending);
        let mut descending = ascending;
        descending.reverse();
        assert_eq!(titles(&db, &query(sort, SortDirection::Desc)), descending);
    }
}

#[test]
fn keyset_pages_preserve_tied_and_null_rows() {
    let db = database();
    let games = (1..=17)
        .map(|index| {
            let mut game = game(index, "Same title");
            game.playtime_seconds = (index % 3) as u64;
            game.last_played_at = (index % 4 != 0).then_some((index % 2) as i64);
            game.date_added_at = (index % 3) as i64;
            game.release_date = (index % 5 != 0).then(|| format!("202{}-01-01", index % 2));
            game
        })
        .collect::<Vec<_>>();
    let expected = games
        .iter()
        .map(|game| game.id.clone())
        .collect::<HashSet<_>>();
    insert_games(&db, games);

    for sort in [
        GameSort::LastPlayed,
        GameSort::Title,
        GameSort::Playtime,
        GameSort::DateAdded,
        GameSort::ReleaseDate,
    ] {
        for direction in [SortDirection::Asc, SortDirection::Desc] {
            let mut request = query(sort, direction);
            request.limit = 3;
            let ids = paged_ids(&db, request);
            assert_eq!(ids.len(), expected.len());
            assert_eq!(ids.iter().cloned().collect::<HashSet<_>>(), expected);
        }
    }
}

#[test]
fn fts_finds_substrings_and_unicode_fields() {
    let db = database();
    let mut english = game(1, "The Alphabet Garden");
    english.custom_tags = vec!["slow burn romance".into()];
    let mut japanese = game(2, "素晴らしき日々");
    japanese.developer = "新東京開発".into();
    japanese.custom_tags = vec!["幻想百合物語".into()];
    insert_games(&db, [english, japanese, game(3, "Unrelated")]);

    for (search, expected) in [
        ("pha", "The Alphabet Garden"),
        ("らしき", "素晴らしき日々"),
        ("東京開", "素晴らしき日々"),
        ("百合物", "素晴らしき日々"),
    ] {
        let mut request = query(GameSort::Title, SortDirection::Asc);
        request.search = search.into();
        let page = db.list_games(&request).unwrap();
        assert_eq!(page.filtered_count, Some(1));
        assert_eq!(page.items[0].title, expected);
    }
}

#[test]
fn ten_thousand_rows_retain_query_headroom() {
    let db = database();
    insert_games(
        &db,
        (1..=10_000).map(|index| {
            let mut game = game(index, format!("Visual Novel {index:05}"));
            game.developer = format!("Developer {}", index % 100);
            game.custom_tags = if index == 7_777 {
                vec!["performance needle marker".into()]
            } else {
                vec![format!("group-{}", index % 20)]
            };
            game.playtime_seconds = index as u64;
            game.last_played_at = (index % 10 != 0).then_some(index as i64);
            game.date_added_at = index as i64;
            game.release_date = (index % 7 != 0).then(|| format!("20{:02}-01-01", index % 25));
            game
        }),
    );

    let started = Instant::now();
    for sort in [
        GameSort::LastPlayed,
        GameSort::Title,
        GameSort::Playtime,
        GameSort::DateAdded,
        GameSort::ReleaseDate,
    ] {
        for direction in [SortDirection::Asc, SortDirection::Desc] {
            let page = db.list_games(&query(sort, direction)).unwrap();
            assert_eq!(page.filtered_count, Some(10_000));
            assert_eq!(page.items.len(), 100);
        }
    }
    let mut search = query(GameSort::Title, SortDirection::Asc);
    search.search = "needle".into();
    let result = db.list_games(&search).unwrap();
    assert_eq!(result.filtered_count, Some(1));
    assert_eq!(result.items[0].title, "Visual Novel 07777");
    assert!(
        started.elapsed() < Duration::from_secs(5),
        "10,000-row query matrix took {:?}",
        started.elapsed()
    );
}

#[test]
fn version_six_library_gains_the_steam_app_id_column() {
    let db = database();
    insert_games(&db, [game(1, "Before Steam")]);
    let connection = db.connect().unwrap();
    connection
        .execute_batch(
            "DROP INDEX games_steam_app_id;
             ALTER TABLE games DROP COLUMN steam_app_id;
             ALTER TABLE games DROP COLUMN hidden;
             PRAGMA user_version=6;",
        )
        .unwrap();
    drop(connection);
    let reopened = Database::open(db.path.clone()).unwrap();
    let kept = reopened.get_game(&Uuid::from_u128(1).to_string()).unwrap();
    assert_eq!(kept.title, "Before Steam");
    assert_eq!(kept.steam_app_id, None);
    assert!(!kept.hidden);
    let version: i64 = reopened
        .connect()
        .unwrap()
        .pragma_query_value(None, "user_version", |row| row.get(0))
        .unwrap();
    assert_eq!(version, 8);
}

#[test]
fn steam_app_id_round_trips_through_create_update_and_get() {
    let db = database();
    let mut input = crate::models::GameInput {
        title: "Steam Game".into(),
        steam_app_id: Some(1340140),
        ..Default::default()
    };
    let created = db.create_game(&input).unwrap();
    assert_eq!(created.steam_app_id, Some(1340140));
    assert_eq!(
        db.get_game(&created.id).unwrap().steam_app_id,
        Some(1340140)
    );
    input.steam_app_id = Some(3418570);
    let updated = db
        .update_game_with_cover(&created.id, &input, None)
        .unwrap();
    assert_eq!(updated.steam_app_id, Some(3418570));
}
