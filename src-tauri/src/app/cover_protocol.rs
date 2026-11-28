use percent_encoding::percent_decode_str;
use std::path::{Path, PathBuf};
use tauri::http::{Request, Response, StatusCode, header};

pub const SCHEME: &str = "cover";

const CACHE_FOREVER: &str = "public, max-age=31536000, immutable";

pub fn respond(root: &Path, request: &Request<Vec<u8>>) -> Response<Vec<u8>> {
    match read(root, request.uri().path()) {
        Some((bytes, mime)) => Response::builder()
            .header(header::CONTENT_TYPE, mime)
            .header(header::CACHE_CONTROL, CACHE_FOREVER)
            .body(bytes)
            .unwrap_or_default(),
        None => not_found(),
    }
}

pub fn not_found() -> Response<Vec<u8>> {
    Response::builder()
        .status(StatusCode::NOT_FOUND)
        .body(Vec::new())
        .unwrap_or_default()
}

fn read(root: &Path, uri_path: &str) -> Option<(Vec<u8>, &'static str)> {
    let path = resolve(root, uri_path)?;
    Some((std::fs::read(&path).ok()?, mime_for(&path)))
}

fn resolve(root: &Path, uri_path: &str) -> Option<PathBuf> {
    let decoded = percent_decode_str(uri_path.strip_prefix('/')?)
        .decode_utf8()
        .ok()?;
    let path = Path::new(decoded.as_ref()).canonicalize().ok()?;
    (path.starts_with(root.canonicalize().ok()?) && path.is_file()).then_some(path)
}

fn mime_for(path: &Path) -> &'static str {
    match path
        .extension()
        .and_then(|extension| extension.to_str())
        .map(str::to_ascii_lowercase)
        .as_deref()
    {
        Some("webp") => "image/webp",
        Some("jpg" | "jpeg") => "image/jpeg",
        Some("png") => "image/png",
        Some("gif") => "image/gif",
        Some("bmp") => "image/bmp",
        _ => "application/octet-stream",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use uuid::Uuid;

    fn encoded(path: &Path) -> String {
        format!(
            "/{}",
            percent_encoding::utf8_percent_encode(
                &path.to_string_lossy(),
                percent_encoding::NON_ALPHANUMERIC
            )
        )
    }

    #[test]
    fn serves_only_files_inside_the_cover_root() {
        let base = std::env::temp_dir().join(format!("vnexus-cover-{}", Uuid::new_v4()));
        let root = base.join("covers");
        std::fs::create_dir_all(root.join("game")).unwrap();
        let cover = root.join("game").join("a-320.webp");
        let outside = base.join("secret.txt");
        std::fs::write(&cover, b"cover").unwrap();
        std::fs::write(&outside, b"secret").unwrap();

        let served = respond(
            &root,
            &Request::get(encoded(&cover)).body(Vec::new()).unwrap(),
        );
        assert_eq!(served.status(), StatusCode::OK);
        assert_eq!(served.body(), b"cover");
        assert_eq!(served.headers()[header::CONTENT_TYPE], "image/webp");
        assert_eq!(served.headers()[header::CACHE_CONTROL], CACHE_FOREVER);

        let escaped = root.join("game").join("..").join("..").join("secret.txt");
        for path in [outside, escaped, root.join("game")] {
            let response = respond(
                &root,
                &Request::get(encoded(&path)).body(Vec::new()).unwrap(),
            );
            assert_eq!(response.status(), StatusCode::NOT_FOUND);
        }
        std::fs::remove_dir_all(base).unwrap();
    }
}
