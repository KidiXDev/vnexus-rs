use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PairedDevice {
    pub fingerprint: String,
    pub name: String,
    pub paired_at_unix: u64,
    pub last_seen_unix: u64,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PairingCode {
    pub pin: String,
    pub seconds_left: u64,
    pub fingerprint: String,
    pub server_name: String,
    pub port: u16,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum StreamState {
    #[default]
    Idle,
    Listening,
    Waiting,
    Streaming,
    Failed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum HostingKind {
    Game,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", default)]
pub struct PairingStatus {
    pub active: bool,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RemoteClient {
    pub device_name: String,
    pub fingerprint: String,
    #[serde(default)]
    pub address: Option<String>,
    #[serde(default)]
    pub screen_width: Option<u32>,
    #[serde(default)]
    pub screen_height: Option<u32>,
    #[serde(default)]
    pub connected_at_unix: Option<u64>,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", default)]
pub struct RemotePlayStatus {
    pub state: StreamState,
    pub hosting: Option<HostingKind>,
    pub pairing: PairingStatus,
    pub address: Option<String>,
    pub port: Option<u16>,
    pub discovery_port: Option<u16>,
    pub server_name: Option<String>,
    pub fingerprint: Option<String>,
    pub encoder: Option<String>,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub fps: Option<u32>,
    pub bitrate_kbps: Option<u32>,
    pub frames_sent: Option<u64>,
    pub client: Option<RemoteClient>,
    pub failure: Option<String>,
    pub last_error: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum RemotePlayCheckStatus {
    Pass,
    Warn,
    Fail,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum RemotePlayDiagnosticVerdict {
    Ready,
    Attention,
    Issue,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RemotePlayDiagnosticCheck {
    pub id: String,
    pub label: String,
    pub status: RemotePlayCheckStatus,
    pub detail: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RemotePlayDiagnostics {
    pub verdict: RemotePlayDiagnosticVerdict,
    pub summary: String,
    pub checked_at_unix: u64,
    pub local_rtt_ms: Option<f64>,
    pub checks: Vec<RemotePlayDiagnosticCheck>,
}
