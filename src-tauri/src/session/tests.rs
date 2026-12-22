use super::*;
use std::sync::atomic::AtomicUsize;

#[test]
fn quotes_windows_arguments_without_losing_backslashes() {
    assert_eq!(quote_windows_argument("plain"), "plain");
    assert_eq!(quote_windows_argument(""), "\"\"");
    assert_eq!(quote_windows_argument("two words"), "\"two words\"");
    assert_eq!(quote_windows_argument(r#"a\"b"#), r#""a\\\"b""#);
    assert_eq!(
        quote_windows_argument(r#"C:\path with space\"#),
        r#""C:\path with space\\""#
    );
}

#[test]
fn game_ids_must_be_uuids() {
    assert!(validate_game_id("550e8400-e29b-41d4-a716-446655440000").is_ok());
    assert!(validate_game_id("../../game").is_err());
}

#[test]
fn package_replacement_excludes_pending_launches_until_drop() {
    let slots = Arc::new(Mutex::new(HashMap::from([(
        "pending".into(),
        Slot::Reserved,
    )])));
    assert!(ReplacementReservation::new(slots.clone(), ["idle", "pending"].into_iter()).is_err());
    assert!(!slots.lock().unwrap().contains_key("idle"));
    let reservation = ReplacementReservation::new(slots.clone(), ["idle"].into_iter()).unwrap();
    assert!(matches!(
        slots.lock().unwrap().get("idle"),
        Some(Slot::Replacing)
    ));
    assert!(ReplacementReservation::new(slots.clone(), ["idle"].into_iter()).is_err());
    drop(reservation);
    assert!(!slots.lock().unwrap().contains_key("idle"));
    assert!(matches!(
        slots.lock().unwrap().get("pending"),
        Some(Slot::Reserved)
    ));
}

#[tokio::test]
async fn final_persistence_retries_twice_before_succeeding() {
    let attempts = AtomicUsize::new(0);
    let result = retry_final_persist(|| {
        let attempt = attempts.fetch_add(1, Ordering::Relaxed);
        async move {
            if attempt < 2 {
                Err(AppError::new("database", "temporary failure"))
            } else {
                Ok(42)
            }
        }
    })
    .await;
    assert_eq!(result.unwrap(), 42);
    assert_eq!(attempts.load(Ordering::Relaxed), 3);
}

#[test]
fn idle_stretches_are_excluded_from_playtime() {
    let clock = IdleClock::default();
    let start = Instant::now();
    let at = |seconds| start + Duration::from_secs(seconds);
    let mut counted_until = start;

    clock.sample(Duration::from_secs(30), at(600), &mut counted_until);
    assert_eq!(clock.played(Duration::from_secs(600), false), 570);
    assert_eq!(clock.played(Duration::from_secs(600), true), 600);

    clock.sample(IDLE_THRESHOLD, at(900), &mut counted_until);
    assert_eq!(clock.played(Duration::from_secs(900), true), 600);

    clock.sample(
        IDLE_THRESHOLD + Duration::from_secs(5),
        at(905),
        &mut counted_until,
    );
    assert_eq!(clock.played(Duration::from_secs(905), true), 600);

    clock.sample(Duration::from_secs(1), at(965), &mut counted_until);
    assert_eq!(clock.played(Duration::from_secs(965), true), 660);
}

#[test]
fn sleep_is_excluded_from_playtime_once() {
    const NIGHT: u64 = 8 * 60 * 60;
    let start = Instant::now();
    let at = |seconds| start + Duration::from_secs(seconds);
    let woken = 600 + NIGHT;

    let awake = IdleClock::default();
    let mut counted_until = start;
    awake.exclude_sleep(at(595), at(600), &mut counted_until);
    assert_eq!(awake.played(Duration::from_secs(600), true), 600);
    awake.exclude_sleep(at(600), at(woken), &mut counted_until);
    assert_eq!(awake.played(Duration::from_secs(woken), true), 600);

    let idle = IdleClock::default();
    let mut counted_until = start;
    idle.sample(
        Duration::from_secs(NIGHT + 60),
        at(woken),
        &mut counted_until,
    );
    idle.exclude_sleep(at(600), at(woken), &mut counted_until);
    assert_eq!(idle.played(Duration::from_secs(woken), true), 540);
}

#[cfg(windows)]
#[test]
fn launched_process_sees_added_environment_variables() {
    let folder = std::env::temp_dir().join(format!("vnexus-env-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&folder).unwrap();
    let output = folder.join("env.txt");
    let cmd = std::path::PathBuf::from(std::env::var("ComSpec").unwrap());
    let tree = start_process_tree(
        &cmd,
        &["/c".into(), "echo".into(), "%SteamAppId%>env.txt".into()],
        &folder,
        &crate::steam::launch_environment(1340140),
    )
    .unwrap();
    wait_for_process_tree(&tree).unwrap();
    assert_eq!(std::fs::read_to_string(&output).unwrap().trim(), "1340140");
}

#[test]
fn only_steam_games_in_the_normal_locale_launch_through_steam() {
    assert_eq!(steam_launch_id(None, false), None);
    assert_eq!(steam_launch_id(Some(42), false), Some(42));
    assert_eq!(steam_launch_id(Some(42), true), None);
}
