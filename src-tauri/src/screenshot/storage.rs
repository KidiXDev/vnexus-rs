use super::Frame;
use crate::error::{AppError, AppResult};
use image::{ExtendedColorType, ImageEncoder, codecs::png::PngEncoder};
use std::{
    fs::{File, OpenOptions},
    io::{BufWriter, ErrorKind, Write},
    path::{Path, PathBuf},
};

const MAX_FOLDER_CHARS: usize = 100;
const RESERVED_NAMES: [&str; 4] = ["CON", "PRN", "AUX", "NUL"];
const RESERVED_PORTS: [&str; 2] = ["COM", "LPT"];

pub fn folder_name(title: &str, game_id: &str) -> String {
    let replaced: String = title
        .chars()
        .map(|character| {
            if character.is_control() || r#"<>:"/\|?*"#.contains(character) {
                '_'
            } else {
                character
            }
        })
        .take(MAX_FOLDER_CHARS)
        .collect();
    let name = replaced.trim().trim_end_matches(['.', ' ']);
    if name.is_empty() {
        game_id.to_owned()
    } else if is_reserved(name) {
        format!("_{name}")
    } else {
        name.to_owned()
    }
}

fn is_reserved(name: &str) -> bool {
    let stem = name
        .split('.')
        .next()
        .unwrap_or_default()
        .trim_end()
        .to_ascii_uppercase();
    RESERVED_NAMES.contains(&stem.as_str())
        || RESERVED_PORTS.iter().any(|port| {
            stem.strip_prefix(port).is_some_and(|number| {
                number.chars().count() == 1 && number.chars().all(char::is_numeric)
            })
        })
}

pub fn save(frame: &Frame, folder: &Path, name: &str) -> AppResult<PathBuf> {
    std::fs::create_dir_all(folder)?;
    let (path, file) = create_unique(folder, name)?;
    if let Err(error) = write_png(frame, file) {
        let _ = std::fs::remove_file(&path);
        log::error!("saving {} failed: {error}", path.display());
        return Err(AppError::new("io", "The screenshot could not be saved"));
    }
    Ok(path)
}

fn create_unique(folder: &Path, name: &str) -> std::io::Result<(PathBuf, File)> {
    let mut copy = 1;
    loop {
        let path = folder.join(if copy == 1 {
            format!("{name}.png")
        } else {
            format!("{name} ({copy}).png")
        });
        match OpenOptions::new().write(true).create_new(true).open(&path) {
            Ok(file) => return Ok((path, file)),
            Err(error) if error.kind() == ErrorKind::AlreadyExists => copy += 1,
            Err(error) => return Err(error),
        }
    }
}

fn write_png(frame: &Frame, file: File) -> image::ImageResult<()> {
    let mut output = BufWriter::new(file);
    PngEncoder::new(&mut output).write_image(
        &frame.rgba,
        frame.width,
        frame.height,
        ExtendedColorType::Rgba8,
    )?;
    output.flush()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use uuid::Uuid;

    struct TempFolder(PathBuf);

    impl TempFolder {
        fn new() -> Self {
            Self(std::env::temp_dir().join(format!("vnexus-shot-{}", Uuid::new_v4())))
        }
    }

    impl Drop for TempFolder {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn folder_names_are_valid_on_windows() {
        let name = |title| folder_name(title, "game-id");
        assert_eq!(name("Fate/stay night: Part 1?"), "Fate_stay night_ Part 1_");
        assert_eq!(name("素晴らしき日々"), "素晴らしき日々");
        assert_eq!(name("Wait..."), "Wait");
        assert_eq!(name("con"), "_con");
        assert_eq!(name("LPT1.extra"), "_LPT1.extra");
        assert_eq!(name("Console"), "Console");
        assert_eq!(name(" ... "), "game-id");
        assert_eq!(name(&"あ".repeat(300)).chars().count(), MAX_FOLDER_CHARS);
    }

    #[test]
    fn saves_every_screenshot_under_its_own_name() {
        let folder = TempFolder::new();
        let frame = Frame {
            width: 1,
            height: 1,
            rgba: vec![1, 2, 3, 255],
        };
        let first = save(&frame, &folder.0, "shot").unwrap();
        let second = save(&frame, &folder.0, "shot").unwrap();
        assert_eq!(first, folder.0.join("shot.png"));
        assert_eq!(second, folder.0.join("shot (2).png"));
        let saved = image::open(first).unwrap().to_rgba8();
        assert_eq!(saved.into_raw(), frame.rgba);
    }

    #[test]
    fn a_failed_write_leaves_no_file() {
        let folder = TempFolder::new();
        let empty = Frame {
            width: 0,
            height: 0,
            rgba: Vec::new(),
        };
        assert!(save(&empty, &folder.0, "shot").is_err());
        assert_eq!(std::fs::read_dir(&folder.0).unwrap().count(), 0);
    }
}
