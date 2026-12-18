use super::{
    models::{DEFAULT_SYSTEM_PROMPT, DEFAULT_USER_PROMPT, NounEntry, OpenAiConfig, language_name},
    text_processing,
};
use crate::error::{AppError, AppResult};
use fancy_regex::Captures;
use futures_util::StreamExt;
use reqwest::header::{AUTHORIZATION, CONTENT_TYPE, USER_AGENT};
use serde_json::{Value, json};
use std::time::{Duration, Instant};

const GOOGLE_URL: &str = "https://translate-pa.googleapis.com/v1/translateHtml";
const GOOGLE_KEY: &str = "AIzaSyATBXajvzQLTDHEQbcpq0Ihe0vWDHmO520";
const BROWSER_AGENT: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/133.0.0.0 Safari/537.36";
const PARTIAL_INTERVAL: Duration = Duration::from_millis(50);
const MAX_ERROR_DETAIL: usize = 300;

pub fn client() -> AppResult<reqwest::Client> {
    reqwest::Client::builder()
        .connect_timeout(Duration::from_secs(10))
        .read_timeout(Duration::from_secs(60))
        .user_agent(crate::user_agent())
        .build()
        .map_err(|_| AppError::new("network", "The translation client could not start"))
}

// Google
pub async fn google(
    client: &reqwest::Client,
    text: &str,
    source: &str,
    target: &str,
) -> AppResult<String> {
    let mut lines = Vec::new();
    for line in text.lines() {
        if line.trim().is_empty() {
            lines.push(String::new());
            continue;
        }
        lines.extend(google_batch(client, &[line], source, target).await?);
    }
    Ok(lines.join("\n"))
}

pub async fn google_batch(
    client: &reqwest::Client,
    texts: &[impl AsRef<str> + serde::Serialize],
    source: &str,
    target: &str,
) -> AppResult<Vec<String>> {
    let body = json!([[texts, google_lang(source), google_lang(target)], "wt_lib"]);
    let response = client
        .post(GOOGLE_URL)
        .header(CONTENT_TYPE, "application/json+protobuf")
        .header("X-Goog-Api-Key", GOOGLE_KEY)
        .header(USER_AGENT, BROWSER_AGENT)
        .body(body.to_string())
        .send()
        .await
        .map_err(network_error)?;
    let body = checked(response)
        .await?
        .bytes()
        .await
        .map_err(network_error)?;
    parse_google_response(&body, texts.len())
}

fn parse_google_response(body: &[u8], expected_count: usize) -> AppResult<Vec<String>> {
    // Google can append detected-language metadata after the translations.
    let translations: Vec<String> = serde_json::from_slice::<Vec<Value>>(body)
        .ok()
        .and_then(|fields| fields.into_iter().next())
        .and_then(|translations| serde_json::from_value(translations).ok())
        .ok_or_else(|| AppError::new("translation", "Google returned an unreadable response"))?;
    if translations.len() != expected_count {
        return Err(AppError::new(
            "translation",
            "Google returned an incomplete translation",
        ));
    }
    Ok(translations
        .iter()
        .map(|text| unescape_html(text))
        .collect())
}

fn google_lang(code: &str) -> &str {
    match code {
        "zh" => "zh-CN",
        "cht" => "zh-TW",
        "pt-br" => "pt",
        "pt" => "pt-PT",
        other => other,
    }
}

pub fn unescape_html(text: &str) -> String {
    let mut output = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find('&') {
        output.push_str(&rest[..start]);
        rest = &rest[start..];
        let Some(end) = rest
            .as_bytes()
            .iter()
            .take(12)
            .position(|&byte| byte == b';')
        else {
            output.push('&');
            rest = &rest[1..];
            continue;
        };
        let entity = &rest[1..end];
        let decoded = match entity {
            "amp" => Some('&'),
            "lt" => Some('<'),
            "gt" => Some('>'),
            "quot" => Some('"'),
            "apos" => Some('\''),
            "nbsp" => Some('\u{a0}'),
            _ => entity
                .strip_prefix("#x")
                .or_else(|| entity.strip_prefix("#X"))
                .and_then(|hex| u32::from_str_radix(hex, 16).ok())
                .or_else(|| entity.strip_prefix('#').and_then(|dec| dec.parse().ok()))
                .and_then(char::from_u32),
        };
        match decoded {
            Some(character) => {
                output.push(character);
                rest = &rest[end + 1..];
            }
            None => {
                output.push('&');
                rest = &rest[1..];
            }
        }
    }
    output.push_str(rest);
    output
}

// OpenAI-compatible
#[derive(Debug, Clone)]
pub struct ContextTurn {
    pub query: String,
    pub sentence: String,
    pub reply: String,
}

pub struct LlmRequest {
    pub messages: Vec<Value>,
    pub query: String,
    pub sentence: String,
}

pub struct LlmInput<'a> {
    pub text: &'a str,
    pub raw: &'a str,
    pub nouns: &'a [NounEntry],
    pub source: &'a str,
    pub target: &'a str,
}

pub fn chat_url(base: &str) -> String {
    let url = base.trim();
    if url.ends_with("/chat/completions") {
        return url.to_string();
    }
    if let Some(verbatim) = url.strip_suffix('#') {
        return verbatim.to_string();
    }
    format!(
        "{}/chat/completions",
        with_version(url).trim_end_matches('/')
    )
}

fn with_version(url: &str) -> String {
    for version in 1..10 {
        if url.ends_with(&format!("/v{version}")) {
            return url.to_string();
        }
        if url.ends_with(&format!("/v{version}/")) {
            return url[..url.len() - 1].to_string();
        }
    }
    if url.ends_with('/') {
        format!("{url}v1")
    } else {
        format!("{url}/v1")
    }
}

pub fn build_request(
    config: &OpenAiConfig,
    input: &LlmInput,
    context: &[ContextTurn],
) -> LlmRequest {
    let system = non_empty(&config.system_prompt, DEFAULT_SYSTEM_PROMPT);
    let mut user = non_empty(&config.user_prompt, DEFAULT_USER_PROMPT).to_string();
    if !user.contains("{sentence}") {
        user.push_str("{sentence}");
    }
    let (system, system_dict) = dict_with_prompt(input.nouns, &language_prompt(system, input));
    let (user, user_dict) = dict_with_prompt(input.nouns, &language_prompt(&user, input));
    let sentence = if system_dict || user_dict {
        input.raw
    } else {
        input.text
    };
    let turns = config.context_turns as usize;
    let query = context_prompt(&user.replace("{sentence}", sentence), context, turns);
    let system = context_prompt(&system, context, turns);

    let mut messages = vec![json!({"role": "system", "content": system})];
    for turn in &context[context.len().saturating_sub(turns)..] {
        messages.push(json!({"role": "user", "content": turn.query}));
        messages.push(json!({"role": "assistant", "content": turn.reply}));
    }
    messages.push(json!({"role": "user", "content": query}));
    LlmRequest {
        messages,
        query,
        sentence: sentence.to_string(),
    }
}

fn non_empty<'a>(value: &'a str, fallback: &'a str) -> &'a str {
    if value.trim().is_empty() {
        fallback
    } else {
        value
    }
}

fn language_prompt(template: &str, input: &LlmInput) -> String {
    let name = |code: &str| language_name(code).unwrap_or_default();
    template
        .replace("{srclang}", name(input.source))
        .replace("{tgtlang}", name(input.target))
}

fn dict_with_prompt(nouns: &[NounEntry], prompt: &str) -> (String, bool) {
    let Some(regex) = text_processing::compiled(r"\{DictWithPrompt(.*?)\[(.*?)\]\}([\s\S]?)")
    else {
        return (prompt.to_string(), false);
    };
    if !regex.is_match(prompt).unwrap_or(false) {
        return (prompt.to_string(), false);
    }
    let replaced = regex.try_replacen(prompt, 0, |captures: &Captures<str>| {
        let tab_split = &captures[1] == "TabSplit";
        let next = captures.get(3).map_or("", |next| next.as_str());
        if nouns.is_empty() {
            return if next == "\n" {
                String::new()
            } else {
                next.to_string()
            };
        }
        let lines: Vec<String> = nouns
            .iter()
            .map(|noun| {
                let info = match (noun.note.is_empty(), tab_split) {
                    (true, _) => String::new(),
                    (false, true) => format!("\t{}", noun.note),
                    (false, false) => format!(" #{}", noun.note),
                };
                if tab_split {
                    format!("{}\t{}{info}", noun.source, noun.target)
                } else {
                    format!("\t{}->{}{info}", noun.source, noun.target)
                }
            })
            .collect();
        let mut preface = captures[2].to_string();
        if !preface.ends_with('\n') {
            preface.push('\n');
        }
        let next = if next == "\n" {
            next.to_string()
        } else {
            format!("\n{next}")
        };
        format!("{preface}{}{next}", lines.join("\n"))
    });
    (
        replaced.map_or_else(|_| prompt.to_string(), |text| text.into_owned()),
        true,
    )
}

fn context_prompt(prompt: &str, context: &[ContextTurn], configured: usize) -> String {
    let Some(regex) =
        text_processing::compiled(r"\{context(Original|Translation|Both)\[(N|\d+)\]\}")
    else {
        return prompt.to_string();
    };
    regex
        .try_replacen(prompt, 0, |captures: &Captures<str>| {
            let count = match &captures[2] {
                "N" => configured,
                digits => digits.parse().unwrap_or(0),
            };
            let turns = &context[context.len().saturating_sub(count)..];
            let parts: Vec<&str> = match &captures[1] {
                "Original" => turns.iter().map(|turn| turn.sentence.as_str()).collect(),
                "Translation" => turns.iter().map(|turn| turn.reply.as_str()).collect(),
                _ => turns
                    .iter()
                    .flat_map(|turn| [turn.sentence.as_str(), turn.reply.as_str()])
                    .collect(),
            };
            parts.join("\n")
        })
        .map_or_else(|_| prompt.to_string(), |text| text.into_owned())
}

pub async fn openai(
    client: &reqwest::Client,
    config: &OpenAiConfig,
    key: Option<&str>,
    messages: Vec<Value>,
    mut on_partial: impl FnMut(&str),
) -> AppResult<String> {
    if config.model.trim().is_empty() {
        return Err(AppError::new(
            "translation",
            "Set a model name for this LLM provider",
        ));
    }
    let body = json!({
        "model": config.model.trim(),
        "messages": messages,
        "temperature": config.temperature,
        "top_p": config.top_p,
        "max_tokens": config.max_tokens,
        "stream": config.stream,
    });
    let mut request = client.post(chat_url(&config.base_url)).json(&body);
    if let Some(key) = key.filter(|key| !key.trim().is_empty()) {
        request = request.header(AUTHORIZATION, format!("Bearer {}", key.trim()));
    }
    let response = checked(request.send().await.map_err(network_error)?).await?;
    if !config.stream {
        let value: Value = response
            .json()
            .await
            .map_err(|_| AppError::new("translation", "The LLM returned an unreadable response"))?;
        let content = value
            .pointer("/choices/0/message/content")
            .and_then(Value::as_str)
            .ok_or_else(|| AppError::new("translation", "The LLM returned no message"))?;
        return Ok(visible_text(content));
    }

    let mut stream = response.bytes_stream();
    let mut pending = Vec::new();
    let mut content = String::new();
    let mut emitted = Instant::now();
    'read: while let Some(chunk) = stream.next().await {
        pending.extend_from_slice(&chunk.map_err(network_error)?);
        while let Some(end) = pending.iter().position(|&byte| byte == b'\n') {
            let line: Vec<u8> = pending.drain(..=end).collect();
            match sse_event(&String::from_utf8_lossy(&line)) {
                SseEvent::Delta(delta) => content.push_str(&delta),
                SseEvent::Done => break 'read,
                SseEvent::Error(message) => return Err(AppError::new("translation", message)),
                SseEvent::Ignore => continue,
            }
            if emitted.elapsed() >= PARTIAL_INTERVAL {
                emitted = Instant::now();
                on_partial(&visible_text(&content));
            }
        }
    }
    Ok(visible_text(&content))
}

#[derive(Debug, PartialEq)]
pub enum SseEvent {
    Delta(String),
    Done,
    Error(String),
    Ignore,
}

pub fn sse_event(line: &str) -> SseEvent {
    let Some(payload) = line.trim().strip_prefix("data:") else {
        return SseEvent::Ignore;
    };
    let payload = payload.trim();
    if payload == "[DONE]" {
        return SseEvent::Done;
    }
    let Ok(value) = serde_json::from_str::<Value>(payload) else {
        return SseEvent::Ignore;
    };
    if let Some(message) = value.pointer("/error/message").and_then(Value::as_str) {
        return SseEvent::Error(message.to_string());
    }
    value
        .pointer("/choices/0/delta/content")
        .and_then(Value::as_str)
        .map_or(SseEvent::Ignore, |delta| SseEvent::Delta(delta.to_string()))
}

pub fn visible_text(content: &str) -> String {
    let mut output = content.to_string();
    while let Some(start) = output.find("<think>") {
        match output[start..].find("</think>") {
            Some(end) => output.replace_range(start..start + end + "</think>".len(), ""),
            None => output.truncate(start),
        }
    }
    output.trim().to_string()
}

// Errors
async fn checked(response: reqwest::Response) -> AppResult<reqwest::Response> {
    let status = response.status();
    if status.is_success() {
        return Ok(response);
    }
    let body = response.text().await.unwrap_or_default();
    let detail = serde_json::from_str::<Value>(&body)
        .ok()
        .and_then(|value| {
            value
                .pointer("/error/message")
                .or_else(|| value.pointer("/0/error/message"))
                .and_then(Value::as_str)
                .map(str::to_string)
        })
        .unwrap_or(body);
    let detail: String = detail.chars().take(MAX_ERROR_DETAIL).collect();
    let code = if status.as_u16() == 429 {
        "rate_limited"
    } else {
        "translation"
    };
    Err(AppError::new(
        code,
        format!("Translation failed ({status}): {}", detail.trim()),
    ))
}

fn network_error(error: reqwest::Error) -> AppError {
    log::warn!("translation request failed: {error}");
    if error.is_timeout() {
        AppError::new("offline", "The translation service timed out")
    } else {
        AppError::new("offline", "The translation service could not be reached")
    }
}

#[cfg(test)]
mod tests;
