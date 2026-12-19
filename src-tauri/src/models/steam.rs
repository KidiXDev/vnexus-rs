use super::LinkedGame;
use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VnRef {
    pub vndb_id: String,
    pub title: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SteamCandidate {
    pub app_id: u32,
    pub name: String,
    pub install_dir: String,
    pub executable_path: Option<String>,
    pub executable_uncertain: bool,
    pub size_on_disk: Option<u64>,
    pub vns: Vec<VnRef>,
    pub existing: Option<LinkedGame>,
}
