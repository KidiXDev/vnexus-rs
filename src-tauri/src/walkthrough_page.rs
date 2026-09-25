use crate::models::{
    WalkthroughCell, WalkthroughLine, WalkthroughPage, WalkthroughSpan, WalkthroughTable,
    WalkthroughTone,
};
use encoding_rs::{Encoding, SHIFT_JIS};
use reqwest::Url;
use scraper::{ElementRef, Html, Node, Selector, node::Element};

const CHARSET_SNIFF_BYTES: usize = 4096;
const MAX_SPAN: u16 = 50;
const TITLE_DECORATIONS: [char; 4] = ['★', '☆', '【', '】'];

pub fn decode(bytes: &[u8], content_type: Option<&str>) -> String {
    let sniffed = String::from_utf8_lossy(&bytes[..bytes.len().min(CHARSET_SNIFF_BYTES)]);
    let encoding = content_type
        .and_then(charset_label)
        .or_else(|| charset_label(&sniffed))
        .and_then(|label| Encoding::for_label(label.as_bytes()))
        .unwrap_or(SHIFT_JIS);
    encoding.decode(bytes).0.into_owned()
}

fn charset_label(text: &str) -> Option<String> {
    let start = text.to_ascii_lowercase().find("charset=")? + "charset=".len();
    let label: String = text[start..]
        .trim_start_matches(['"', '\''])
        .chars()
        .take_while(|character| character.is_ascii_alphanumeric() || matches!(character, '-' | '_'))
        .collect();
    (!label.is_empty()).then_some(label)
}

pub fn parse(html: &str, page: &Url) -> WalkthroughPage {
    let document = Html::parse_document(html);
    let table_selector = Selector::parse("table").expect("static selector");
    let mut title = None;
    let mut tables = Vec::new();
    for table in document.select(&table_selector) {
        if contains_table(table) {
            continue;
        }
        let rows = parse_rows(table, page);
        if title.is_none()
            && let [row] = rows.as_slice()
            && let [cell] = row.as_slice()
        {
            title = Some(plain_text(&cell.cell.lines));
            continue;
        }
        let rows: Vec<Vec<WalkthroughCell>> = rows
            .into_iter()
            .filter(|row| !is_media_row(row) && row.iter().any(|cell| !cell.cell.lines.is_empty()))
            .map(|row| row.into_iter().map(|cell| cell.cell).collect())
            .collect();
        if rows.iter().flatten().any(has_content) {
            tables.push(WalkthroughTable { rows });
        }
    }
    WalkthroughPage {
        url: page.to_string(),
        title: title
            .filter(|title| !title.is_empty())
            .unwrap_or_else(|| document_title(&document)),
        tables,
    }
}

struct ParsedCell {
    cell: WalkthroughCell,
    has_image: bool,
}

fn contains_table(table: ElementRef) -> bool {
    table.descendants().skip(1).any(|node| {
        node.value()
            .as_element()
            .is_some_and(|element| element.name() == "table")
    })
}

fn parse_rows(table: ElementRef, page: &Url) -> Vec<Vec<ParsedCell>> {
    table
        .descendants()
        .filter_map(ElementRef::wrap)
        .filter(|element| element.value().name() == "tr")
        .map(|row| {
            row.children()
                .filter_map(ElementRef::wrap)
                .filter(|cell| matches!(cell.value().name(), "td" | "th"))
                .map(|cell| parse_cell(cell, page))
                .collect::<Vec<_>>()
        })
        .filter(|row| !row.is_empty())
        .collect()
}

fn parse_cell(cell: ElementRef, page: &Url) -> ParsedCell {
    let element = cell.value();
    let mut builder = CellBuilder::default();
    let style = Style {
        bold: element.name() == "th",
        ..Style::default()
    };
    for child in cell.children() {
        walk(child, &style, &mut builder, page);
    }
    ParsedCell {
        has_image: builder.has_image,
        cell: WalkthroughCell {
            header: element.name() == "th" || highlighted(element),
            centered: element
                .attr("align")
                .is_some_and(|align| align.eq_ignore_ascii_case("center")),
            col_span: span(element.attr("colspan")),
            row_span: span(element.attr("rowspan")),
            lines: builder.finish(),
        },
    }
}

fn highlighted(element: &Element) -> bool {
    element.attr("bgcolor").is_some_and(|color| {
        let color = color.trim().to_ascii_lowercase();
        !color.is_empty() && !matches!(color.as_str(), "#ffffff" | "#fff" | "white")
    })
}

fn span(value: Option<&str>) -> u16 {
    value
        .and_then(|value| value.trim().parse::<u16>().ok())
        .unwrap_or(1)
        .clamp(1, MAX_SPAN)
}

#[derive(Clone, Default)]
struct Style {
    bold: bool,
    tone: Option<WalkthroughTone>,
    href: Option<String>,
}

#[derive(Default)]
struct CellBuilder {
    lines: Vec<WalkthroughLine>,
    spans: Vec<WalkthroughSpan>,
    choice: bool,
    has_image: bool,
}

impl CellBuilder {
    fn text(&mut self, text: &str, style: &Style) {
        let collapsed = collapse_whitespace(text);
        if collapsed.is_empty() {
            return;
        }
        if let Some(last) = self.spans.last_mut()
            && last.bold == style.bold
            && last.tone == style.tone
            && last.href == style.href
        {
            let joined = if last.text.ends_with(' ') {
                collapsed.trim_start()
            } else {
                &collapsed
            };
            last.text.push_str(joined);
            return;
        }
        self.spans.push(WalkthroughSpan {
            text: collapsed,
            bold: style.bold,
            tone: style.tone,
            href: style.href.clone(),
        });
    }

    fn break_line(&mut self) {
        let spans = trim_spans(std::mem::take(&mut self.spans));
        let choice = std::mem::take(&mut self.choice);
        if spans.is_empty() {
            if matches!(self.lines.last(), Some(WalkthroughLine::Text { .. })) {
                self.lines.push(WalkthroughLine::Gap);
            }
            return;
        }
        self.lines.push(WalkthroughLine::Text { spans, choice });
    }

    fn rule(&mut self) {
        self.break_line();
        if matches!(self.lines.last(), Some(WalkthroughLine::Gap)) {
            self.lines.pop();
        }
        if !self.lines.is_empty() && !matches!(self.lines.last(), Some(WalkthroughLine::Rule)) {
            self.lines.push(WalkthroughLine::Rule);
        }
    }

    fn finish(mut self) -> Vec<WalkthroughLine> {
        self.break_line();
        while matches!(
            self.lines.last(),
            Some(WalkthroughLine::Gap | WalkthroughLine::Rule)
        ) {
            self.lines.pop();
        }
        self.lines
    }
}

fn walk(node: ego_tree::NodeRef<Node>, style: &Style, cell: &mut CellBuilder, page: &Url) {
    match node.value() {
        Node::Text(text) => cell.text(text, style),
        Node::Element(element) => {
            let recurse = |style: &Style, cell: &mut CellBuilder| {
                for child in node.children() {
                    walk(child, style, cell, page);
                }
            };
            match element.name() {
                "br" => cell.break_line(),
                "hr" => cell.rule(),
                "img" => cell.has_image = true,
                "script" | "style" | "noscript" | "iframe" | "table" => {}
                "input" => {
                    if element
                        .attr("type")
                        .is_some_and(|kind| kind.eq_ignore_ascii_case("checkbox"))
                    {
                        cell.choice = true;
                    }
                }
                "a" => {
                    if node.descendants().any(|descendant| {
                        descendant
                            .value()
                            .as_element()
                            .is_some_and(|element| element.name() == "img")
                    }) {
                        cell.has_image = true;
                    } else {
                        let href = element
                            .attr("href")
                            .and_then(|href| resolve_link(page, href));
                        recurse(
                            &Style {
                                href,
                                ..style.clone()
                            },
                            cell,
                        );
                    }
                }
                "font" | "span" => {
                    let tone = element.attr("color").map(tone).unwrap_or(style.tone);
                    recurse(
                        &Style {
                            tone,
                            ..style.clone()
                        },
                        cell,
                    );
                }
                "b" | "strong" => recurse(
                    &Style {
                        bold: true,
                        ..style.clone()
                    },
                    cell,
                ),
                "p" | "div" | "li" | "center" => {
                    cell.break_line();
                    recurse(style, cell);
                    cell.break_line();
                }
                _ => recurse(style, cell),
            }
        }
        _ => {}
    }
}

fn collapse_whitespace(text: &str) -> String {
    let mut collapsed = String::with_capacity(text.len());
    let mut pending_space = false;
    for character in text.chars() {
        if character.is_ascii_whitespace() || character == '\u{a0}' {
            pending_space = true;
        } else {
            if pending_space {
                collapsed.push(' ');
                pending_space = false;
            }
            collapsed.push(character);
        }
    }
    if pending_space {
        collapsed.push(' ');
    }
    collapsed
}

fn trim_spans(mut spans: Vec<WalkthroughSpan>) -> Vec<WalkthroughSpan> {
    if let Some(first) = spans.first_mut() {
        first.text = first.text.trim_start().to_owned();
    }
    if let Some(last) = spans.last_mut() {
        last.text = last.text.trim_end().to_owned();
    }
    spans.retain(|span| !span.text.is_empty());
    spans
}

fn resolve_link(page: &Url, href: &str) -> Option<String> {
    let mut url = page.join(href.trim()).ok()?;
    if !matches!(url.scheme(), "http" | "https") || url.host_str().is_none() {
        return None;
    }
    url.set_scheme("https").ok()?;
    Some(url.into())
}

pub fn tone(color: &str) -> Option<WalkthroughTone> {
    let color = color.trim().trim_start_matches('#').to_ascii_lowercase();
    let hex = match color.as_str() {
        "red" => "ff0000",
        "maroon" => "800000",
        "orange" => "ffa500",
        "yellow" => "ffff00",
        "green" => "008000",
        "lime" => "00ff00",
        "teal" => "008080",
        "aqua" | "cyan" => "00ffff",
        "blue" => "0000ff",
        "navy" => "000080",
        "purple" => "800080",
        "fuchsia" | "magenta" => "ff00ff",
        "pink" => "ffc0cb",
        "gray" | "grey" => "808080",
        other => other,
    };
    let hex: String = match hex.len() {
        3 => hex.chars().flat_map(|digit| [digit, digit]).collect(),
        6 => hex.to_owned(),
        _ => return None,
    };
    let channel = |index: usize| {
        u8::from_str_radix(&hex[index..index + 2], 16)
            .ok()
            .map(|value| f64::from(value) / 255.0)
    };
    let (red, green, blue) = (channel(0)?, channel(2)?, channel(4)?);
    let max = red.max(green).max(blue);
    let min = red.min(green).min(blue);
    let lightness = (max + min) / 2.0;
    if max - min < 0.12 {
        return (0.2..0.8)
            .contains(&lightness)
            .then_some(WalkthroughTone::Muted);
    }
    let delta = max - min;
    let hue = if max == red {
        60.0 * ((green - blue) / delta).rem_euclid(6.0)
    } else if max == green {
        60.0 * ((blue - red) / delta + 2.0)
    } else {
        60.0 * ((red - green) / delta + 4.0)
    };
    Some(match hue {
        hue if !(15.0..345.0).contains(&hue) => WalkthroughTone::Red,
        hue if hue < 45.0 => WalkthroughTone::Orange,
        hue if hue < 70.0 => WalkthroughTone::Yellow,
        hue if hue < 165.0 => WalkthroughTone::Green,
        hue if hue < 200.0 => WalkthroughTone::Cyan,
        hue if hue < 255.0 => WalkthroughTone::Blue,
        hue if hue < 290.0 => WalkthroughTone::Purple,
        _ => WalkthroughTone::Pink,
    })
}

fn is_media_row(row: &[ParsedCell]) -> bool {
    let filled: Vec<&ParsedCell> = row
        .iter()
        .filter(|cell| !cell.cell.lines.is_empty() || cell.has_image)
        .collect();
    !filled.is_empty() && filled.iter().all(|cell| cell.has_image)
}

fn has_content(cell: &WalkthroughCell) -> bool {
    cell.lines.iter().any(|line| match line {
        WalkthroughLine::Text { spans, choice } => {
            *choice || spans.iter().any(|span| span.href.is_none())
        }
        _ => false,
    })
}

fn plain_text(lines: &[WalkthroughLine]) -> String {
    lines
        .iter()
        .filter_map(|line| match line {
            WalkthroughLine::Text { spans, .. } => Some(
                spans
                    .iter()
                    .map(|span| span.text.as_str())
                    .collect::<String>(),
            ),
            _ => None,
        })
        .collect::<Vec<_>>()
        .join(" ")
        .trim_matches(|character: char| {
            TITLE_DECORATIONS.contains(&character) || character.is_whitespace()
        })
        .to_owned()
}

fn document_title(document: &Html) -> String {
    let selector = Selector::parse("title").expect("static selector");
    let raw: String = document
        .select(&selector)
        .next()
        .map(|title| title.text().collect())
        .unwrap_or_default();
    let inner = raw
        .split_once('【')
        .and_then(|(_, rest)| rest.split_once('】'))
        .map_or(raw.as_str(), |(inner, _)| inner);
    inner.trim().trim_end_matches("攻略").trim().to_owned()
}

#[cfg(test)]
#[path = "walkthrough_page_tests.rs"]
mod tests;
