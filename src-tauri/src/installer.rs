use crate::error::{AppError, AppResult};
use futures_util::StreamExt;
use sha2::{Digest, Sha256};
use std::{
    fs::File,
    io::Read,
    path::{Path, PathBuf},
    time::Duration,
};
use tokio::io::AsyncWriteExt;
use uuid::Uuid;

const PROGRESS_STEP: u64 = 512 * 1024;

pub type Progress<'a> = &'a (dyn Fn(&str, u64, u64) + Send + Sync);

pub struct PinnedArchive {
    pub label: &'static str,
    pub url: &'static str,
    pub sha256: &'static str,
    pub max_archive: u64,
    pub max_unpacked: u64,
    pub entries: &'static [(&'static str, &'static str)],
    pub verify_files: &'static [&'static str],
    pub marker: &'static str,
    pub version: Option<&'static str>,
}

impl PinnedArchive {
    pub async fn ensure(
        &self,
        destination: &Path,
        progress: Option<Progress<'_>>,
    ) -> AppResult<()> {
        if self.installed(destination).await? {
            return Ok(());
        }
        self.install(destination, progress).await
    }

    pub async fn installed(&self, destination: &Path) -> AppResult<bool> {
        let destination = destination.to_path_buf();
        let verify_files = self.verify_files;
        let marker = self.marker;
        let version = self.version;
        blocking(move || install_valid(&destination, verify_files, marker, version)).await
    }

    pub fn installed_sync(&self, destination: &Path) -> bool {
        install_valid(destination, self.verify_files, self.marker, self.version).unwrap_or(false)
    }

    async fn install(&self, destination: &Path, progress: Option<Progress<'_>>) -> AppResult<()> {
        let parent = destination
            .parent()
            .ok_or_else(|| AppError::new("io", format!("{} folder is invalid", self.label)))?
            .to_path_buf();
        tokio::fs::create_dir_all(&parent).await?;
        let archive = parent.join(format!(".download-{}.zip.part", Uuid::new_v4()));
        if let Err(error) = self.download(&archive, progress).await {
            let _ = tokio::fs::remove_file(&archive).await;
            return Err(error);
        }
        if let Some(progress) = progress {
            progress("extract", 0, 1);
        }
        let spec = ExtractSpec {
            label: self.label,
            max_unpacked: self.max_unpacked,
            entries: self.entries,
            verify_files: self.verify_files,
            marker: self.marker,
            version: self.version,
        };
        let archive_for_install = archive.clone();
        let destination = destination.to_path_buf();
        let result = blocking(move || spec.install(&archive_for_install, &destination)).await;
        let _ = tokio::fs::remove_file(archive).await;
        if result.is_ok()
            && let Some(progress) = progress
        {
            progress("extract", 1, 1);
        }
        result
    }

    async fn download(&self, path: &Path, progress: Option<Progress<'_>>) -> AppResult<()> {
        let label = self.label;
        let client = reqwest::Client::builder()
            .connect_timeout(Duration::from_secs(10))
            .read_timeout(Duration::from_secs(30))
            .user_agent(crate::user_agent())
            .build()
            .map_err(|_| AppError::new("network", format!("{label} download could not start")))?;
        let response = client
            .get(self.url)
            .send()
            .await
            .map_err(|_| AppError::new("network", format!("{label} download failed")))?
            .error_for_status()
            .map_err(|_| AppError::new("network", format!("{label} download was rejected")))?;
        let too_large =
            || AppError::new("network", format!("{label} archive is unexpectedly large"));
        let total = response.content_length().unwrap_or(0);
        if total > self.max_archive {
            return Err(too_large());
        }

        let mut output = tokio::fs::File::create(path).await?;
        let mut stream = response.bytes_stream();
        let mut hasher = Sha256::new();
        let mut size = 0_u64;
        let mut reported = 0_u64;
        while let Some(chunk) = stream.next().await {
            let chunk = chunk.map_err(|_| {
                AppError::new("network", format!("{label} download was interrupted"))
            })?;
            size = size.saturating_add(chunk.len() as u64);
            if size > self.max_archive {
                return Err(too_large());
            }
            hasher.update(&chunk);
            output.write_all(&chunk).await?;
            if let Some(progress) = progress
                && size - reported >= PROGRESS_STEP
            {
                reported = size;
                progress("download", size, total);
            }
        }
        output.sync_all().await?;
        if hex::encode(hasher.finalize()) != self.sha256 {
            return Err(AppError::new(
                "network",
                format!("{label} archive failed integrity verification"),
            ));
        }
        Ok(())
    }
}

struct ExtractSpec {
    label: &'static str,
    max_unpacked: u64,
    entries: &'static [(&'static str, &'static str)],
    verify_files: &'static [&'static str],
    marker: &'static str,
    version: Option<&'static str>,
}

impl ExtractSpec {
    fn install(&self, archive: &Path, destination: &Path) -> AppResult<()> {
        let parent = destination
            .parent()
            .ok_or_else(|| AppError::new("io", format!("{} folder is invalid", self.label)))?;
        let staging = parent.join(format!(".install-{}.staging", Uuid::new_v4()));
        std::fs::create_dir_all(&staging)?;
        let result = self.extract(archive, &staging).and_then(|_| {
            let contents =
                marker_contents(&staging, self.verify_files, self.version).map_err(|_| {
                    AppError::new(
                        "io",
                        format!("{} archive is missing required files", self.label),
                    )
                })?;
            std::fs::write(staging.join(self.marker), contents)?;
            replace_directory(&staging, destination)
        });
        if staging.exists() {
            let _ = std::fs::remove_dir_all(&staging);
        }
        result
    }

    fn extract(&self, archive: &Path, destination: &Path) -> AppResult<()> {
        let invalid = || AppError::new("io", format!("{} archive is invalid", self.label));
        let mut zip = zip::ZipArchive::new(File::open(archive)?).map_err(|_| invalid())?;
        let mut total = 0_u64;
        for index in 0..zip.len() {
            let mut entry = zip.by_index(index).map_err(|_| invalid())?;
            let relative = entry.enclosed_name().ok_or_else(|| {
                AppError::new(
                    "io",
                    format!("{} archive contains an unsafe path", self.label),
                )
            })?;
            let targets = mapped_targets(self.entries, &relative);
            if targets.is_empty() {
                continue;
            }
            if entry
                .unix_mode()
                .is_some_and(|mode| mode & 0o170000 == 0o120000)
            {
                return Err(AppError::new(
                    "io",
                    format!("{} archive contains a symbolic link", self.label),
                ));
            }
            total = total.saturating_add(entry.size().saturating_mul(targets.len() as u64));
            if total > self.max_unpacked {
                return Err(AppError::new(
                    "io",
                    format!("{} archive expands beyond its size limit", self.label),
                ));
            }
            let targets: Vec<PathBuf> = targets
                .iter()
                .map(|target| destination.join(target))
                .collect();
            if entry.is_dir() {
                for target in &targets {
                    std::fs::create_dir_all(target)?;
                }
                continue;
            }
            for target in &targets {
                if let Some(parent) = target.parent() {
                    std::fs::create_dir_all(parent)?;
                }
            }
            {
                let mut output = File::create(&targets[0])?;
                std::io::copy(&mut entry, &mut output)?;
                output.sync_all()?;
            }
            for target in &targets[1..] {
                std::fs::copy(&targets[0], target)?;
            }
        }
        Ok(())
    }
}

fn mapped_targets(entries: &[(&str, &str)], relative: &Path) -> Vec<PathBuf> {
    let name = relative
        .components()
        .map(|component| component.as_os_str().to_string_lossy())
        .collect::<Vec<_>>()
        .join("/");
    entries
        .iter()
        .filter_map(|(prefix, destination)| {
            let rest = name.strip_prefix(prefix)?;
            let target = if rest.is_empty() {
                PathBuf::from(destination)
            } else {
                Path::new(destination).join(rest)
            };
            (!target.as_os_str().is_empty()).then_some(target)
        })
        .collect()
}

fn marker_contents(
    directory: &Path,
    verify_files: &[&str],
    version: Option<&str>,
) -> AppResult<String> {
    let mut lines = Vec::new();
    if let Some(version) = version {
        lines.push(format!("version={version}"));
    }
    for file in verify_files {
        lines.push(hash_file(&directory.join(file))?);
    }
    Ok(lines.join("\n"))
}

pub(crate) fn install_valid(
    directory: &Path,
    verify_files: &[&str],
    marker: &str,
    version: Option<&str>,
) -> AppResult<bool> {
    let marker = directory.join(marker);
    if !marker.is_file()
        || verify_files
            .iter()
            .any(|file| !directory.join(file).is_file())
    {
        return Ok(false);
    }
    let expected = match std::fs::read_to_string(marker) {
        Ok(expected) => expected,
        Err(error) if error.kind() == std::io::ErrorKind::InvalidData => return Ok(false),
        Err(error) => return Err(error.into()),
    };
    Ok(expected.trim() == marker_contents(directory, verify_files, version)?)
}

fn replace_directory(staging: &Path, destination: &Path) -> AppResult<()> {
    let backup = destination.with_extension(format!("old-{}", Uuid::new_v4()));
    if destination.exists() {
        std::fs::rename(destination, &backup)?;
    }
    if let Err(error) = std::fs::rename(staging, destination) {
        if backup.exists() {
            let _ = std::fs::rename(&backup, destination);
        }
        return Err(error.into());
    }
    if backup.exists() {
        let _ = std::fs::remove_dir_all(backup);
    }
    Ok(())
}

pub fn hash_file(path: &Path) -> AppResult<String> {
    let mut file = File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buffer = [0_u8; 64 * 1024];
    loop {
        let read = file.read(&mut buffer)?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }
    Ok(hex::encode(hasher.finalize()))
}

async fn blocking<T, F>(task: F) -> AppResult<T>
where
    T: Send + 'static,
    F: FnOnce() -> AppResult<T> + Send + 'static,
{
    tokio::task::spawn_blocking(task).await.map_err(|error| {
        log::error!("installer task failed: {error}");
        AppError::new("io", "A background operation failed")
    })?
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use zip::write::SimpleFileOptions;

    const SPEC: ExtractSpec = ExtractSpec {
        label: "Test",
        max_unpacked: 1024,
        entries: &[
            ("Root/files/Hook/", ""),
            ("Root/files/runtime/a.dll", "a.dll"),
            ("Root/files/runtime/a.dll", "Tool/a.dll"),
        ],
        verify_files: &["Host.dll", "Tool/a.dll"],
        marker: ".install.sha256",
        version: None,
    };

    fn archive(entries: &[(&str, &[u8])]) -> PathBuf {
        let path = std::env::temp_dir().join(format!("vnexus-installer-{}.zip", Uuid::new_v4()));
        let mut writer = zip::ZipWriter::new(File::create(&path).unwrap());
        for (name, contents) in entries {
            writer
                .start_file(*name, SimpleFileOptions::default())
                .unwrap();
            writer.write_all(contents).unwrap();
        }
        writer.finish().unwrap();
        path
    }

    #[test]
    fn extracts_only_mapped_entries_and_duplicates_shared_files() {
        let archive = archive(&[
            ("Root/files/Hook/Host.dll", b"host"),
            ("Root/files/runtime/a.dll", b"runtime"),
            ("Root/files/unused.bin", b"unused"),
        ]);
        let destination = std::env::temp_dir().join(format!("vnexus-installer-{}", Uuid::new_v4()));
        SPEC.install(&archive, &destination).unwrap();

        assert_eq!(
            std::fs::read(destination.join("Host.dll")).unwrap(),
            b"host"
        );
        assert_eq!(
            std::fs::read(destination.join("a.dll")).unwrap(),
            b"runtime"
        );
        assert_eq!(
            std::fs::read(destination.join("Tool/a.dll")).unwrap(),
            b"runtime"
        );
        assert!(!destination.join("unused.bin").exists());
        assert!(install_valid(&destination, SPEC.verify_files, SPEC.marker, None).unwrap());

        std::fs::write(destination.join("Host.dll"), b"tampered").unwrap();
        assert!(!install_valid(&destination, SPEC.verify_files, SPEC.marker, None).unwrap());
        let _ = std::fs::remove_dir_all(destination);
        let _ = std::fs::remove_file(archive);
    }

    #[test]
    fn rejects_archives_missing_required_files() {
        let archive = archive(&[("Root/files/runtime/a.dll", b"runtime")]);
        let destination = std::env::temp_dir().join(format!("vnexus-installer-{}", Uuid::new_v4()));
        assert!(SPEC.install(&archive, &destination).is_err());
        assert!(!destination.exists());
        let _ = std::fs::remove_file(archive);
    }

    #[test]
    fn detects_luna_versions_and_repairs_unverified_components() {
        use crate::luna_components::{self, ComponentState, LUNA_ARCHIVE};

        let root = std::env::temp_dir().join(format!("vnexus-luna-{}", Uuid::new_v4()));
        let current = luna_components::component_dir(&root);
        let state = || luna_components::detect(&current).state;
        assert_eq!(state(), ComponentState::Missing);

        let archive = archive(&[
            ("LunaTranslator_x64/files/LunaHook/LunaHost64.dll", b"host"),
            ("LunaTranslator_x64/files/LunaHook/LunaHook32.dll", b"32"),
            ("LunaTranslator_x64/files/LunaHook/LunaHook64.dll", b"64"),
            ("LunaTranslator_x64/files/LunaSubprocess32.exe", b"helper32"),
            ("LunaTranslator_x64/files/LunaSubprocess64.exe", b"helper64"),
            ("LunaTranslator_x64/files/Magpie/Magpie.Core.exe", b"magpie"),
        ]);
        let mut spec = ExtractSpec {
            label: LUNA_ARCHIVE.label,
            max_unpacked: LUNA_ARCHIVE.max_unpacked,
            entries: LUNA_ARCHIVE.entries,
            verify_files: LUNA_ARCHIVE.verify_files,
            marker: LUNA_ARCHIVE.marker,
            version: None,
        };
        let legacy = root.join("luna");
        spec.install(&archive, &legacy).unwrap();
        let old_marker = std::fs::read(legacy.join(spec.marker)).unwrap();
        spec.install(&archive, &current).unwrap();
        assert_eq!(state(), ComponentState::Reinstall);

        let previous = root.join("luna-v10.17.1.11");
        spec.version = Some("10.17.1.11");
        spec.install(&archive, &previous).unwrap();
        assert_eq!(state(), ComponentState::UpdateAvailable);
        let previous_status = serde_json::to_value(luna_components::detect(&current)).unwrap();
        assert_eq!(previous_status["installedVersion"], "10.17.1.11");

        spec.version = LUNA_ARCHIVE.version;
        spec.install(&archive, &current).unwrap();
        assert_eq!(state(), ComponentState::Current);
        assert_eq!(std::fs::read(legacy.join(spec.marker)).unwrap(), old_marker);
        std::fs::write(current.join(LUNA_ARCHIVE.verify_files[0]), b"damaged").unwrap();
        assert_eq!(state(), ComponentState::UpdateAvailable);
        std::fs::write(previous.join(spec.marker), b"version=wrong").unwrap();
        assert_eq!(state(), ComponentState::Reinstall);

        let _ = std::fs::remove_dir_all(root);
        let _ = std::fs::remove_file(archive);
    }

    #[test]
    fn maps_prefixes_without_escaping_the_destination() {
        let targets = mapped_targets(SPEC.entries, Path::new("Root/files/Hook/sub/x.dll"));
        assert_eq!(targets, vec![PathBuf::from("sub/x.dll")]);
        assert!(mapped_targets(SPEC.entries, Path::new("Other/x.dll")).is_empty());
        assert!(mapped_targets(SPEC.entries, Path::new("Root/files/Hook")).is_empty());
    }
}
