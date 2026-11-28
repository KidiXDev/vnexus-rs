use super::*;

#[test]
fn google_response_accepts_detected_language_metadata() {
    let fixed_source = br#"[["Hello &amp; goodbye","Good morning"]]"#;
    let auto_source = br#"[["Hello &amp; goodbye","Good morning"],["ja","ja"]]"#;
    let translations = ["Hello & goodbye", "Good morning"];

    assert_eq!(
        parse_google_response(fixed_source, 2).unwrap(),
        translations
    );
    assert_eq!(parse_google_response(auto_source, 2).unwrap(), translations);
}

#[test]
fn google_response_rejects_missing_or_invalid_translations() {
    let incomplete = parse_google_response(br#"[["Hello"],["ja","ja"]]"#, 2).unwrap_err();
    assert_eq!(
        incomplete.message,
        "Google returned an incomplete translation"
    );

    for body in [r#"[]"#, r#"[[null],["ja"]]"#, "<html>"] {
        let invalid = parse_google_response(body.as_bytes(), 1).unwrap_err();
        assert_eq!(invalid.message, "Google returned an unreadable response");
    }
}

fn noun(source: &str, target: &str, note: &str) -> NounEntry {
    NounEntry {
        source: source.into(),
        target: target.into(),
        note: note.into(),
    }
}

fn input<'a>(text: &'a str, raw: &'a str, nouns: &'a [NounEntry]) -> LlmInput<'a> {
    LlmInput {
        text,
        raw,
        nouns,
        source: "ja",
        target: "en",
    }
}

fn turn(index: usize) -> ContextTurn {
    ContextTurn {
        query: format!("query {index}"),
        sentence: format!("sentence {index}"),
        reply: format!("reply {index}"),
    }
}

#[test]
fn chat_urls_are_finalized_like_luna() {
    assert_eq!(
        chat_url("https://api.openai.com/v1"),
        "https://api.openai.com/v1/chat/completions"
    );
    assert_eq!(
        chat_url("https://api.deepseek.com"),
        "https://api.deepseek.com/v1/chat/completions"
    );
    assert_eq!(
        chat_url("http://127.0.0.1:11434/"),
        "http://127.0.0.1:11434/v1/chat/completions"
    );
    assert_eq!(
        chat_url("https://x.dev/v3/"),
        "https://x.dev/v3/chat/completions"
    );
    assert_eq!(chat_url("https://x.dev/custom#"), "https://x.dev/custom");
    assert_eq!(
        chat_url("https://x.dev/v1/chat/completions"),
        "https://x.dev/v1/chat/completions"
    );
}

#[test]
fn default_prompts_name_languages_and_embed_matched_nouns() {
    let nouns = [noun("春日野", "Kasugano", "surname")];
    let request = build_request(
        &OpenAiConfig::default(),
        &input("ZXBZです", "春日野です", &nouns),
        &[],
    );
    assert_eq!(request.sentence, "春日野です");
    assert_eq!(
        request.query,
        "When translating, please ensure to translate the specified nouns into the translations I have designated: \n\t春日野->Kasugano #surname\n春日野です"
    );
    let system = request.messages[0]["content"].as_str().unwrap();
    assert!(system.contains("following Japanese text into English"));
    assert_eq!(request.messages.len(), 2);
}

#[test]
fn empty_dictionaries_drop_the_placeholder_line() {
    let request = build_request(
        &OpenAiConfig::default(),
        &input("こんにちは", "こんにちは", &[]),
        &[],
    );
    assert_eq!(request.query, "こんにちは");
}

#[test]
fn prompts_without_dictionary_placeholders_use_the_placeholder_text() {
    let config = OpenAiConfig {
        user_prompt: "Translate: ".into(),
        ..OpenAiConfig::default()
    };
    let nouns = [noun("春日野", "Kasugano", "")];
    let request = build_request(&config, &input("ZXBZです", "春日野です", &nouns), &[]);
    assert_eq!(request.query, "Translate: ZXBZです");
}

#[test]
fn context_turns_and_placeholders_use_recent_history() {
    let config = OpenAiConfig {
        context_turns: 1,
        user_prompt: "{contextOriginal[2]}|{contextBoth[N]}|{sentence}".into(),
        ..OpenAiConfig::default()
    };
    let history = [turn(1), turn(2)];
    let request = build_request(&config, &input("text", "text", &[]), &history);
    assert_eq!(request.messages.len(), 4);
    assert_eq!(request.messages[1]["content"], "query 2");
    assert_eq!(request.messages[2]["content"], "reply 2");
    assert_eq!(
        request.query,
        "sentence 1\nsentence 2|sentence 2\nreply 2|text"
    );
}

#[test]
fn sse_lines_are_parsed() {
    assert_eq!(
        sse_event(r#"data: {"choices":[{"delta":{"content":"Hi"}}]}"#),
        SseEvent::Delta("Hi".into())
    );
    assert_eq!(sse_event("data: [DONE]"), SseEvent::Done);
    assert_eq!(sse_event(": keep-alive"), SseEvent::Ignore);
    assert_eq!(
        sse_event(r#"data: {"error":{"message":"bad key"}}"#),
        SseEvent::Error("bad key".into())
    );
    assert_eq!(
        sse_event(r#"data: {"choices":[{"delta":{"reasoning_content":"hmm"}}]}"#),
        SseEvent::Ignore
    );
}

#[test]
fn reasoning_blocks_are_hidden() {
    assert_eq!(visible_text("<think>abc</think>\nHello"), "Hello");
    assert_eq!(visible_text("<think>partial"), "");
    assert_eq!(visible_text("Plain"), "Plain");
}

#[test]
fn html_entities_are_unescaped() {
    assert_eq!(
        unescape_html("Tom &amp; Jerry&#39;s &#x41; &lt;b&gt; & x &bogus;"),
        "Tom & Jerry's A <b> & x &bogus;"
    );
    assert_eq!(unescape_html("&あいうえお"), "&あいうえお");
}
