use super::hook_info::GraphicsOffsets;
use crate::error::{AppError, AppResult};
use sha2::{Digest, Sha256};
use std::{
    os::windows::process::CommandExt,
    path::{Path, PathBuf},
    process::Command,
    sync::OnceLock,
};
use uuid::Uuid;

const HOOK_VERSION: &str = "1.8.8";
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

static OFFSETS_32: OnceLock<GraphicsOffsets> = OnceLock::new();
static OFFSETS_64: OnceLock<GraphicsOffsets> = OnceLock::new();

pub struct HookFiles {
    bundled: PathBuf,
    copies: PathBuf,
}

impl HookFiles {
    pub fn new(bundled: PathBuf, copies: PathBuf) -> Self {
        Self { bundled, copies }
    }

    pub fn inject(&self, pid: u32, is_64bit: bool) -> AppResult<()> {
        let dll = self.unlocked_dll(is_64bit)?;
        let status = self
            .helper("inject-helper", is_64bit)
            .arg(dll)
            .args(["0", &pid.to_string()])
            .status()?;
        if status.success() {
            Ok(())
        } else {
            Err(AppError::new(
                "io",
                format!("The capture hook could not be loaded ({status})"),
            ))
        }
    }

    pub fn offsets(&self, is_64bit: bool) -> AppResult<GraphicsOffsets> {
        let cache = if is_64bit { &OFFSETS_64 } else { &OFFSETS_32 };
        if let Some(offsets) = cache.get() {
            return Ok(*offsets);
        }
        let output = self.helper("get-graphics-offsets", is_64bit).output()?;
        let offsets = GraphicsOffsets::parse(&String::from_utf8_lossy(&output.stdout))
            .ok_or_else(|| AppError::new("io", "The graphics offsets could not be read"))?;
        Ok(*cache.get_or_init(|| offsets))
    }

    pub fn prepare_offsets(&self) {
        for is_64bit in [false, true] {
            if let Err(error) = self.offsets(is_64bit) {
                log::warn!("{} ({}-bit)", error.message, bits(is_64bit));
            }
        }
    }

    pub fn remove_old_versions(&self) {
        let Ok(entries) = std::fs::read_dir(&self.copies) else {
            return;
        };
        for entry in entries.flatten() {
            if entry.file_name() != HOOK_VERSION {
                let _ = std::fs::remove_dir_all(entry.path());
            }
        }
    }

    fn helper(&self, name: &str, is_64bit: bool) -> Command {
        let mut command = Command::new(self.bundled.join(format!("{name}{}.exe", bits(is_64bit))));
        command.creation_flags(CREATE_NO_WINDOW);
        command
    }

    fn unlocked_dll(&self, is_64bit: bool) -> AppResult<PathBuf> {
        let name = format!("graphics-hook{}.dll", bits(is_64bit));
        let source = self.bundled.join(&name);
        let folder = self.copies.join(HOOK_VERSION);
        let copy = folder.join(&name);
        let expected = digest(&source)?;
        if digest(&copy).is_ok_and(|actual| actual == expected) {
            return Ok(copy);
        }
        std::fs::create_dir_all(&folder)?;
        let staged = folder.join(format!(".{}.part", Uuid::new_v4()));
        let replaced =
            std::fs::copy(&source, &staged).and_then(|_| std::fs::rename(&staged, &copy));
        if replaced.is_err() {
            let _ = std::fs::remove_file(&staged);
        }
        replaced?;
        Ok(copy)
    }
}

fn bits(is_64bit: bool) -> &'static str {
    if is_64bit { "64" } else { "32" }
}

fn digest(path: &Path) -> std::io::Result<Vec<u8>> {
    std::fs::read(path).map(|bytes| Sha256::digest(bytes).to_vec())
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Fixture {
        root: PathBuf,
        files: HookFiles,
    }

    impl Fixture {
        fn new() -> Self {
            let root = std::env::temp_dir().join(format!("vnexus-hook-{}", Uuid::new_v4()));
            let bundled = root.join("bundled");
            std::fs::create_dir_all(&bundled).unwrap();
            std::fs::write(bundled.join("graphics-hook64.dll"), "hook").unwrap();
            let files = HookFiles::new(bundled, root.join("copies"));
            Self { root, files }
        }
    }

    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.root);
        }
    }

    #[test]
    fn copies_a_missing_or_damaged_dll_and_keeps_a_matching_one() {
        let fixture = Fixture::new();
        let copy = fixture.files.unlocked_dll(true).unwrap();
        assert_eq!(std::fs::read(&copy).unwrap(), b"hook");

        let created = std::fs::metadata(&copy).unwrap().modified().unwrap();
        fixture.files.unlocked_dll(true).unwrap();
        assert_eq!(
            std::fs::metadata(&copy).unwrap().modified().unwrap(),
            created
        );

        std::fs::write(&copy, "damaged").unwrap();
        fixture.files.unlocked_dll(true).unwrap();
        assert_eq!(std::fs::read(&copy).unwrap(), b"hook");
    }

    #[test]
    fn removes_only_old_versions() {
        let fixture = Fixture::new();
        fixture.files.remove_old_versions();
        let current = fixture.files.unlocked_dll(true).unwrap();
        let old = fixture.root.join("copies").join("1.0.0");
        std::fs::create_dir_all(&old).unwrap();
        fixture.files.remove_old_versions();
        assert!(current.is_file());
        assert!(!old.exists());
    }
}
