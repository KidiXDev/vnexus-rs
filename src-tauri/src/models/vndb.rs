use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VndbImage {
    pub url: String,
    pub thumbnail_url: Option<String>,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub sexual: f32,
    pub violence: f32,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VndbSearchItem {
    pub vndb_id: String,
    pub title: String,
    pub alternate_title: Option<String>,
    pub released: Option<String>,
    pub rating: Option<f32>,
    pub developers: Vec<String>,
    pub image: Option<VndbImage>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VndbExternalLink {
    pub label: String,
    pub url: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VndbOverview {
    pub vndb_id: String,
    pub title: String,
    pub alternate_title: Option<String>,
    pub description: String,
    pub released: Option<String>,
    pub rating: Option<f32>,
    pub developers: Vec<String>,
    pub platforms: Vec<String>,
    pub tags: Vec<String>,
    pub image: Option<VndbImage>,
    pub external_links: Vec<VndbExternalLink>,
}

impl VndbOverview {
    pub fn cover_url(&self) -> Option<String> {
        self.image.as_ref().map(|image| image.url.clone())
    }
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VndbScreenshot {
    pub image: VndbImage,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VndbVoiceActor {
    pub staff_id: String,
    pub name: String,
    pub note: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VndbTrait {
    pub id: String,
    pub name: String,
    pub group_name: Option<String>,
    pub spoiler: u8,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VndbCharacter {
    pub vndb_id: String,
    pub name: String,
    pub original_name: Option<String>,
    pub description: String,
    pub image: Option<VndbImage>,
    pub role: String,
    pub spoiler: u8,
    pub sex: Option<String>,
    pub gender: Option<String>,
    pub age: Option<u16>,
    pub birthday: Option<Vec<u8>>,
    pub height: Option<u16>,
    pub weight: Option<u16>,
    pub blood_type: Option<String>,
    pub measurements: Option<Vec<u16>>,
    pub traits: Vec<VndbTrait>,
    pub voice_actors: Vec<VndbVoiceActor>,
}
