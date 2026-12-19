use super::{ApiPage, VndbClient};
use crate::{error::AppResult, models::VnRef};
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet};

const APP_IDS_PER_REQUEST: usize = 50;

#[derive(Default, Deserialize)]
struct WireRelease {
    #[serde(default)]
    extlinks: Vec<WireExtlink>,
    #[serde(default)]
    vns: Vec<WireReleaseVn>,
}

#[derive(Deserialize)]
struct WireExtlink {
    #[serde(default)]
    name: String,
    #[serde(default)]
    id: Value,
}

#[derive(Deserialize)]
struct WireReleaseVn {
    id: String,
    #[serde(default)]
    title: String,
}

impl VndbClient {
    pub async fn releases_by_steam_ids(
        &self,
        app_ids: &[u32],
    ) -> AppResult<HashMap<u32, Vec<VnRef>>> {
        let mut releases = Vec::new();
        for batch in app_ids.chunks(APP_IDS_PER_REQUEST) {
            for page in 1.. {
                let response: ApiPage<WireRelease> = self
                    .post("/release", &steam_release_query(batch, page))
                    .await?;
                releases.extend(response.results);
                if !response.more {
                    break;
                }
            }
        }
        Ok(group_by_app(releases, app_ids))
    }
}

fn steam_release_query(app_ids: &[u32], page: u32) -> Value {
    let mut filters = vec![json!("or")];
    filters.extend(
        app_ids
            .iter()
            .map(|id| json!(["extlink", "=", ["steam", id]])),
    );
    json!({
        "filters": filters,
        "fields": "extlinks{name,id},vns{id,title}",
        "results": 100,
        "page": page
    })
}

fn group_by_app(releases: Vec<WireRelease>, requested: &[u32]) -> HashMap<u32, Vec<VnRef>> {
    let requested: HashSet<u32> = requested.iter().copied().collect();
    let mut grouped: HashMap<u32, Vec<VnRef>> = HashMap::new();
    for release in releases {
        let app_ids = release
            .extlinks
            .iter()
            .filter(|link| link.name == "steam")
            .filter_map(|link| link_app_id(&link.id))
            .filter(|id| requested.contains(id));
        for app_id in app_ids {
            let vns = grouped.entry(app_id).or_default();
            for vn in &release.vns {
                if !vns.iter().any(|known| known.vndb_id == vn.id) {
                    vns.push(VnRef {
                        vndb_id: vn.id.clone(),
                        title: vn.title.clone(),
                    });
                }
            }
        }
    }
    grouped.retain(|_, vns| !vns.is_empty());
    grouped
}

fn link_app_id(id: &Value) -> Option<u32> {
    match id {
        Value::String(text) => text.parse().ok(),
        Value::Number(number) => number.as_u64().and_then(|id| u32::try_from(id).ok()),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn releases_are_grouped_by_their_steam_link() {
        let releases: Vec<WireRelease> = serde_json::from_value(json!([
            {
                "extlinks": [
                    { "name": "website", "id": "http://5pb.jp/games/steam/steinsgate/en/" },
                    { "name": "steam", "id": "412830" },
                    { "name": "steamdb", "id": "412830" }
                ],
                "vns": [{ "id": "v2002", "title": "STEINS;GATE" }]
            },
            {
                "extlinks": [{ "name": "steam", "id": 412830 }],
                "vns": [{ "id": "v2002", "title": "STEINS;GATE" }]
            },
            {
                "extlinks": [{ "name": "steam", "id": "999" }],
                "vns": [
                    { "id": "v1", "title": "First" },
                    { "id": "v2", "title": "Second" }
                ]
            },
            {
                "extlinks": [{ "name": "steam", "id": "555" }],
                "vns": [{ "id": "v9", "title": "Not requested" }]
            }
        ]))
        .unwrap();
        let grouped = group_by_app(releases, &[412830, 999, 1905180]);
        assert_eq!(grouped.len(), 2);
        assert_eq!(
            grouped[&412830],
            vec![VnRef {
                vndb_id: "v2002".into(),
                title: "STEINS;GATE".into()
            }]
        );
        assert_eq!(grouped[&999].len(), 2);
    }

    #[test]
    fn queries_join_app_ids_with_or_and_page() {
        let ids: Vec<u32> = (1..=120).collect();
        let batches: Vec<_> = ids.chunks(APP_IDS_PER_REQUEST).collect();
        assert_eq!(batches.len(), 3);
        let query = steam_release_query(batches[0], 2);
        assert_eq!(query["filters"][0], "or");
        assert_eq!(query["filters"].as_array().unwrap().len(), 51);
        assert_eq!(query["filters"][1], json!(["extlink", "=", ["steam", 1]]));
        assert_eq!(query["page"], 2);
    }
}
