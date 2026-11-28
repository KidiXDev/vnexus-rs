use super::*;

const PAGE: &str = "https://galge.seiya-saiga.com/game/circus/dacapo4.html";

const FIXTURE: &str = r##"
<html><head><title>誠也の部屋：別館【D.C.4 〜ダ・カーポ4〜　攻略】</title>
<script>alert(1)</script></head>
<body><DIV ALIGN="CENTER"><table width='830"'><TBODY><TR><TH><BR>
  <table><TR><TH bgcolor="#6666ff"><font color="#ffffff" size="4">★D.C.4 〜ダ・カーポ4〜★</font></TH></TR></table>
  <table><tr>
    <td bgcolor="#333333"><A href="https://galge.seiya-saiga.com/"><img src="../../image/top.png"></A></td>
    <td bgcolor="#333333"><a href="https://x.com/share" class="twitter-share-button">Tweet</a><script>x()</script></td>
  </tr></table>
  <table bgcolor="#ffffff"><TBODY>
    <TR><TD align="center">最終更新日</TD><TD align="center">メーカーリンク</TD></TR>
    <TR><TD align="center">19/05/31</TD><TD rowspan="2"><A href="https://circus-co.jp/"><img src="circusb1.jpg"></A></TD></TR>
    <TR><td colspan="5">&nbsp;<br></td></TR>
    <TR><td colspan="5"><a href="http://seiya-saiga.com/save/dacapo4.zip">フルコンプセーブ</a>│<a href="dacapo5.html">D.C.5</a></td></TR>
  </TBODY></table>
  <table><TBODY>
    <TR><td align="center" bgcolor="#ccffff"><b>生誕のアルティメットパーティー！</b></td><td bgcolor="#ccffff"><b>白河 ひより、&nbsp;美嶋 未羽</b></td></TR>
    <TR><td align="left">【PROLOGUE】から開始<br>
      <font color="#fa0000">◆セーブ01</font><br>
      <input type="checkbox">『ショッピングエリア』│二乃<br>
      <font color="#0000ff">END</font><br>
      <br>
      <hr>
      <font color="#fa0000">◆セーブ01</font>から<br>
      <input type="checkbox">『ハートクイーン城』│諳子<br>
      <font color="#0000ff">未読イベ回収後終了<br></font>
      <hr>
    </td><td>&nbsp;<font color="#ff66cc">※有里栖END2後に</font><br>　【D.C.】から開始</td></TR>
    <TR><td><a href="https://amzn.to/x"><img src="dacapo4.jpg"><br>D.C.4 │<br>Amazon</a>／<a href="https://al.dmm.com/">DMM GAMES:DL版</a></td><td></td></TR>
  </TBODY></table>
  <table><tr><td><a href="https://al.dmm.com/"><img src="pl.jpg"><br>D.C. Re:tune</a></td></tr></table>
  <a href="https://image.getchu.com/"><img src="banner.jpg"></a>
</TH></TR></TBODY></table></DIV></body></html>
"##;

fn text(content: &str) -> WalkthroughSpan {
    WalkthroughSpan {
        text: content.to_owned(),
        bold: false,
        tone: None,
        href: None,
    }
}

fn line(spans: Vec<WalkthroughSpan>, choice: bool) -> WalkthroughLine {
    WalkthroughLine::Text { spans, choice }
}

fn parsed() -> WalkthroughPage {
    parse(FIXTURE, &Url::parse(PAGE).unwrap())
}

#[test]
fn keeps_walkthrough_tables_and_drops_navigation_and_shop_content() {
    let page = parsed();
    assert_eq!(page.title, "D.C.4 〜ダ・カーポ4〜");
    assert_eq!(page.url, PAGE);
    assert_eq!(page.tables.len(), 2);
    let guide = &page.tables[1];
    assert_eq!(guide.rows.len(), 2);
    assert!(guide.rows[0].iter().all(|cell| cell.header));
    assert!(guide.rows[0][0].centered);
    assert_eq!(
        guide.rows[0][1].lines,
        [line(
            vec![WalkthroughSpan {
                bold: true,
                ..text("白河 ひより、 美嶋 未羽")
            }],
            false
        )]
    );
}

#[test]
fn turns_cells_into_lines_with_choices_tones_gaps_and_rules() {
    let page = parsed();
    let red = |content: &str| WalkthroughSpan {
        tone: Some(WalkthroughTone::Red),
        ..text(content)
    };
    let blue = |content: &str| WalkthroughSpan {
        tone: Some(WalkthroughTone::Blue),
        ..text(content)
    };
    assert_eq!(
        page.tables[1].rows[1][0].lines,
        [
            line(vec![text("【PROLOGUE】から開始")], false),
            line(vec![red("◆セーブ01")], false),
            line(vec![text("『ショッピングエリア』│二乃")], true),
            line(vec![blue("END")], false),
            WalkthroughLine::Rule,
            line(vec![red("◆セーブ01"), text("から")], false),
            line(vec![text("『ハートクイーン城』│諳子")], true),
            line(vec![blue("未読イベ回収後終了")], false),
        ]
    );
    assert_eq!(
        page.tables[1].rows[1][1].lines,
        [
            line(
                vec![WalkthroughSpan {
                    tone: Some(WalkthroughTone::Pink),
                    ..text("※有里栖END2後に")
                }],
                false
            ),
            line(vec![text("【D.C.】から開始")], false),
        ]
    );
}

#[test]
fn resolves_links_to_https_and_keeps_layout_spans() {
    let page = parsed();
    let info = &page.tables[0];
    assert_eq!(info.rows[1][1].row_span, 2);
    assert!(info.rows[1][1].lines.is_empty());
    assert_eq!(info.rows[2][0].col_span, 5);
    let WalkthroughLine::Text { spans, .. } = &info.rows[2][0].lines[0] else {
        panic!("expected text");
    };
    let links: Vec<(&str, Option<&str>)> = spans
        .iter()
        .map(|span| (span.text.as_str(), span.href.as_deref()))
        .collect();
    assert_eq!(
        links,
        [
            (
                "フルコンプセーブ",
                Some("https://seiya-saiga.com/save/dacapo4.zip")
            ),
            ("│", None),
            (
                "D.C.5",
                Some("https://galge.seiya-saiga.com/game/circus/dacapo5.html")
            ),
        ]
    );
}

#[test]
fn falls_back_to_the_document_title_without_a_banner() {
    let html = "<title>誠也の部屋【青空の見える丘　攻略】</title><table><tr><td>a</td><td>b</td></tr></table>";
    let page = parse(html, &Url::parse(PAGE).unwrap());
    assert_eq!(page.title, "青空の見える丘");
    assert_eq!(page.tables.len(), 1);
}

#[test]
fn decodes_each_page_with_its_declared_charset() {
    let text = "<meta http-equiv=\"content-type\" content=\"text/html; charset=EUC-JP\">攻略①";
    let (euc, _, _) = encoding_rs::EUC_JP.encode(text);
    assert_eq!(decode(&euc, Some("text/html")), text);
    let (sjis, _, _) = encoding_rs::SHIFT_JIS.encode("<title>攻略①</title>");
    assert_eq!(decode(&sjis, None), "<title>攻略①</title>");
    assert_eq!(
        decode("攻略".as_bytes(), Some("text/html; charset=UTF-8")),
        "攻略"
    );
}

#[test]
fn maps_site_colors_to_readable_tones() {
    assert_eq!(tone("#fa0000"), Some(WalkthroughTone::Red));
    assert_eq!(tone("#0000FF"), Some(WalkthroughTone::Blue));
    assert_eq!(tone("#ff66cc"), Some(WalkthroughTone::Pink));
    assert_eq!(tone("green"), Some(WalkthroughTone::Green));
    assert_eq!(tone("#999"), Some(WalkthroughTone::Muted));
    assert_eq!(tone("#000000"), None);
    assert_eq!(tone("#ffffff"), None);
    assert_eq!(tone("nonsense"), None);
}
