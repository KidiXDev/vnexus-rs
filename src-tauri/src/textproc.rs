use crate::translator_models::{
    NormalizeForm, NounEntry, ProcessorConfig, ProcessorKind, ReplaceRule,
};
use fancy_regex::{NoExpand, Regex};
use std::{
    collections::{BTreeMap, HashMap},
    sync::{Arc, LazyLock, Mutex, PoisonError},
};
use unicode_normalization::UnicodeNormalization;

const PUNCTUATION: &str = "【】。，！？　‘’“”、《》；：…（）」「 ,·.'\"?/;:|[]{}-_=+`~!#$%^&*()\\";

const REGEX_CACHE_LIMIT: usize = 512;

static REGEX_CACHE: LazyLock<Mutex<HashMap<String, Option<Arc<Regex>>>>> =
    LazyLock::new(Mutex::default);

pub fn compiled(pattern: &str) -> Option<Arc<Regex>> {
    let mut cache = REGEX_CACHE.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(entry) = cache.get(pattern) {
        return entry.clone();
    }
    if cache.len() >= REGEX_CACHE_LIMIT {
        cache.clear();
    }
    let regex = Regex::new(pattern)
        .inspect_err(|error| log::warn!("skipping invalid pattern {pattern:?}: {error}"))
        .ok()
        .map(Arc::new);
    cache.insert(pattern.to_string(), regex.clone());
    regex
}

pub struct Context<'a> {
    pub source_lang: &'a str,
    pub string_rules: &'a [ReplaceRule],
}

pub fn run(processors: &[ProcessorConfig], text: &str, context: &Context) -> String {
    processors
        .iter()
        .filter(|processor| processor.enabled)
        .fold(text.to_string(), |line, processor| {
            if line.is_empty() {
                line
            } else {
                apply(processor, &line, context)
            }
        })
}

fn apply(processor: &ProcessorConfig, line: &str, context: &Context) -> String {
    use ProcessorKind::*;
    match processor.kind {
        Normalize => match processor.form {
            NormalizeForm::Nfc => line.nfc().collect(),
            NormalizeForm::Nfd => line.nfd().collect(),
            NormalizeForm::Nfkc => line.nfkc().collect(),
            NormalizeForm::Nfkd => line.nfkd().collect(),
        },
        StringReplace => apply_rules(context.string_rules, line),
        RemoveNonShiftJis => line.chars().filter(|&c| encodes_as_shift_jis(c)).collect(),
        RemoveControl => line.chars().filter(|&c| !is_ascii_control(c)).collect(),
        RemoveAsciiPunct => line.chars().filter(|&c| !is_ascii_symbol(c)).collect(),
        KeepJaBrackets => keep_ja_brackets(line),
        RemoveBraces => remove_braces(line),
        RemoveAngleBrackets => replace_pattern(line, r"<.*?>", ""),
        RemoveLineBreaks => {
            let separator = if matches!(context.source_lang, "ja" | "zh" | "cht") {
                ""
            } else {
                " "
            };
            line.lines()
                .filter(|part| !part.is_empty())
                .collect::<Vec<_>>()
                .join(separator)
        }
        RemoveDigits => line.chars().filter(|c| !c.is_ascii_digit()).collect(),
        RemoveLatin => line.chars().filter(|c| !c.is_ascii_alphabetic()).collect(),
        LineCount => keep_lines(line, processor.line_count, processor.from_end),
        DedupChars => dedup_chars(line, processor.repeat, processor.keep_unique),
        DedupLines => dedup_lines(line, processor.repeat),
        DedupLineRuns => dedup_line_runs(line),
        DedupShrinkingSuffix => dedup_shrinking_suffix(line),
        DedupGrowingPrefix => dedup_growing_prefix(line),
    }
}

// Replacement rules
pub fn apply_rules(rules: &[ReplaceRule], line: &str) -> String {
    rules.iter().fold(line.to_string(), |line, rule| {
        apply_rule(rule, &line).unwrap_or(line)
    })
}

fn apply_rule(rule: &ReplaceRule, line: &str) -> Option<String> {
    if rule.pattern.is_empty() {
        return None;
    }
    let mut pattern = if rule.regex {
        rule.pattern.clone()
    } else {
        fancy_regex::escape(&rule.pattern).into_owned()
    };
    if rule.whole_word {
        pattern = format!(r"\b(?:{pattern})\b");
    }
    if !rule.case_sensitive {
        pattern = format!("(?i){pattern}");
    }
    let regex = compiled(&pattern)?;
    let replaced = if rule.regex {
        regex.try_replacen(line, 0, python_replacement(&rule.replacement).as_str())
    } else {
        regex.try_replacen(line, 0, NoExpand(&rule.replacement))
    };
    replaced.ok().map(|text| text.into_owned())
}

pub fn python_replacement(replacement: &str) -> String {
    let mut output = String::new();
    let mut chars = replacement.chars().peekable();
    while let Some(character) = chars.next() {
        match character {
            '$' => output.push_str("$$"),
            '\\' => match chars.peek().copied() {
                Some(digit) if digit.is_ascii_digit() => {
                    let mut group = String::new();
                    while let Some(digit) = chars.peek().copied().filter(char::is_ascii_digit) {
                        group.push(digit);
                        chars.next();
                    }
                    output.push_str(&format!("${{{group}}}"));
                }
                Some('g') => {
                    chars.next();
                    if chars.peek() == Some(&'<') {
                        chars.next();
                        let name: String = chars.by_ref().take_while(|&c| c != '>').collect();
                        output.push_str(&format!("${{{name}}}"));
                    } else {
                        output.push_str("\\g");
                    }
                }
                Some('n') => {
                    chars.next();
                    output.push('\n');
                }
                Some('t') => {
                    chars.next();
                    output.push('\t');
                }
                Some('\\') => {
                    chars.next();
                    output.push('\\');
                }
                _ => output.push('\\'),
            },
            other => output.push(other),
        }
    }
    output
}

fn replace_pattern(line: &str, pattern: &str, replacement: &str) -> String {
    compiled(pattern)
        .and_then(|regex| regex.try_replacen(line, 0, replacement).ok())
        .map_or_else(|| line.to_string(), |text| text.into_owned())
}

// Translation optimizations
pub struct NounPrepared {
    pub text: String,
    pub matched: Vec<NounEntry>,
    pub placeholders: Vec<(String, String)>,
}

pub fn noun_prepare(nouns: &[NounEntry], text: &str) -> NounPrepared {
    let matched: Vec<NounEntry> = nouns
        .iter()
        .filter(|noun| !noun.source.is_empty() && text.contains(&noun.source))
        .cloned()
        .collect();
    let mut ordered: Vec<&NounEntry> = matched
        .iter()
        .filter(|noun| !noun.target.is_empty())
        .collect();
    ordered.sort_by_key(|noun| std::cmp::Reverse(noun.source.chars().count()));
    let mut prepared = text.to_string();
    let mut placeholders: Vec<(String, String)> = Vec::new();
    for noun in ordered {
        if !prepared.contains(&noun.source) {
            continue;
        }
        let placeholder = format!(
            "ZX{}Z",
            char::from_u32('B' as u32 + placeholders.len() as u32).unwrap_or('B')
        );
        prepared = prepared.replace(&noun.source, &placeholder);
        placeholders.push((placeholder, noun.target.clone()));
    }
    NounPrepared {
        text: prepared,
        matched,
        placeholders,
    }
}

pub fn noun_restore(text: &str, placeholders: &[(String, String)]) -> String {
    placeholders
        .iter()
        .fold(text.to_string(), |text, (placeholder, target)| {
            compiled(&format!("(?i){}", fancy_regex::escape(placeholder)))
                .and_then(|regex| regex.try_replacen(&text, 0, NoExpand(target)).ok())
                .map_or(text.clone(), |replaced| replaced.into_owned())
        })
}

pub fn only_punctuation(text: &str) -> bool {
    text.chars()
        .all(|c| c.is_whitespace() || PUNCTUATION.contains(c))
}

// Character filters
fn encodes_as_shift_jis(character: char) -> bool {
    let mut buffer = [0_u8; 4];
    let (_, _, unmappable) = encoding_rs::SHIFT_JIS.encode(character.encode_utf8(&mut buffer));
    !unmappable
}

fn in_ranges(character: char, ranges: &[(u32, u32)]) -> bool {
    let code = character as u32;
    ranges
        .iter()
        .any(|&(start, end)| (start..=end).contains(&code))
}

fn is_ascii_symbol(character: char) -> bool {
    in_ranges(
        character,
        &[(0x21, 0x2F), (0x3A, 0x40), (0x5B, 0x60), (0x7B, 0x7E)],
    )
}

fn is_ascii_control(character: char) -> bool {
    in_ranges(
        character,
        &[(0x0, 0x9), (0xB, 0xC), (0xE, 0x1F), (0x7F, 0xA0)],
    )
}

fn keep_ja_brackets(line: &str) -> String {
    let sections: Vec<&str> = compiled("「[^」]*」")
        .map(|regex| {
            regex
                .find_iter(line)
                .filter_map(Result::ok)
                .map(|found| found.as_str())
                .collect()
        })
        .unwrap_or_default();
    if sections.is_empty() {
        line.to_string()
    } else {
        sections.concat()
    }
}

fn remove_braces(line: &str) -> String {
    let line = replace_pattern(line, r"\{(\w+)(.*?)\}(.*?)\{\/\1\}", "$3");
    let line = replace_pattern(&line, r"\{([^}]*?)[:/](.*?)\}", "$1");
    replace_pattern(&line, r"\{.*?\}", "")
}

fn keep_lines(line: &str, count: u32, from_end: bool) -> String {
    let lines: Vec<&str> = line.lines().collect();
    let count = count.max(1) as usize;
    if lines.len() <= count {
        return line.to_string();
    }
    let kept = if from_end {
        &lines[lines.len() - count..]
    } else {
        &lines[..count]
    };
    kept.join("\n")
}

// Repetition filters
fn dedup_chars(line: &str, repeat: u32, keep_unique: bool) -> String {
    let chars: Vec<char> = line.chars().collect();
    let times = if repeat >= 2 {
        repeat as usize
    } else {
        guess_char_repeat(&chars)
    };
    if keep_unique {
        let mut output = String::new();
        let mut index = 0;
        while index < chars.len() {
            output.push(chars[index]);
            let next = &chars[index..(index + times).min(chars.len())];
            if next.len() == times && next.iter().all(|&c| c == next[0]) {
                index += times;
            } else {
                index += 1;
            }
        }
        output
    } else {
        (0..chars.len() / times)
            .map(|index| chars[index * times])
            .collect()
    }
}

fn guess_char_repeat(chars: &[char]) -> usize {
    let mut runs: BTreeMap<usize, usize> = BTreeMap::new();
    let mut last: Option<Option<char>> = None;
    let mut length = 1;
    for item in chars.iter().copied().map(Some).chain([None]) {
        if last != Some(item) {
            *runs.entry(length).or_default() += 1;
            last = Some(item);
            length = 1;
        } else {
            length += 1;
        }
    }
    let most = runs.values().copied().max().unwrap_or(0);
    let candidates: Vec<usize> = runs
        .into_iter()
        .filter(|&(_, count)| count == most)
        .map(|(length, _)| length)
        .collect();
    match candidates.as_slice() {
        [1, second, ..] => *second,
        [first, ..] => *first,
        [] => 1,
    }
}

fn dedup_lines(line: &str, repeat: u32) -> String {
    let chars: Vec<char> = line.chars().collect();
    let length = chars.len();
    let times = if repeat >= 2 {
        repeat as usize
    } else {
        (1..=length)
            .rev()
            .find(|&times| chars[..length / times].repeat(times) == chars)
            .unwrap_or(1)
    };
    chars[..length / times].iter().collect()
}

fn dedup_line_runs(line: &str) -> String {
    let owned: Vec<char> = line.chars().collect();
    let mut chars = owned.as_slice();
    let mut output = String::new();
    while !chars.is_empty() {
        let doubled = (2..=chars.len() / 2)
            .rev()
            .find(|&length| chars[..length] == chars[length..2 * length]);
        match doubled {
            Some(length) => chars = &chars[length..],
            None => {
                output.push(chars[0]);
                chars = &chars[1..];
            }
        }
    }
    output
}

fn dedup_shrinking_suffix(line: &str) -> String {
    let chars: Vec<char> = line.chars().collect();
    let length = chars.len() as isize;
    let mut order: Vec<(char, usize)> = Vec::new();
    for &character in &chars {
        match order.iter_mut().find(|(known, _)| *known == character) {
            Some((_, count)) => *count += 1,
            None => order.push((character, 1)),
        }
    }
    order.sort_by_key(|&(_, count)| std::cmp::Reverse(count));
    let mut best = String::new();
    for (character, _) in order {
        let mut last = chars.iter().rposition(|&c| c == character).unwrap_or(0) as isize;
        let mut step = 1_isize;
        loop {
            if last - step < 0 {
                break;
            }
            if chars[last as usize] == chars[(last - step) as usize] {
                last -= step;
            }
            if last - step > 0 {
                step += 1;
            } else {
                break;
            }
        }
        let mut start = last - step;
        if start < 0 {
            start = (start + length).max(0);
        }
        let end = last + 1;
        let candidate: String = if start < end {
            chars[start as usize..end as usize].iter().collect()
        } else {
            String::new()
        };
        if candidate.chars().count() > best.chars().count() {
            best = candidate;
        }
    }
    best
}

fn dedup_growing_prefix(line: &str) -> String {
    let mut chars: Vec<char> = line.chars().collect();
    let mut parts: Vec<Vec<char>> = Vec::new();
    while !chars.is_empty() {
        let longest = (0..chars.len())
            .map(|start| chars[start..].to_vec())
            .find(|candidate| {
                let mut remaining: &[char] = &chars;
                let mut piece: &[char] = candidate;
                while !piece.is_empty() {
                    if !remaining.ends_with(piece) {
                        return false;
                    }
                    remaining = &remaining[..remaining.len() - piece.len()];
                    piece = &piece[..piece.len() - 1];
                }
                true
            })
            .unwrap_or_else(|| chars[chars.len() - 1..].to_vec());
        let consumed = longest.len() * (longest.len() + 1) / 2;
        chars.truncate(chars.len().saturating_sub(consumed));
        parts.push(longest);
    }
    parts.into_iter().rev().flatten().collect()
}

#[cfg(test)]
#[path = "textproc_tests.rs"]
mod tests;
