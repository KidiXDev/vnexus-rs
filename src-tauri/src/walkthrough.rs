use crate::{
    error::{AppError, AppResult},
    models::{Walkthrough, WalkthroughPage},
};
mod page;

use reqwest::Url;
use serde::{Deserialize, Serialize};
use std::{
    collections::HashSet,
    net::{Ipv4Addr, SocketAddr},
    path::PathBuf,
    sync::Arc,
    time::Duration,
};
use time::OffsetDateTime;
use tokio::sync::Mutex;

const SOURCES: [&str; 3] = [
    "https://seiya-saiga.com/game/kouryaku.html",
    "https://galge.seiya-saiga.com/game/kouryaku.html",
    "https://galge.seiya-saiga.com/",
];
const DNS_ENDPOINT: &str = "https://cloudflare-dns.com/dns-query";
const REFRESH_AFTER_SECS: i64 = 12 * 60 * 60;
const RETRY_AFTER_SECS: i64 = 30 * 60;
const MAX_PAGE_BYTES: usize = 8 * 1024 * 1024;
const MIN_SCORE: f64 = 0.85;
const CONSOLE_ONLY_PENALTY: f64 = 0.97;
const DIGIT_MISMATCH_PENALTY: f64 = 0.5;
const EDITION_MARKERS: [&str; 8] = [
    "switch版",
    "ps4版",
    "ps5版",
    "psvita版",
    "vita版",
    "pc版",
    "steam版",
    "全年齢版",
];
const CONSOLE_MARKERS: [&str; 4] = ["switch", "ps4", "ps5", "vita"];
const PC_MARKERS: [&str; 2] = ["pc", "steam"];
const SUBTITLE_DELIMITERS: [&str; 5] = ["～", "〜", "~", "－", " -"];

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct StoredCatalog {
    fetched_at: i64,
    links: Vec<Walkthrough>,
}

struct Catalog {
    refresh_at: i64,
    links: Vec<Walkthrough>,
    entries: Vec<Entry>,
}

struct Entry {
    key: TitleKey,
    console_only: bool,
}

pub struct WalkthroughFinder {
    http: reqwest::Client,
    cache_path: PathBuf,
    catalog: Mutex<Option<Arc<Catalog>>>,
}

#[derive(Deserialize)]
struct DnsAnswer {
    #[serde(rename = "type")]
    record_type: u16,
    data: String,
}

#[derive(Deserialize)]
struct DnsLookup {
    #[serde(rename = "Answer", default)]
    answers: Vec<DnsAnswer>,
}

impl DnsLookup {
    fn addresses(&self) -> Vec<SocketAddr> {
        self.answers
            .iter()
            .filter(|answer| answer.record_type == 1)
            .filter_map(|answer| answer.data.parse::<Ipv4Addr>().ok())
            .map(|ip| SocketAddr::from((ip, 0)))
            .collect()
    }
}

fn client_builder() -> reqwest::ClientBuilder {
    reqwest::Client::builder()
        .connect_timeout(Duration::from_secs(5))
        .timeout(Duration::from_secs(30))
        .user_agent(crate::user_agent())
}

impl WalkthroughFinder {
    pub fn new(cache_path: PathBuf) -> reqwest::Result<Self> {
        Ok(Self {
            http: client_builder().build()?,
            cache_path,
            catalog: Mutex::new(None),
        })
    }

    pub async fn find(&self, titles: &[&str]) -> AppResult<Option<Walkthrough>> {
        let catalog = self.catalog().await?;
        Ok(best_match(&catalog, titles).cloned())
    }

    pub async fn page(&self, url: &str) -> AppResult<WalkthroughPage> {
        let mut page = Url::parse(url).ok().filter(is_seiya_page).ok_or_else(|| {
            AppError::invalid("url", "Only Seiya Saiga walkthrough pages open in VNexus")
        })?;
        let _ = page.set_scheme("https");
        let html = self.fetch_html(&page).await?;
        tokio::task::spawn_blocking(move || page::parse(&html, &page))
            .await
            .map_err(|_| AppError::new("io", "The walkthrough page could not be read"))
    }

    async fn catalog(&self) -> AppResult<Arc<Catalog>> {
        let mut slot = self.catalog.lock().await;
        if slot.is_none() {
            *slot = self.read_stored().await.map(Arc::new);
        }
        let now = OffsetDateTime::now_utc().unix_timestamp();
        if let Some(catalog) = slot.as_ref()
            && catalog.refresh_at > now
        {
            return Ok(catalog.clone());
        }
        match self.download().await {
            Ok(links) => {
                self.store(now, &links).await;
                let catalog = Arc::new(Catalog::new(links, now + REFRESH_AFTER_SECS));
                *slot = Some(catalog.clone());
                Ok(catalog)
            }
            Err(error) => {
                let Some(stale) = slot.take() else {
                    return Err(error);
                };
                let retry = Arc::new(Catalog::new(stale.links.clone(), now + RETRY_AFTER_SECS));
                *slot = Some(retry.clone());
                Ok(retry)
            }
        }
    }

    async fn read_stored(&self) -> Option<Catalog> {
        let bytes = tokio::fs::read(&self.cache_path).await.ok()?;
        let stored: StoredCatalog = serde_json::from_slice(&bytes).ok()?;
        Some(Catalog::new(
            stored.links,
            stored.fetched_at + REFRESH_AFTER_SECS,
        ))
    }

    async fn store(&self, fetched_at: i64, links: &[Walkthrough]) {
        let stored = StoredCatalog {
            fetched_at,
            links: links.to_vec(),
        };
        let Ok(json) = serde_json::to_vec(&stored) else {
            return;
        };
        let temporary = self.cache_path.with_extension("json.tmp");
        let written = async {
            tokio::fs::write(&temporary, json).await?;
            tokio::fs::rename(&temporary, &self.cache_path).await
        };
        if let Err(error) = written.await {
            log::warn!("failed to cache walkthrough catalog: {error}");
        }
    }

    async fn download(&self) -> AppResult<Vec<Walkthrough>> {
        let pages =
            futures_util::future::join_all(SOURCES.iter().map(|source| self.fetch_links(source)))
                .await;
        let mut seen = HashSet::new();
        let mut links = Vec::new();
        for (index, page) in pages.into_iter().enumerate() {
            match page {
                Ok(page_links) => links.extend(
                    page_links
                        .into_iter()
                        .filter(|link| seen.insert((link.url.clone(), link.title.clone()))),
                ),
                Err(error) if index == 0 => return Err(error),
                Err(error) => {
                    log::warn!("skipped walkthrough source {}: {error:?}", SOURCES[index])
                }
            }
        }
        Ok(links)
    }

    async fn fetch_links(&self, source: &str) -> AppResult<Vec<Walkthrough>> {
        let page = Url::parse(source)
            .map_err(|_| AppError::new("network", "Seiya Saiga could not be reached"))?;
        Ok(extract_links(&self.fetch_html(&page).await?, &page))
    }

    async fn fetch_html(&self, page: &Url) -> AppResult<String> {
        let unreachable = || AppError::new("network", "Seiya Saiga could not be reached");
        let mut response = self
            .request_page(page)
            .await
            .and_then(reqwest::Response::error_for_status)
            .map_err(|error| {
                log::warn!("walkthrough request failed for {page}: {error}");
                unreachable()
            })?;
        let content_type = response
            .headers()
            .get(reqwest::header::CONTENT_TYPE)
            .and_then(|value| value.to_str().ok())
            .map(str::to_owned);
        let mut bytes = Vec::new();
        while let Some(chunk) = response.chunk().await.map_err(|_| unreachable())? {
            if bytes.len() + chunk.len() > MAX_PAGE_BYTES {
                return Err(AppError::new(
                    "network",
                    "Seiya Saiga returned an oversized page",
                ));
            }
            bytes.extend_from_slice(&chunk);
        }
        Ok(page::decode(&bytes, content_type.as_deref()))
    }

    async fn request_page(&self, page: &Url) -> reqwest::Result<reqwest::Response> {
        let error = match self.http.get(page.clone()).send().await {
            Err(error) if error.is_connect() || error.is_timeout() => error,
            result => return result,
        };
        let Some(host @ ("seiya-saiga.com" | "galge.seiya-saiga.com")) = page.host_str() else {
            return Err(error);
        };

        let mut lookup = Url::parse(DNS_ENDPOINT).expect("static DNS endpoint");
        lookup
            .query_pairs_mut()
            .append_pair("name", host)
            .append_pair("type", "A");
        let addresses = self
            .http
            .get(lookup)
            .header(reqwest::header::ACCEPT, "application/dns-json")
            .timeout(Duration::from_secs(5))
            .send()
            .await?
            .error_for_status()?
            .json::<DnsLookup>()
            .await?
            .addresses();
        if addresses.is_empty() {
            return Err(error);
        }
        client_builder()
            .resolve_to_addrs(host, &addresses)
            .build()?
            .get(page.clone())
            .send()
            .await
    }
}

impl Catalog {
    fn new(links: Vec<Walkthrough>, refresh_at: i64) -> Self {
        let entries = links.iter().map(|link| Entry::new(&link.title)).collect();
        Self {
            refresh_at,
            links,
            entries,
        }
    }
}

impl Entry {
    fn new(title: &str) -> Self {
        let lower = title.to_lowercase();
        let console_only = CONSOLE_MARKERS.iter().any(|marker| lower.contains(marker))
            && !PC_MARKERS.iter().any(|marker| lower.contains(marker));
        Self {
            key: TitleKey::new(title),
            console_only,
        }
    }
}

fn best_match<'a>(catalog: &'a Catalog, titles: &[&str]) -> Option<&'a Walkthrough> {
    let queries: Vec<TitleKey> = titles
        .iter()
        .map(|title| TitleKey::new(title))
        .filter(|key| key.full.chars().count() >= 2)
        .collect();
    let mut best: Option<(f64, usize)> = None;
    for (index, entry) in catalog.entries.iter().enumerate() {
        let penalty = if entry.console_only {
            CONSOLE_ONLY_PENALTY
        } else {
            1.0
        };
        let score = queries
            .iter()
            .map(|query| query.similarity(&entry.key) * penalty)
            .fold(0.0, f64::max);
        if score >= MIN_SCORE && best.is_none_or(|(top, _)| score > top) {
            best = Some((score, index));
        }
    }
    best.map(|(_, index)| &catalog.links[index])
}

struct TitleKey {
    full: String,
    main: String,
    full_bigrams: Vec<(char, char)>,
    main_bigrams: Vec<(char, char)>,
    digits: Vec<String>,
}

impl TitleKey {
    fn new(title: &str) -> Self {
        let full = normalize(title);
        let main = SUBTITLE_DELIMITERS
            .iter()
            .filter_map(|delimiter| title.find(delimiter))
            .min()
            .map(|end| normalize(&title[..end]))
            .filter(|main| !main.is_empty())
            .unwrap_or_else(|| full.clone());
        Self {
            full_bigrams: bigrams(&full),
            main_bigrams: bigrams(&main),
            digits: digit_runs(&main),
            full,
            main,
        }
    }

    fn similarity(&self, other: &TitleKey) -> f64 {
        if self.full.is_empty() || other.full.is_empty() {
            return 0.0;
        }
        let score = if self.full == other.full {
            1.0
        } else if self.main == other.main && self.main.chars().count() >= 2 {
            0.9 + 0.1 * dice(&self.full_bigrams, &other.full_bigrams)
        } else {
            dice(&self.full_bigrams, &other.full_bigrams)
                .max(0.95 * dice(&self.main_bigrams, &other.main_bigrams))
        };
        if self.digits == other.digits {
            score
        } else {
            score * DIGIT_MISMATCH_PENALTY
        }
    }
}

fn normalize(title: &str) -> String {
    let mut folded = String::with_capacity(title.len());
    for character in title.chars() {
        let character = match u32::from(character) {
            code @ 0xFF01..=0xFF5E => char::from_u32(code - 0xFEE0).unwrap_or(character),
            _ => character,
        };
        if let Some(numeral) = roman_numeral(character) {
            folded.push_str(numeral);
        } else if character.is_alphanumeric() || character == '+' {
            folded.extend(character.to_lowercase());
        }
    }
    EDITION_MARKERS
        .iter()
        .fold(folded, |text, marker| text.replace(marker, ""))
}

fn roman_numeral(character: char) -> Option<&'static str> {
    const NUMERALS: [&str; 12] = [
        "1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12",
    ];
    match u32::from(character) {
        code @ 0x2160..=0x216B => Some(NUMERALS[(code - 0x2160) as usize]),
        code @ 0x2170..=0x217B => Some(NUMERALS[(code - 0x2170) as usize]),
        _ => None,
    }
}

fn bigrams(text: &str) -> Vec<(char, char)> {
    let characters: Vec<char> = text.chars().collect();
    let mut pairs: Vec<(char, char)> = characters
        .windows(2)
        .map(|pair| (pair[0], pair[1]))
        .collect();
    pairs.sort_unstable();
    pairs
}

fn dice(left: &[(char, char)], right: &[(char, char)]) -> f64 {
    if left.is_empty() || right.is_empty() {
        return 0.0;
    }
    let (mut i, mut j, mut shared) = (0, 0, 0);
    while i < left.len() && j < right.len() {
        match left[i].cmp(&right[j]) {
            std::cmp::Ordering::Less => i += 1,
            std::cmp::Ordering::Greater => j += 1,
            std::cmp::Ordering::Equal => {
                shared += 1;
                i += 1;
                j += 1;
            }
        }
    }
    2.0 * f64::from(shared) / (left.len() + right.len()) as f64
}

fn digit_runs(text: &str) -> Vec<String> {
    let mut runs: Vec<String> = text
        .split(|character: char| !character.is_ascii_digit())
        .filter(|run| !run.is_empty())
        .map(|run| run.trim_start_matches('0').to_owned())
        .collect();
    runs.sort_unstable();
    runs.dedup();
    runs
}

fn extract_links(html: &str, page: &Url) -> Vec<Walkthrough> {
    let lower = html.to_ascii_lowercase();
    let mut links = Vec::new();
    let mut cursor = 0;
    while let Some(offset) = lower[cursor..].find("<a") {
        let tag_start = cursor + offset;
        cursor = tag_start + 2;
        if !lower[cursor..].starts_with(|c: char| c.is_ascii_whitespace()) {
            continue;
        }
        let Some(tag_length) = lower[tag_start..].find('>') else {
            break;
        };
        let text_start = tag_start + tag_length + 1;
        let Some(text_length) = lower[text_start..].find("</a>") else {
            break;
        };
        cursor = text_start + text_length + 4;
        let text = &html[text_start..text_start + text_length];
        if text.contains('<') {
            continue;
        }
        let tag = &html[tag_start..text_start];
        let title = decode_entities(text.trim());
        if let Some(url) = href(tag).and_then(|href| walkthrough_url(page, href))
            && !title.is_empty()
        {
            links.push(Walkthrough { title, url });
        }
    }
    links
}

fn href(tag: &str) -> Option<&str> {
    let start = tag.to_ascii_lowercase().find("href=")? + 5;
    let quote = tag[start..].chars().next()?;
    if quote != '"' && quote != '\'' {
        return None;
    }
    let value = &tag[start + 1..];
    Some(&value[..value.find(quote)?])
}

fn walkthrough_url(page: &Url, href: &str) -> Option<String> {
    let mut url = page.join(href.trim()).ok()?;
    if !is_seiya_page(&url) {
        return None;
    }
    url.set_scheme("https").ok()?;
    url.set_fragment(None);
    Some(url.into())
}

fn is_seiya_page(url: &Url) -> bool {
    let on_site = url
        .host_str()
        .is_some_and(|host| host == "seiya-saiga.com" || host.ends_with(".seiya-saiga.com"));
    let segments = url.path_segments().map_or(0, |segments| {
        segments.filter(|segment| !segment.is_empty()).count()
    });
    matches!(url.scheme(), "http" | "https")
        && on_site
        && url.path().starts_with("/game/")
        && url.path().ends_with(".html")
        && segments >= 3
}

fn decode_entities(text: &str) -> String {
    text.replace("&nbsp;", " ")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&amp;", "&")
}

#[cfg(test)]
mod tests;
