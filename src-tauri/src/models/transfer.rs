use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TransferWarning {
    pub category: String,
    pub message: String,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TransferReport {
    pub imported: u64,
    pub replaced: u64,
    pub skipped: u64,
    pub warnings: Vec<TransferWarning>,
}

#[derive(Debug, Clone, Copy, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum ConflictPolicy {
    #[default]
    KeepExisting,
    Replace,
    ImportAsCopy,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PackagePreview {
    pub version: u32,
    pub game_count: u64,
    pub conflict_count: u64,
    pub warnings: Vec<TransferWarning>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TransferProgress {
    pub phase: String,
    pub completed: u64,
    pub total: u64,
}
