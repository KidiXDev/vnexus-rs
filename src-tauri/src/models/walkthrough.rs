use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Walkthrough {
    pub title: String,
    pub url: String,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WalkthroughPage {
    pub url: String,
    pub title: String,
    pub tables: Vec<WalkthroughTable>,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WalkthroughTable {
    pub rows: Vec<Vec<WalkthroughCell>>,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WalkthroughCell {
    pub header: bool,
    pub centered: bool,
    pub col_span: u16,
    pub row_span: u16,
    pub lines: Vec<WalkthroughLine>,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum WalkthroughLine {
    Text {
        spans: Vec<WalkthroughSpan>,
        choice: bool,
    },
    Gap,
    Rule,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WalkthroughSpan {
    pub text: String,
    pub bold: bool,
    pub tone: Option<WalkthroughTone>,
    pub href: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum WalkthroughTone {
    Red,
    Orange,
    Yellow,
    Green,
    Cyan,
    Blue,
    Purple,
    Pink,
    Muted,
}
