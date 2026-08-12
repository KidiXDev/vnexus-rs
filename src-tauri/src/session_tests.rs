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
