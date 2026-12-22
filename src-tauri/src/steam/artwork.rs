use crate::error::{AppError, AppResult};
use reqwest::{Client, Url};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{collections::HashMap, time::Duration};

const STORE_ITEMS_URL: &str = "https://api.steampowered.com/IStoreBrowseService/GetItems/v1/";
const ASSET_ROOT: &str = "https://shared.steamstatic.com/store_item_assets/";
const APPS_PER_REQUEST: usize = 50;
const REQUEST_TIMEOUT: Duration = Duration::from_secs(10);

#[derive(Deserialize)]
struct StoreItems {
    response: StoreItemList,
}

#[derive(Deserialize)]
struct StoreItemList {
    #[serde(default)]
    store_items: Vec<StoreItem>,
}

#[derive(Deserialize)]
struct StoreItem {
    #[serde(default)]
    appid: u32,
    #[serde(default)]
    assets: Option<StoreAssets>,
}

#[derive(Deserialize)]
struct StoreAssets {
    #[serde(default)]
    asset_url_format: String,
    library_capsule: Option<String>,
    library_capsule_2x: Option<String>,
}

impl StoreAssets {
    fn capsule_url(&self) -> Option<String> {
        let file = self
            .library_capsule_2x
            .as_ref()
            .or(self.library_capsule.as_ref())
            .filter(|file| !file.is_empty())?;
        self.asset_url_format
            .contains("${FILENAME}")
            .then(|| format!("{ASSET_ROOT}{}", self.asset_url_format).replace("${FILENAME}", file))
    }
}

pub async fn library_capsules(client: &Client, app_ids: &[u32]) -> AppResult<HashMap<u32, String>> {
    let mut capsules = HashMap::new();
    for batch in app_ids.chunks(APPS_PER_REQUEST) {
        let items = client
            .get(store_items_url(batch)?)
            .timeout(REQUEST_TIMEOUT)
            .send()
            .await
            .and_then(reqwest::Response::error_for_status)
            .map_err(unavailable)?
            .json::<StoreItems>()
            .await
            .map_err(unavailable)?;
        capsules.extend(capsule_urls(items));
    }
    Ok(capsules)
}

fn store_items_url(app_ids: &[u32]) -> AppResult<Url> {
    let ids: Vec<Value> = app_ids.iter().map(|id| json!({ "appid": id })).collect();
    let query = json!({
        "ids": ids,
        "context": { "language": "english", "country_code": "US" },
        "data_request": { "include_assets": true }
    });
    Url::parse_with_params(STORE_ITEMS_URL, [("input_json", query.to_string())])
        .map_err(|_| AppError::new("network", "The Steam artwork address is invalid"))
}

fn capsule_urls(items: StoreItems) -> impl Iterator<Item = (u32, String)> {
    items
        .response
        .store_items
        .into_iter()
        .filter_map(|item| Some((item.appid, item.assets?.capsule_url()?)))
}

fn unavailable(error: reqwest::Error) -> AppError {
    log::warn!("Steam artwork lookup failed: {error}");
    AppError::new("network", "Steam artwork could not be loaded")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn capsules_prefer_the_large_version_and_skip_apps_without_one() {
        let items = serde_json::from_value(json!({ "response": { "store_items": [
            {
                "appid": 3418570,
                "assets": {
                    "asset_url_format": "steam/apps/3418570/${FILENAME}?t=1756793980",
                    "library_capsule": "ebc9/library_600x900.jpg",
                    "library_capsule_2x": "ebc9/library_600x900_2x.jpg"
                }
            },
            {
                "appid": 10,
                "assets": {
                    "asset_url_format": "steam/apps/10/${FILENAME}",
                    "library_capsule": "library_600x900.jpg"
                }
            },
            { "appid": 20, "assets": { "asset_url_format": "steam/apps/20/${FILENAME}" } },
            { "id": 999999999, "success": 15 }
        ] } }))
        .unwrap();
        let capsules: HashMap<_, _> = capsule_urls(items).collect();
        assert_eq!(capsules.len(), 2);
        assert_eq!(
            capsules[&3418570],
            "https://shared.steamstatic.com/store_item_assets/steam/apps/3418570/ebc9/library_600x900_2x.jpg?t=1756793980"
        );
        assert_eq!(
            capsules[&10],
            "https://shared.steamstatic.com/store_item_assets/steam/apps/10/library_600x900.jpg"
        );
    }
}
