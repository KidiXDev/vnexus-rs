use std::{
    fs,
    path::{Path, PathBuf},
};

const MIN_PREFIX_LENGTH: usize = 4;

const HELPER_MARKERS: [&str; 10] = [
    "unins",
    "setup",
    "redist",
    "dotnet",
    "unitycrashhandler",
    "crashpad",
    "crashreport",
    "updater",
    "config",
    "setting",
];

#[derive(Debug, PartialEq)]
pub struct ExecutableGuess {
    pub path: PathBuf,
    pub uncertain: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum NameMatch {
    None,
    TitlePrefix,
    Exact,
}

struct Candidate {
    path: PathBuf,
    name_match: NameMatch,
    steam_api_neighbor: bool,
    size: u64,
}

pub fn detect_executable(install_dir: &Path, names: &[&str]) -> Option<ExecutableGuess> {
    let targets: Vec<String> = names
        .iter()
        .map(|name| normalize(name))
        .filter(|target| !target.is_empty())
        .collect();
    let mut candidates: Vec<Candidate> = folders(install_dir)
        .into_iter()
        .flat_map(|folder| executables_in(&folder, &targets))
        .collect();
    candidates.sort_by_key(|candidate| {
        std::cmp::Reverse((
            candidate.name_match,
            candidate.steam_api_neighbor,
            candidate.size,
        ))
    });
    let uncertain = candidates.len() > 1 && candidates[0].name_match != NameMatch::Exact;
    candidates.into_iter().next().map(|best| ExecutableGuess {
        path: best.path,
        uncertain,
    })
}

fn folders(install_dir: &Path) -> Vec<PathBuf> {
    let mut folders = vec![install_dir.to_path_buf()];
    if let Ok(entries) = fs::read_dir(install_dir) {
        folders.extend(
            entries
                .flatten()
                .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir()))
                .map(|entry| entry.path()),
        );
    }
    folders
}

fn executables_in(folder: &Path, targets: &[String]) -> Vec<Candidate> {
    let Ok(entries) = fs::read_dir(folder) else {
        return Vec::new();
    };
    let steam_api_neighbor = ["steam_api.dll", "steam_api64.dll"]
        .iter()
        .any(|dll| folder.join(dll).is_file());
    entries
        .flatten()
        .filter_map(|entry| {
            let path = entry.path();
            let is_exe = path
                .extension()
                .is_some_and(|extension| extension.eq_ignore_ascii_case("exe"));
            let stem = path.file_stem()?.to_string_lossy().to_lowercase();
            let metadata = entry.metadata().ok()?;
            if !is_exe || !metadata.is_file() || is_helper(&stem) {
                return None;
            }
            let stem = normalize(&stem);
            let bare_stem = stem.strip_suffix("64").unwrap_or(&stem);
            Some(Candidate {
                name_match: name_match(&stem, bare_stem, targets),
                steam_api_neighbor,
                size: metadata.len(),
                path,
            })
        })
        .collect()
}

fn name_match(stem: &str, bare_stem: &str, targets: &[String]) -> NameMatch {
    if targets
        .iter()
        .any(|target| target == stem || target == bare_stem)
    {
        NameMatch::Exact
    } else if bare_stem.len() >= MIN_PREFIX_LENGTH
        && targets.iter().any(|target| target.starts_with(bare_stem))
    {
        NameMatch::TitlePrefix
    } else {
        NameMatch::None
    }
}

fn is_helper(stem: &str) -> bool {
    HELPER_MARKERS.iter().any(|marker| stem.contains(marker))
}

fn normalize(value: &str) -> String {
    value
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .map(|c| c.to_ascii_lowercase())
        .collect()
}
