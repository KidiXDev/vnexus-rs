use crate::error::{AppError, AppResult};
use crate::validation::validate_game_id;
use futures_util::StreamExt;
use image::{DynamicImage, ImageFormat, Limits, imageops::FilterType};
use reqwest::Client;
use reqwest::header::CONTENT_TYPE;
use sha2::{Digest, Sha256};
use std::io::{Cursor, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tokio::sync::Mutex;
use uuid::Uuid;

const MAX_COVER_BYTES: usize = 32 * 1024 * 1024;
const MAX_COVER_DIMENSION: u32 = 8_192;
const MAX_COVER_PIXELS: u64 = 25_000_000;
const MAX_DECODE_ALLOC: u64 = 128 * 1024 * 1024;
const SCREENSHOT_DIRECTORY: &str = "screenshots";
const SCREENSHOT_THUMBNAIL_WIDTH: u32 = 640;

#[derive(Clone, Debug)]
pub struct AssetStore {
    root: PathBuf,
    client: Client,
    pub(crate) changes: Arc<Mutex<()>>,
}

#[derive(Clone, Debug)]
pub struct ProcessedCover {
    pub source: String,
    pub original: String,
    pub cover_320: String,
    pub cover_640: String,
}

pub(crate) const PACKAGE_STAGING_PREFIX: &str = ".package-";

pub(crate) struct PackageAssets {
    staging: PathBuf,
    target: PathBuf,
    additions: Vec<PathBuf>,
    committed: bool,
}

impl PackageAssets {
    pub(crate) fn new(staging: PathBuf, target: PathBuf) -> Self {
        Self {
            staging,
            target,
            additions: Vec::new(),
            committed: false,
        }
    }

    pub(crate) fn promote(&mut self, id: &str) -> AppResult<()> {
        let destination = self.target.join(id);
        std::fs::create_dir_all(&destination)?;
        for entry in std::fs::read_dir(self.staging.join("new").join(id))? {
            let entry = entry?;
            let path = destination.join(entry.file_name());
            // A matching filename has the same content hash, so repairing it is safe before commit.
            let existed = path.exists();
            replace_asset(&path, &entry.path())?;
            if !existed {
                self.additions.push(path);
            }
        }
        Ok(())
    }

    pub(crate) fn commit(&mut self) {
        self.committed = true;
    }
}

impl Drop for PackageAssets {
    fn drop(&mut self) {
        if !self.committed {
            for path in &self.additions {
                let _ = std::fs::remove_file(path);
            }
        }
        let _ = std::fs::remove_dir_all(&self.staging);
    }
}

impl AssetStore {
    pub fn new(root: impl Into<PathBuf>, client: Client) -> AppResult<Self> {
        let root = root.into();
        std::fs::create_dir_all(&root)?;
        Ok(Self {
            root,
            client,
            changes: Arc::new(Mutex::new(())),
        })
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub(crate) fn client(&self) -> &Client {
        &self.client
    }

    pub async fn ingest_source(&self, game_id: &str, source: &str) -> AppResult<ProcessedCover> {
        let source = source.trim();
        let bytes = if source.starts_with("https://") {
            self.download(source).await?
        } else if source.contains("://") {
            return Err(AppError::invalid(
                "coverSource",
                "Remote covers must use HTTPS",
            ));
        } else {
            let path = Path::new(source);
            let length = tokio::fs::metadata(path).await?.len();
            if length > MAX_COVER_BYTES as u64 {
                return Err(AppError::invalid(
                    "coverSource",
                    "The cover is larger than 32 MiB",
                ));
            }
            tokio::fs::read(path).await?
        };
        let store = self.clone();
        let game_id = game_id.to_owned();
        let source = source.to_owned();
        tokio::task::spawn_blocking(move || store.store_bytes(&game_id, &source, &bytes))
            .await
            .map_err(|_| AppError::new("io", "The cover-processing task stopped unexpectedly"))?
    }

    async fn download(&self, url: &str) -> AppResult<Vec<u8>> {
        let response = self.client.get(url).send().await.map_err(|error| {
            log::warn!("cover download failed: {error}");
            AppError::new("network", "The cover could not be downloaded")
        })?;
        if !response.status().is_success() {
            return Err(AppError::new(
                "network",
                format!("The cover server returned {}", response.status()),
            ));
        }
        if response.url().scheme() != "https" {
            return Err(AppError::invalid(
                "coverSource",
                "Cover redirects must remain on HTTPS",
            ));
        }
        let mime = response
            .headers()
            .get(CONTENT_TYPE)
            .and_then(|value| value.to_str().ok())
            .and_then(|value| value.split(';').next());
        if !mime.is_some_and(valid_image_mime) {
            return Err(AppError::invalid(
                "coverSource",
                "The cover server did not return a supported image MIME type",
            ));
        }
        if response
            .content_length()
            .is_some_and(|length| length > MAX_COVER_BYTES as u64)
        {
            return Err(AppError::invalid(
                "coverSource",
                "The cover is larger than 32 MiB",
            ));
        }
        let mut bytes = Vec::new();
        let mut stream = response.bytes_stream();
        while let Some(chunk) = stream.next().await {
            let chunk = chunk
                .map_err(|_| AppError::new("network", "The cover download was interrupted"))?;
            if bytes.len() + chunk.len() > MAX_COVER_BYTES {
                return Err(AppError::invalid(
                    "coverSource",
                    "The cover is larger than 32 MiB",
                ));
            }
            bytes.extend_from_slice(&chunk);
        }
        Ok(bytes)
    }

    pub fn store_bytes(
        &self,
        game_id: &str,
        source: &str,
        bytes: &[u8],
    ) -> AppResult<ProcessedCover> {
        validate_game_id(game_id)?;
        let (format, image) = decode_bounded(bytes)?;
        let digest = hex::encode(Sha256::digest(bytes));
        let directory = self.root.join(game_id);
        std::fs::create_dir_all(&directory)?;

        let original = directory.join(format!("{digest}.{}", extension(format)));
        write_asset(&original, bytes)?;
        let cover_320 = directory.join(format!("{digest}-320.webp"));
        let cover_640 = directory.join(format!("{digest}-640.webp"));
        let resized_640 = resize(&image, 640);
        write_asset(&cover_640, &encode_webp(&resized_640)?)?;
        write_asset(&cover_320, &encode_webp(&resize(&resized_640, 320))?)?;
        Ok(ProcessedCover {
            source: source.to_owned(),
            original: path_string(&original),
            cover_320: path_string(&cover_320),
            cover_640: path_string(&cover_640),
        })
    }

    pub async fn screenshot_thumbnail(&self, url: &str) -> AppResult<String> {
        if !is_vndb_image_url(url) {
            return Err(AppError::invalid(
                "url",
                "Screenshots must come from VNDB over HTTPS",
            ));
        }
        let path = self.screenshot_path(url);
        if path.is_file() {
            return Ok(path_string(&path));
        }
        let bytes = self.download(url).await?;
        tokio::task::spawn_blocking(move || {
            let (_, image) = decode_bounded(&bytes)?;
            if let Some(directory) = path.parent() {
                std::fs::create_dir_all(directory)?;
            }
            write_asset(
                &path,
                &encode_webp(&resize(&image, SCREENSHOT_THUMBNAIL_WIDTH))?,
            )?;
            Ok(path_string(&path))
        })
        .await
        .map_err(|_| AppError::new("io", "The screenshot-processing task stopped unexpectedly"))?
    }

    fn screenshot_path(&self, url: &str) -> PathBuf {
        self.root
            .join(SCREENSHOT_DIRECTORY)
            .join(format!("{}.webp", hex::encode(Sha256::digest(url))))
    }

    pub fn remove_screenshot_thumbnails(&self, urls: &[String]) -> AppResult<()> {
        for url in urls {
            match std::fs::remove_file(self.screenshot_path(url)) {
                Err(error) if error.kind() != std::io::ErrorKind::NotFound => {
                    return Err(error.into());
                }
                _ => {}
            }
        }
        Ok(())
    }

    pub fn remove_game(&self, game_id: &str) -> AppResult<()> {
        validate_game_id(game_id)?;
        let directory = self.root.join(game_id);
        if directory.exists() {
            std::fs::remove_dir_all(directory)?;
        }
        Ok(())
    }

    pub fn remove_orphaned_games(&self, is_known: impl Fn(&str) -> bool) -> AppResult<()> {
        for entry in std::fs::read_dir(&self.root)? {
            let entry = entry?;
            let name = entry.file_name().to_string_lossy().into_owned();
            let abandoned = name.starts_with(PACKAGE_STAGING_PREFIX)
                || (validate_game_id(&name).is_ok() && !is_known(&name));
            if entry.file_type()?.is_dir() && abandoned {
                std::fs::remove_dir_all(entry.path())?;
            }
        }
        Ok(())
    }

    pub fn clear(&self) -> AppResult<()> {
        for entry in std::fs::read_dir(&self.root)? {
            let path = entry?.path();
            if path.is_dir() {
                std::fs::remove_dir_all(path)?;
            }
        }
        Ok(())
    }

    pub fn prune_game(&self, game_id: &str, keep: &[&str]) -> AppResult<()> {
        validate_game_id(game_id)?;
        let directory = self.root.join(game_id);
        if !directory.exists() {
            return Ok(());
        }
        for entry in std::fs::read_dir(directory)? {
            let path = entry?.path();
            if path.is_file() && !keep.iter().any(|kept| Path::new(kept) == path) {
                std::fs::remove_file(path)?;
            }
        }
        Ok(())
    }

    pub fn original_for_game(
        &self,
        game_id: &str,
        stored: Option<&str>,
    ) -> AppResult<Option<PathBuf>> {
        validate_game_id(game_id)?;
        let Some(stored) = stored else {
            return Ok(None);
        };
        let candidate = PathBuf::from(stored);
        let canonical = candidate.canonicalize()?;
        let game_root = self.root.join(game_id).canonicalize()?;
        if !canonical.starts_with(game_root) || !canonical.is_file() {
            return Err(AppError::new(
                "invalid_input",
                "The stored cover path is outside the asset directory",
            ));
        }
        Ok(Some(canonical))
    }
}

fn is_vndb_image_url(value: &str) -> bool {
    reqwest::Url::parse(value).is_ok_and(|url| {
        url.scheme() == "https"
            && url
                .host_str()
                .is_some_and(|host| host == "vndb.org" || host.ends_with(".vndb.org"))
    })
}

fn decode_bounded(bytes: &[u8]) -> AppResult<(ImageFormat, DynamicImage)> {
    if bytes.is_empty() || bytes.len() > MAX_COVER_BYTES {
        return Err(AppError::invalid(
            "coverSource",
            "The cover must be between 1 byte and 32 MiB",
        ));
    }
    let format = image::guess_format(bytes)
        .map_err(|_| AppError::invalid("coverSource", "The file is not a supported image"))?;
    let reader = image::ImageReader::with_format(Cursor::new(bytes), format);
    let (width, height) = reader
        .into_dimensions()
        .map_err(|_| AppError::invalid("coverSource", "The image header is invalid"))?;
    if width == 0
        || height == 0
        || width > MAX_COVER_DIMENSION
        || height > MAX_COVER_DIMENSION
        || u64::from(width) * u64::from(height) > MAX_COVER_PIXELS
    {
        return Err(AppError::invalid(
            "coverSource",
            "The cover dimensions are unsafe",
        ));
    }
    let mut reader = image::ImageReader::with_format(Cursor::new(bytes), format);
    let mut limits = Limits::default();
    limits.max_image_width = Some(MAX_COVER_DIMENSION);
    limits.max_image_height = Some(MAX_COVER_DIMENSION);
    limits.max_alloc = Some(MAX_DECODE_ALLOC);
    reader.limits(limits);
    let image = reader
        .decode()
        .map_err(|_| AppError::invalid("coverSource", "The image could not be decoded"))?;
    Ok((format, image))
}

fn valid_image_mime(value: &str) -> bool {
    matches!(
        value.trim().to_ascii_lowercase().as_str(),
        "image/jpeg" | "image/png" | "image/webp" | "image/gif" | "image/bmp"
    )
}

fn resize(image: &DynamicImage, width: u32) -> DynamicImage {
    if image.width() <= width {
        image.clone()
    } else {
        image.resize(width, u32::MAX, FilterType::Lanczos3)
    }
}

fn encode_webp(image: &DynamicImage) -> AppResult<Vec<u8>> {
    let rgba = image.to_rgba8();
    webp::Encoder::from_rgba(rgba.as_raw(), rgba.width(), rgba.height())
        .encode_simple(false, 92.0)
        .map(|memory| memory.to_vec())
        .map_err(|_| AppError::new("io", "The cover derivative could not be encoded"))
}

fn write_asset(path: &Path, bytes: &[u8]) -> AppResult<()> {
    if std::fs::read(path).is_ok_and(|existing| existing == bytes) {
        return Ok(());
    }
    let temporary = path.with_extension(format!(
        "{}.{}.tmp",
        path.extension()
            .and_then(|value| value.to_str())
            .unwrap_or("file"),
        Uuid::new_v4()
    ));
    let result = (|| {
        let mut file = std::fs::File::create(&temporary)?;
        file.write_all(bytes)?;
        file.sync_all()?;
        replace_asset(path, &temporary)
    })();
    if result.is_err() {
        let _ = std::fs::remove_file(temporary);
    }
    result
}

#[cfg(windows)]
fn replace_asset(target: &Path, temporary: &Path) -> AppResult<()> {
    use std::os::windows::ffi::OsStrExt;
    use windows::Win32::Storage::FileSystem::{
        MOVEFILE_REPLACE_EXISTING, MOVEFILE_WRITE_THROUGH, MoveFileExW,
    };
    use windows::core::PCWSTR;
    let target_name = target
        .file_name()
        .ok_or_else(|| AppError::new("io", "The cover asset path is invalid"))?;
    let target = target
        .parent()
        .ok_or_else(|| AppError::new("io", "The cover asset path is invalid"))?
        .canonicalize()?
        .join(target_name);
    let temporary = temporary.canonicalize()?;
    let wide = |path: &Path| {
        path.as_os_str()
            .encode_wide()
            .chain(Some(0))
            .collect::<Vec<_>>()
    };
    let target = wide(&target);
    let temporary = wide(&temporary);
    unsafe {
        MoveFileExW(
            PCWSTR::from_raw(temporary.as_ptr()),
            PCWSTR::from_raw(target.as_ptr()),
            MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH,
        )
    }
    .map_err(|error| {
        log::error!("atomic cover replacement failed: {error}");
        AppError::new("io", "The cover asset could not be replaced")
    })
}

#[cfg(not(windows))]
fn replace_asset(target: &Path, temporary: &Path) -> AppResult<()> {
    std::fs::rename(temporary, target).map_err(Into::into)
}

fn extension(format: ImageFormat) -> &'static str {
    match format {
        ImageFormat::Jpeg => "jpg",
        ImageFormat::Png => "png",
        ImageFormat::WebP => "webp",
        ImageFormat::Gif => "gif",
        ImageFormat::Bmp => "bmp",
        _ => "img",
    }
}

fn path_string(path: &Path) -> String {
    path.to_string_lossy().into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{ImageBuffer, Rgb};

    #[test]
    fn creates_bounded_webp_derivatives() {
        let root = std::env::temp_dir()
            .join(format!("vnexus-assets-{}", Uuid::new_v4()))
            .join(format!(".staging-{}", Uuid::new_v4()));
        let store = AssetStore::new(&root, Client::new()).unwrap();
        let mut source = Vec::new();
        DynamicImage::ImageRgb8(ImageBuffer::from_pixel(900, 1350, Rgb([10, 20, 30])))
            .write_to(&mut Cursor::new(&mut source), ImageFormat::Png)
            .unwrap();
        let id = Uuid::new_v4().to_string();
        let cover = store.store_bytes(&id, "test.png", &source).unwrap();
        assert_eq!(
            image::image_dimensions(&cover.cover_320).unwrap(),
            (320, 480)
        );
        assert_eq!(
            image::image_dimensions(&cover.cover_640).unwrap(),
            (640, 960)
        );
        std::fs::write(&cover.cover_320, b"corrupt").unwrap();
        std::fs::remove_file(&cover.cover_640).unwrap();
        let regenerated = store.store_bytes(&id, "test.png", &source).unwrap();
        assert_eq!(
            image::image_dimensions(&regenerated.cover_320).unwrap(),
            (320, 480)
        );
        assert_eq!(
            image::image_dimensions(&regenerated.cover_640).unwrap(),
            (640, 960)
        );
    }

    #[test]
    fn removes_only_orphaned_game_folders_and_listed_thumbnails() {
        let root = std::env::temp_dir().join(format!("vnexus-assets-{}", Uuid::new_v4()));
        let store = AssetStore::new(&root, Client::new()).unwrap();
        let known = Uuid::new_v4().to_string();
        let orphan = Uuid::new_v4().to_string();
        let staging = format!("{PACKAGE_STAGING_PREFIX}{}", Uuid::new_v4());
        for directory in [known.as_str(), orphan.as_str(), staging.as_str()] {
            std::fs::create_dir_all(root.join(directory)).unwrap();
        }
        let kept_url = "https://t.vndb.org/sf/01/1.jpg".to_string();
        let removed_url = "https://t.vndb.org/sf/02/2.jpg".to_string();
        for url in [&kept_url, &removed_url] {
            let path = store.screenshot_path(url);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, b"thumbnail").unwrap();
        }

        store.remove_orphaned_games(|id| id == known).unwrap();
        store
            .remove_screenshot_thumbnails(&[removed_url.clone(), removed_url.clone()])
            .unwrap();

        assert!(root.join(&known).is_dir());
        assert!(!root.join(&orphan).exists());
        assert!(!root.join(&staging).exists());
        assert!(store.screenshot_path(&kept_url).is_file());
        assert!(!store.screenshot_path(&removed_url).exists());
    }

    #[test]
    fn validates_supported_remote_mime_types() {
        assert!(valid_image_mime("IMAGE/JPEG"));
        assert!(!valid_image_mime("text/html"));
    }

    #[test]
    fn only_fetches_vndb_screenshots_over_https() {
        assert!(is_vndb_image_url("https://t.vndb.org/sf/12/34512.jpg"));
        assert!(!is_vndb_image_url("http://t.vndb.org/sf/12/34512.jpg"));
        assert!(!is_vndb_image_url("https://t.vndb.org.evil.com/a.jpg"));
        assert!(!is_vndb_image_url("https://evilvndb.org/a.jpg"));
    }

    #[test]
    fn rejects_oversized_dimensions_before_decode() {
        let root = std::env::temp_dir().join(format!("vnexus-assets-{}", Uuid::new_v4()));
        let store = AssetStore::new(&root, Client::new()).unwrap();
        let mut source = Vec::new();
        DynamicImage::ImageRgb8(ImageBuffer::from_pixel(
            MAX_COVER_DIMENSION + 1,
            1,
            Rgb([10, 20, 30]),
        ))
        .write_to(&mut Cursor::new(&mut source), ImageFormat::Png)
        .unwrap();
        let error = store
            .store_bytes(&Uuid::new_v4().to_string(), "wide.png", &source)
            .unwrap_err();
        assert_eq!(error.code, "invalid_input");
    }

    #[test]
    fn uncommitted_package_assets_restore_the_previous_cover() {
        let root = std::env::temp_dir().join(format!("vnexus-assets-{}", Uuid::new_v4()));
        let staging = root.join("staging");
        let target = root.join("covers");
        let id = Uuid::new_v4().to_string();
        std::fs::create_dir_all(target.join(&id)).unwrap();
        std::fs::create_dir_all(staging.join("new").join(&id)).unwrap();
        std::fs::write(target.join(&id).join("old"), b"old").unwrap();
        std::fs::write(staging.join("new").join(&id).join("new"), b"new").unwrap();
        {
            let mut transaction = PackageAssets::new(staging.clone(), target.clone());
            transaction.promote(&id).unwrap();
            assert!(target.join(&id).join("old").is_file());
            assert!(target.join(&id).join("new").is_file());
        }
        assert!(target.join(&id).join("old").is_file());
        assert!(!target.join(id).join("new").exists());
        assert!(!staging.exists());
    }
}
