use crate::{
    error::{AppError, AppResult},
    models::{
        VndbCharacter, VndbExternalLink, VndbImage, VndbOverview, VndbScreenshot, VndbSearchItem,
        VndbTrait, VndbVoiceActor,
    },
    validation::normalized_rating,
};
use reqwest::{StatusCode, header::RETRY_AFTER};
use serde::{Deserialize, de::DeserializeOwned};
use serde_json::{Value, json};
use std::{
    collections::{HashMap, VecDeque},
    time::{Duration, Instant},
};
use tokio::sync::Mutex;

const API_ROOT: &str = "https://api.vndb.org/kana";
const RATE_WINDOW: Duration = Duration::from_secs(300);
const RATE_LIMIT: usize = 190;
const MAX_ATTEMPTS: usize = 3;

pub struct VndbClient {
    http: reqwest::Client,
    requests: Mutex<VecDeque<Instant>>,
}

impl VndbClient {
    pub fn new() -> AppResult<Self> {
        let http = reqwest::Client::builder()
            .connect_timeout(Duration::from_secs(5))
            .timeout(Duration::from_secs(15))
            .user_agent(concat!("VNexus/", env!("CARGO_PKG_VERSION")))
            .build()
            .map_err(|error| {
                log::error!("failed to create VNDB client: {error}");
                AppError::new("network", "VNDB networking could not be initialized")
            })?;
        Ok(Self {
            http,
            requests: Mutex::new(VecDeque::new()),
        })
    }

    pub async fn search(&self, query: &str) -> AppResult<Vec<VndbSearchItem>> {
        let query = query.trim();
        if query.is_empty() || query.chars().count() > 200 {
            return Err(AppError::invalid(
                "query",
                "Search must contain between 1 and 200 characters",
            ));
        }

        let page: ApiPage<WireVn> = self
            .post(
                "/vn",
                &json!({
                    "filters": ["search", "=", query],
                    "fields": "title,alttitle,released,rating,developers{name},image{url,dims,sexual,violence,thumbnail}",
                    "sort": "searchrank",
                    "results": 10
                }),
            )
            .await?;

        Ok(page.results.into_iter().map(WireVn::into_search).collect())
    }

    pub async fn overview(&self, id: &str) -> AppResult<VndbOverview> {
        validate_vn_id(id)?;
        let page: ApiPage<WireVn> = self
            .post(
                "/vn",
                &json!({
                    "filters": ["id", "=", id],
                    "fields": "title,alttitle,released,rating,description,platforms,developers{name},tags{name,spoiler},image{url,dims,sexual,violence,thumbnail},extlinks{url,label,name}",
                    "results": 1
                }),
            )
            .await?;
        page.results
            .into_iter()
            .next()
            .map(WireVn::into_overview)
            .ok_or_else(|| AppError::not_found("Visual novel"))
    }

    pub async fn screenshots(&self, id: &str) -> AppResult<Vec<VndbScreenshot>> {
        validate_vn_id(id)?;
        let page: ApiPage<WireVn> = self
            .post(
                "/vn",
                &json!({
                    "filters": ["id", "=", id],
                    "fields": "screenshots{url,dims,sexual,violence,thumbnail}",
                    "results": 1
                }),
            )
            .await?;
        let vn = page
            .results
            .into_iter()
            .next()
            .ok_or_else(|| AppError::not_found("Visual novel"))?;
        Ok(vn
            .screenshots
            .into_iter()
            .map(|image| VndbScreenshot {
                image: image.into_model(),
            })
            .collect())
    }

    pub async fn characters(&self, id: &str) -> AppResult<Vec<VndbCharacter>> {
        validate_vn_id(id)?;
        let (characters, voices) =
            tokio::try_join!(self.character_pages(id), self.voice_actors(id),)?;

        Ok(characters
            .into_iter()
            .filter_map(|character| character.into_model(id, &voices))
            .collect())
    }

    async fn character_pages(&self, id: &str) -> AppResult<Vec<WireCharacter>> {
        let mut characters = Vec::new();
        for page_number in 1..=100 {
            let page: ApiPage<WireCharacter> = self
                .post(
                    "/character",
                    &json!({
                        "filters": ["vn", "=", ["id", "=", id]],
                        "fields": "id,name,original,description,image{url,dims,sexual,violence},blood_type,height,weight,bust,waist,hips,age,birthday,sex,gender,traits{name,group_name,spoiler},vns{id,role,spoiler}",
                        "results": 100,
                        "page": page_number
                    }),
                )
                .await?;
            characters.extend(page.results);
            if !page.more {
                return Ok(characters);
            }
        }
        Err(AppError::new(
            "network",
            "VNDB returned too many character pages",
        ))
    }

    async fn voice_actors(&self, id: &str) -> AppResult<HashMap<String, Vec<VndbVoiceActor>>> {
        let page: ApiPage<WireVn> = self
            .post(
                "/vn",
                &json!({
                    "filters": ["id", "=", id],
                    "fields": "va{note,staff{id,name},character{id}}",
                    "results": 1
                }),
            )
            .await?;
        let mut grouped = HashMap::<String, Vec<VndbVoiceActor>>::new();
        if let Some(vn) = page.results.into_iter().next() {
            for voice in vn.va {
                grouped
                    .entry(voice.character.id)
                    .or_default()
                    .push(VndbVoiceActor {
                        staff_id: voice.staff.id,
                        name: voice.staff.name,
                        note: voice.note,
                    });
            }
        }
        Ok(grouped)
    }

    async fn post<T: DeserializeOwned>(&self, path: &str, body: &Value) -> AppResult<T> {
        let mut last_retry_after = None;
        for attempt in 0..MAX_ATTEMPTS {
            self.acquire_rate_slot().await;
            let response = match self
                .http
                .post(format!("{API_ROOT}{path}"))
                .json(body)
                .send()
                .await
            {
                Ok(response) => response,
                Err(error) if attempt + 1 < MAX_ATTEMPTS => {
                    log::debug!("VNDB request attempt {} failed: {error}", attempt + 1);
                    tokio::time::sleep(backoff(attempt)).await;
                    continue;
                }
                Err(error) => return Err(network_error(error)),
            };

            let status = response.status();
            if status.is_success() {
                return response.json().await.map_err(|error| {
                    log::error!("invalid VNDB response: {error}");
                    AppError::new("network", "VNDB returned an invalid response")
                });
            }

            let retry_after = response
                .headers()
                .get(RETRY_AFTER)
                .and_then(|value| value.to_str().ok())
                .and_then(parse_retry_after);
            if retryable(status) && attempt + 1 < MAX_ATTEMPTS {
                let delay = retry_after.unwrap_or_else(|| backoff(attempt));
                last_retry_after = retry_after;
                tokio::time::sleep(delay).await;
                continue;
            }
            return Err(status_error(status, retry_after.or(last_retry_after)));
        }
        unreachable!("the bounded retry loop always returns")
    }

    async fn acquire_rate_slot(&self) {
        loop {
            let wait = {
                let now = Instant::now();
                let mut requests = self.requests.lock().await;
                while requests
                    .front()
                    .is_some_and(|request| now.duration_since(*request) >= RATE_WINDOW)
                {
                    requests.pop_front();
                }
                if requests.len() < RATE_LIMIT {
                    requests.push_back(now);
                    None
                } else {
                    requests
                        .front()
                        .map(|oldest| RATE_WINDOW.saturating_sub(now.duration_since(*oldest)))
                }
            };
            match wait {
                Some(delay) => tokio::time::sleep(delay).await,
                None => return,
            }
        }
    }
}

fn validate_vn_id(id: &str) -> AppResult<()> {
    if id.len() < 2
        || !id.starts_with('v')
        || id.as_bytes()[1] == b'0'
        || !id.as_bytes()[1..].iter().all(u8::is_ascii_digit)
    {
        return Err(AppError::invalid("vndbId", "VNDB ID must look like v123"));
    }
    Ok(())
}

fn retryable(status: StatusCode) -> bool {
    matches!(
        status,
        StatusCode::TOO_MANY_REQUESTS | StatusCode::INTERNAL_SERVER_ERROR | StatusCode::BAD_GATEWAY
    )
}

fn parse_retry_after(value: &str) -> Option<Duration> {
    value.trim().parse::<u64>().ok().map(Duration::from_secs)
}

fn backoff(attempt: usize) -> Duration {
    Duration::from_millis(250 * (1_u64 << attempt.min(2)))
}

fn network_error(error: reqwest::Error) -> AppError {
    log::debug!("VNDB network error: {error}");
    if error.is_connect() {
        AppError::new("offline", "VNDB could not be reached")
    } else {
        AppError::new("network", "The VNDB request failed")
    }
}

fn status_error(status: StatusCode, retry_after: Option<Duration>) -> AppError {
    match status {
        StatusCode::BAD_REQUEST => AppError::new("invalid_input", "VNDB rejected the request"),
        StatusCode::UNAUTHORIZED => AppError::new("network", "VNDB rejected the client"),
        StatusCode::NOT_FOUND => AppError::not_found("VNDB resource"),
        StatusCode::TOO_MANY_REQUESTS => {
            let retry_after = retry_after.unwrap_or(Duration::from_secs(1));
            AppError::new("rate_limited", "VNDB rate limit reached")
                .with_retry_after(retry_after.as_millis().min(u64::MAX as u128) as u64)
        }
        _ => AppError::new("network", format!("VNDB request failed ({status})")),
    }
}

#[derive(Deserialize)]
struct ApiPage<T> {
    #[serde(default)]
    results: Vec<T>,
    #[serde(default)]
    more: bool,
}

#[derive(Default, Deserialize)]
struct WireVn {
    id: String,
    #[serde(default)]
    title: String,
    alttitle: Option<String>,
    released: Option<String>,
    rating: Option<f32>,
    description: Option<String>,
    #[serde(default)]
    platforms: Vec<String>,
    image: Option<WireImage>,
    #[serde(default)]
    developers: Vec<WireName>,
    #[serde(default)]
    tags: Vec<WireName>,
    #[serde(default)]
    screenshots: Vec<WireImage>,
    #[serde(default)]
    extlinks: Vec<WireLink>,
    #[serde(default)]
    va: Vec<WireVoice>,
}

impl WireVn {
    fn rating(&self) -> Option<f32> {
        self.rating
            .and_then(|rating| normalized_rating(rating.into()))
    }

    fn into_search(self) -> VndbSearchItem {
        let rating = self.rating();
        VndbSearchItem {
            vndb_id: self.id,
            title: self.title,
            alternate_title: self.alttitle,
            released: self.released,
            rating,
            developers: self.developers.into_iter().map(|item| item.name).collect(),
            image: self.image.map(WireImage::into_model),
        }
    }

    fn into_overview(self) -> VndbOverview {
        let rating = self.rating();
        VndbOverview {
            vndb_id: self.id,
            title: self.title,
            alternate_title: self.alttitle,
            description: self.description.unwrap_or_default(),
            released: self.released,
            rating,
            developers: self.developers.into_iter().map(|item| item.name).collect(),
            platforms: self.platforms,
            tags: self.tags.into_iter().map(|item| item.name).collect(),
            image: self.image.map(WireImage::into_model),
            external_links: self
                .extlinks
                .into_iter()
                .filter_map(WireLink::into_model)
                .collect(),
        }
    }
}

#[derive(Default, Deserialize)]
struct WireImage {
    #[serde(default)]
    url: String,
    thumbnail: Option<String>,
    dims: Option<[u32; 2]>,
    #[serde(default)]
    sexual: f32,
    #[serde(default)]
    violence: f32,
}

impl WireImage {
    fn into_model(self) -> VndbImage {
        VndbImage {
            url: self.url,
            thumbnail_url: self.thumbnail,
            width: self.dims.map(|dims| dims[0]),
            height: self.dims.map(|dims| dims[1]),
            sexual: self.sexual,
            violence: self.violence,
        }
    }
}

#[derive(Default, Deserialize)]
struct WireName {
    #[serde(default)]
    name: String,
}

#[derive(Default, Deserialize)]
struct WireLink {
    #[serde(default)]
    url: String,
    label: Option<String>,
    name: Option<String>,
}

impl WireLink {
    fn into_model(self) -> Option<VndbExternalLink> {
        let url = reqwest::Url::parse(&self.url).ok()?;
        (url.scheme() == "https").then(|| VndbExternalLink {
            label: self
                .label
                .or(self.name)
                .filter(|label| !label.trim().is_empty())
                .unwrap_or_else(|| "External link".to_string()),
            url: url.to_string(),
        })
    }
}

#[derive(Default, Deserialize)]
struct WireVoice {
    note: Option<String>,
    #[serde(default)]
    staff: WireIdName,
    #[serde(default)]
    character: WireIdName,
}

#[derive(Default, Deserialize)]
struct WireIdName {
    #[serde(default)]
    id: String,
    #[serde(default)]
    name: String,
}

#[derive(Default, Deserialize)]
struct WireCharacter {
    id: String,
    #[serde(default)]
    name: String,
    original: Option<String>,
    description: Option<String>,
    image: Option<WireImage>,
    blood_type: Option<String>,
    height: Option<u16>,
    weight: Option<u16>,
    bust: Option<u16>,
    waist: Option<u16>,
    hips: Option<u16>,
    age: Option<u16>,
    birthday: Option<Vec<u8>>,
    sex: Option<Value>,
    gender: Option<Value>,
    #[serde(default)]
    traits: Vec<WireTrait>,
    #[serde(default)]
    vns: Vec<WireCharacterVn>,
}

impl WireCharacter {
    fn into_model(
        self,
        vn_id: &str,
        voices: &HashMap<String, Vec<VndbVoiceActor>>,
    ) -> Option<VndbCharacter> {
        let appearance = self.vns.iter().find(|vn| vn.id == vn_id)?;
        let measurements = match (self.bust, self.waist, self.hips) {
            (Some(bust), Some(waist), Some(hips)) => Some(vec![bust, waist, hips]),
            _ => None,
        };
        Some(VndbCharacter {
            voice_actors: voices.get(&self.id).cloned().unwrap_or_default(),
            vndb_id: self.id,
            name: self.name,
            original_name: self.original,
            description: self.description.unwrap_or_default(),
            image: self.image.map(WireImage::into_model),
            role: appearance.role.clone(),
            spoiler: appearance.spoiler,
            sex: self.sex.as_ref().and_then(display_value),
            gender: self.gender.as_ref().and_then(display_value),
            age: self.age,
            birthday: self.birthday,
            height: self.height,
            weight: self.weight,
            blood_type: self.blood_type,
            measurements,
            traits: self.traits.into_iter().map(WireTrait::into_model).collect(),
        })
    }
}

fn display_value(value: &Value) -> Option<String> {
    match value {
        Value::String(text) if !text.is_empty() => Some(text.clone()),
        Value::Array(values) => {
            let parts: Vec<_> = values
                .iter()
                .filter_map(Value::as_str)
                .filter(|part| !part.is_empty())
                .collect();
            (!parts.is_empty()).then(|| parts.join("/"))
        }
        _ => None,
    }
}

#[derive(Default, Deserialize)]
struct WireTrait {
    #[serde(default)]
    id: String,
    #[serde(default)]
    name: String,
    group_name: Option<String>,
    #[serde(default)]
    spoiler: u8,
}

impl WireTrait {
    fn into_model(self) -> VndbTrait {
        VndbTrait {
            id: self.id,
            name: self.name,
            group_name: self.group_name,
            spoiler: self.spoiler,
        }
    }
}

#[derive(Default, Deserialize)]
struct WireCharacterVn {
    #[serde(default)]
    id: String,
    #[serde(default)]
    role: String,
    #[serde(default)]
    spoiler: u8,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_vn_ids_and_retry_after() {
        assert!(validate_vn_id("v1").is_ok());
        assert!(validate_vn_id("v012").is_err());
        assert!(validate_vn_id("c12").is_err());
        assert_eq!(parse_retry_after(" 3 "), Some(Duration::from_secs(3)));
        assert_eq!(parse_retry_after("tomorrow"), None);
    }

    #[test]
    fn scales_search_and_overview_ratings_to_ten() {
        let wire = || WireVn {
            id: "v1".into(),
            rating: Some(83.2),
            ..WireVn::default()
        };
        assert_eq!(wire().into_search().rating, Some(8.32));
        assert_eq!(wire().into_overview().rating, Some(8.32));
    }

    #[test]
    fn maps_unknown_gender_pairs_without_an_enum_failure() {
        let value = json!(["x", "n"]);
        assert_eq!(display_value(&value).as_deref(), Some("x/n"));
        assert_eq!(display_value(&Value::Null), None);
    }

    #[test]
    fn rejects_non_https_external_links() {
        let http = WireLink {
            url: "http://example.com".into(),
            label: None,
            name: None,
        };
        assert!(http.into_model().is_none());
        let https = WireLink {
            url: "https://example.com/page".into(),
            label: Some("Site".into()),
            name: None,
        };
        assert_eq!(https.into_model().unwrap().label, "Site");
    }
}
