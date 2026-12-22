use crate::error::{AppError, AppResult};
use crate::models::GameDetail;
use std::path::Path;
use time::{Date, macros::format_description};
use uuid::Uuid;

pub const MAX_SHORT_TEXT: usize = 500;
pub const MAX_DESCRIPTION_BYTES: usize = 2_000_000;
pub const MAX_PATH_BYTES: usize = 32_768;
pub const MAX_ARGUMENTS: usize = 100;
pub const MAX_CUSTOM_TAGS: usize = 100;
pub const MAX_REMOTE_TAGS: usize = 500;
pub const MAX_PLATFORMS: usize = 100;
pub const MAX_LIST_ITEM_CHARS: usize = 100;
pub const MAX_URL_BYTES: usize = 2_048;

pub fn valid_vndb_id(id: &str) -> bool {
    let Some(number) = id.strip_prefix('v') else {
        return false;
    };
    !number.is_empty()
        && !number.starts_with('0')
        && number.bytes().all(|byte| byte.is_ascii_digit())
}

pub fn validate_game_id(game_id: &str) -> AppResult<()> {
    Uuid::parse_str(game_id)
        .map(|_| ())
        .map_err(|_| AppError::invalid("gameId", "Game ID must be a UUID"))
}

pub fn validate_cache_section(section: &str) -> AppResult<()> {
    matches!(section, "overview" | "screenshots" | "characters")
        .then_some(())
        .ok_or_else(|| AppError::invalid("section", "The VNDB cache section is invalid"))
}

pub fn valid_release_date(value: &str) -> bool {
    Date::parse(value, format_description!("[year]-[month]-[day]")).is_ok()
}

pub fn valid_vndb_date(value: &str) -> bool {
    match value.len() {
        3 => value == "TBA",
        4 => value.bytes().all(|byte| byte.is_ascii_digit()),
        7 if value.as_bytes()[4] == b'-' => {
            value[..4].bytes().all(|byte| byte.is_ascii_digit())
                && value[5..]
                    .parse::<u8>()
                    .is_ok_and(|month| (1..=12).contains(&month))
        }
        10 => valid_release_date(value),
        _ => false,
    }
}

pub fn normalized_rating(value: f64) -> Option<f32> {
    value
        .is_finite()
        .then_some(if value > 10.0 { value / 10.0 } else { value })
        .filter(|value| (0.0..=10.0).contains(value))
        .map(|value| value as f32)
}

pub fn valid_bounded_text(value: &str, max_chars: usize, allow_empty: bool) -> bool {
    let value = value.trim();
    (allow_empty || !value.is_empty()) && value.chars().count() <= max_chars
}

pub fn valid_web_url(value: &str) -> bool {
    value.len() <= MAX_URL_BYTES
        && reqwest::Url::parse(value)
            .is_ok_and(|url| url.scheme() == "https" && url.host_str().is_some())
}

pub fn valid_path_text(value: &str) -> bool {
    value.len() <= MAX_PATH_BYTES && !value.contains('\0')
}

// Probing a network path makes Windows sign in to that server, so these are never checked.
fn is_network_path(path: &str) -> bool {
    let path = path.replace('/', "\\");
    path.starts_with(r"\\") || path.starts_with(r"\??\")
}

pub fn is_missing_file(path: &str) -> bool {
    !is_network_path(path) && !Path::new(path).is_file()
}

pub fn valid_string_list(values: &[String], max_items: usize) -> bool {
    values.len() <= max_items
        && values
            .iter()
            .all(|value| value.chars().count() <= MAX_LIST_ITEM_CHARS)
}

pub fn valid_game_detail(game: &GameDetail) -> bool {
    let text_valid = valid_bounded_text(&game.title, MAX_SHORT_TEXT, false)
        && game
            .alternate_title
            .as_deref()
            .is_none_or(|value| valid_bounded_text(value, MAX_SHORT_TEXT, true))
        && valid_bounded_text(&game.developer, MAX_SHORT_TEXT, true)
        && game.description.len() <= MAX_DESCRIPTION_BYTES;
    let paths_valid = [
        game.executable_path.as_deref(),
        game.cover_source.as_deref(),
        game.cover_original.as_deref(),
        game.cover_320.as_deref(),
        game.cover_640.as_deref(),
    ]
    .into_iter()
    .flatten()
    .all(valid_path_text);
    let lists_valid = game.launch_arguments.len() <= MAX_ARGUMENTS
        && game
            .launch_arguments
            .iter()
            .all(|value| value.len() <= MAX_PATH_BYTES && !value.contains('\0'))
        && valid_string_list(&game.custom_tags, MAX_CUSTOM_TAGS)
        && valid_string_list(&game.remote_tags, MAX_REMOTE_TAGS)
        && valid_string_list(&game.platforms, MAX_PLATFORMS);
    Uuid::parse_str(&game.id).is_ok()
        && text_valid
        && paths_valid
        && lists_valid
        && matches!(game.cover_provenance.as_str(), "none" | "custom" | "vndb")
        && game.release_date.as_deref().is_none_or(valid_vndb_date)
        && game.vndb_id.as_deref().is_none_or(valid_vndb_id)
        && game.walkthrough_url.as_deref().is_none_or(valid_web_url)
        && game.steam_app_id != Some(0)
        && game
            .rating
            .is_none_or(|rating| rating.is_finite() && (0.0..=10.0).contains(&rating))
        && game.playtime_seconds <= i64::MAX as u64
        && game
            .install_size_bytes
            .is_none_or(|value| value <= i64::MAX as u64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_shared_identifiers_and_bounds() {
        assert!(valid_vndb_id("v123"));
        assert!(!valid_vndb_id("v0"));
        assert!(validate_game_id("550e8400-e29b-41d4-a716-446655440000").is_ok());
        assert!(!valid_path_text(&"x".repeat(MAX_PATH_BYTES + 1)));
        assert!(valid_release_date("2026-08-12"));
    }

    #[test]
    fn accepts_every_vndb_release_date_format() {
        for date in ["TBA", "2004", "2004-07", "2004-07-30"] {
            assert!(valid_vndb_date(date), "{date}");
        }
        for date in ["", "tba", "20x4", "2004-13", "2004-02-31", "someday"] {
            assert!(!valid_vndb_date(date), "{date}");
        }
    }

    #[test]
    fn network_paths_are_never_probed() {
        for path in [
            r"\\server\share\game.exe",
            "//server/share/game.exe",
            r"\\?\UNC\server\share\game.exe",
            r"\??\UNC\server\share\game.exe",
        ] {
            assert!(is_network_path(path), "{path}");
            assert!(!is_missing_file(path), "{path}");
        }
        assert!(is_missing_file(r"C:\vnexus-no-such-folder\game.exe"));
    }

    #[test]
    fn normalizes_vndb_rating_scale() {
        assert_eq!(normalized_rating(84.7), Some(8.47));
        assert_eq!(normalized_rating(8.2), Some(8.2));
        assert_eq!(normalized_rating(101.0), None);
    }
}
