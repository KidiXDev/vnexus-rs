use super::*;
use crate::translator_models::default_processors;

fn only(kind: ProcessorKind) -> ProcessorConfig {
    let mut processor = default_processors()
        .into_iter()
        .find(|processor| processor.kind == kind)
        .unwrap();
    processor.enabled = true;
    processor
}

fn process(kind: ProcessorKind, text: &str) -> String {
    run(
        &[only(kind)],
        text,
        &Context {
            source_lang: "ja",
            string_rules: &[],
        },
    )
}

fn rule(pattern: &str, replacement: &str) -> ReplaceRule {
    ReplaceRule {
        pattern: pattern.into(),
        replacement: replacement.into(),
        ..ReplaceRule::default()
    }
}

#[test]
fn default_pipeline_normalizes_and_removes_hook_repetition() {
    let text = run(
        &default_processors(),
        "ＡＡＡＡＢＢＢＢ",
        &Context {
            source_lang: "ja",
            string_rules: &[],
        },
    );
    assert_eq!(text, "AB");
}

#[test]
fn repeated_characters_are_detected_automatically() {
    assert_eq!(process(ProcessorKind::DedupChars, "AAAABBBBCCCC"), "ABC");
    assert_eq!(process(ProcessorKind::DedupChars, "AAAABBBBxCCCC"), "ABxC");
    assert_eq!(process(ProcessorKind::DedupChars, "ABC"), "ABC");
    let mut fixed = only(ProcessorKind::DedupChars);
    fixed.repeat = 2;
    fixed.keep_unique = false;
    let context = Context {
        source_lang: "ja",
        string_rules: &[],
    };
    assert_eq!(run(&[fixed], "AABBCC", &context), "ABC");
}

#[test]
fn repeated_lines_collapse() {
    assert_eq!(process(ProcessorKind::DedupLines, "ABCDABCDABCD"), "ABCD");
    assert_eq!(process(ProcessorKind::DedupLines, "ABCDE"), "ABCDE");
    assert_eq!(
        process(ProcessorKind::DedupLineRuns, "あいあいあいうえうえうえ"),
        "あいうえ"
    );
    assert_eq!(
        process(ProcessorKind::DedupShrinkingSuffix, "ABCDBCDCDD"),
        "ABCD"
    );
    assert_eq!(
        process(ProcessorKind::DedupGrowingPrefix, "AABABCABCD"),
        "ABCD"
    );
}

#[test]
fn markup_filters_match_luna() {
    assert_eq!(
        process(ProcessorKind::RemoveBraces, "{ruby}漢字{/ruby}"),
        "漢字"
    );
    assert_eq!(
        process(ProcessorKind::RemoveBraces, "{漢字/かんじ}です"),
        "漢字です"
    );
    assert_eq!(process(ProcessorKind::RemoveBraces, "{wait}text"), "text");
    assert_eq!(
        process(ProcessorKind::RemoveAngleBrackets, "<b>text</b>"),
        "text"
    );
    assert_eq!(
        process(ProcessorKind::KeepJaBrackets, "名前「こんにちは」"),
        "「こんにちは」"
    );
    assert_eq!(process(ProcessorKind::KeepJaBrackets, "名前"), "名前");
}

#[test]
fn character_filters_match_luna() {
    assert_eq!(process(ProcessorKind::RemoveNonShiftJis, "あ😀a"), "あa");
    assert_eq!(process(ProcessorKind::RemoveControl, "a\u{1}b\nc"), "ab\nc");
    assert_eq!(process(ProcessorKind::RemoveAsciiPunct, "a,b!c"), "abc");
    assert_eq!(process(ProcessorKind::RemoveDigits, "a1b22"), "ab");
    assert_eq!(process(ProcessorKind::RemoveLatin, "aあbい"), "あい");
    assert_eq!(process(ProcessorKind::Normalize, "ＡＢＣ１２３"), "ABC123");
}

#[test]
fn line_breaks_use_the_source_language_separator() {
    assert_eq!(
        process(ProcessorKind::RemoveLineBreaks, "あ\nい\n\nう"),
        "あいう"
    );
    let context = Context {
        source_lang: "en",
        string_rules: &[],
    };
    assert_eq!(
        run(&[only(ProcessorKind::RemoveLineBreaks)], "a\nb", &context),
        "a b"
    );
}

#[test]
fn line_count_keeps_the_start_or_end() {
    assert_eq!(process(ProcessorKind::LineCount, "1\n2\n3"), "3");
    let mut first = only(ProcessorKind::LineCount);
    first.from_end = false;
    first.line_count = 2;
    let context = Context {
        source_lang: "ja",
        string_rules: &[],
    };
    assert_eq!(run(&[first], "1\n2\n3", &context), "1\n2");
}

#[test]
fn replacement_rules_follow_python_semantics() {
    assert_eq!(apply_rules(&[rule("Hello", "hi")], "hello HELLO"), "hi hi");
    let sensitive = ReplaceRule {
        case_sensitive: true,
        ..rule("Hello", "hi")
    };
    assert_eq!(apply_rules(&[sensitive], "hello Hello"), "hello hi");
    let whole = ReplaceRule {
        whole_word: true,
        ..rule("cat", "dog")
    };
    assert_eq!(apply_rules(&[whole], "cat catalog"), "dog catalog");
    let grouped = ReplaceRule {
        regex: true,
        ..rule(r"(\w+)@(\w+)", r"\2 at \1")
    };
    assert_eq!(apply_rules(&[grouped], "a@b"), "b at a");
    let dollar = ReplaceRule {
        regex: true,
        ..rule("x", "$5")
    };
    assert_eq!(apply_rules(&[dollar], "x"), "$5");
    let literal = rule("a.c", "$1");
    assert_eq!(apply_rules(&[literal], "abc a.c"), "abc $1");
    let invalid = ReplaceRule {
        regex: true,
        ..rule("(", "")
    };
    assert_eq!(apply_rules(&[invalid], "(x"), "(x");
}

#[test]
fn string_replace_uses_the_context_rules() {
    let rules = [rule("ruby", "")];
    let context = Context {
        source_lang: "ja",
        string_rules: &rules,
    };
    assert_eq!(
        run(&[only(ProcessorKind::StringReplace)], "aruby", &context),
        "a"
    );
}

#[test]
fn nouns_use_placeholders_longest_first() {
    let nouns = [
        NounEntry {
            source: "春日野".into(),
            target: "Kasugano".into(),
            note: String::new(),
        },
        NounEntry {
            source: "春日野穹".into(),
            target: "Kasugano Sora".into(),
            note: String::new(),
        },
        NounEntry {
            source: "悠".into(),
            target: String::new(),
            note: String::new(),
        },
    ];
    let prepared = noun_prepare(&nouns, "春日野穹は春日野と悠");
    assert_eq!(prepared.text, "ZXBZはZXCZと悠");
    assert_eq!(prepared.matched.len(), 3);
    assert_eq!(
        noun_restore("zxbz and ZXCZ", &prepared.placeholders),
        "Kasugano Sora and Kasugano"
    );
}

#[test]
fn punctuation_only_lines_are_detected() {
    assert!(only_punctuation("「……」"));
    assert!(only_punctuation(""));
    assert!(!only_punctuation("「あ」"));
}

#[test]
fn compiled_patterns_are_reused_and_invalid_ones_skipped() {
    let first = super::compiled("a+b").expect("valid pattern");
    let second = super::compiled("a+b").expect("valid pattern");
    assert!(std::sync::Arc::ptr_eq(&first, &second));
    assert!(super::compiled("(unclosed").is_none());
}
