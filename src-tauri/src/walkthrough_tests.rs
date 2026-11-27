use super::*;

#[test]
fn dns_fallback_uses_address_records() {
    let lookup: DnsLookup = serde_json::from_str(
        r#"{"Answer":[{"type":5,"data":"alias.example."},{"type":1,"data":"192.0.2.1"}]}"#,
    )
    .unwrap();
    assert_eq!(lookup.addresses(), [SocketAddr::from(([192, 0, 2, 1], 0))]);
}

fn catalog(titles: &[&str]) -> Catalog {
    let links = titles
        .iter()
        .enumerate()
        .map(|(index, title)| Walkthrough {
            title: (*title).to_owned(),
            url: format!("https://seiya-saiga.com/game/brand/{index}.html"),
        })
        .collect();
    Catalog::new(links, 0)
}

fn find<'a>(catalog: &'a Catalog, titles: &[&str]) -> Option<&'a str> {
    best_match(catalog, titles).map(|link| link.title.as_str())
}

#[test]
fn extracts_walkthrough_links_from_every_index_layout() {
    let page = Url::parse("https://seiya-saiga.com/game/kouryaku.html").unwrap();
    let html = r#"
        <a href="http://seiya-saiga.com/game/kouryaku.html"><img src="../image/kouryaku.png"></a>
        <A href="galge.html">こちら</A>
        <td align="left"><B><A href="azarashi/amanee.html">あまねぇ -幼馴染お姉ちゃん-</A></B></td>
        <TD><a href="feng/aozora.html">青空の見える丘</a></TD>
        <a href="http://seiya-saiga.com/game/key/air.html">AIR</a>
        <a href="https://galge.seiya-saiga.com/game/mages/steinsgate_reboot.html">STEINS;GATE RE:BOOT</a>
        <a href="https://dlaf.jp/soft/dlaf/=/t/s/link/work/id/VJ01006708.html">DLsite:DL版</a>
        <a href='brand/rock.html'>Rock &amp; Roll</a>
        <abbr title="x">not a link</abbr>
    "#;
    let links: Vec<(String, String)> = extract_links(html, &page)
        .into_iter()
        .map(|link| (link.title, link.url))
        .collect();
    let expected = [
        (
            "あまねぇ -幼馴染お姉ちゃん-",
            "https://seiya-saiga.com/game/azarashi/amanee.html",
        ),
        (
            "青空の見える丘",
            "https://seiya-saiga.com/game/feng/aozora.html",
        ),
        ("AIR", "https://seiya-saiga.com/game/key/air.html"),
        (
            "STEINS;GATE RE:BOOT",
            "https://galge.seiya-saiga.com/game/mages/steinsgate_reboot.html",
        ),
        (
            "Rock & Roll",
            "https://seiya-saiga.com/game/brand/rock.html",
        ),
    ]
    .map(|(title, url)| (title.to_owned(), url.to_owned()));
    assert_eq!(links, expected);
}

#[test]
fn decodes_cp932_extensions_used_by_the_index() {
    let (bytes, _, _) = encoding_rs::SHIFT_JIS.encode("明日の君と逢うために～①～");
    let (text, _, errors) = encoding_rs::SHIFT_JIS.decode(&bytes);
    assert!(!errors);
    assert_eq!(text, "明日の君と逢うために～①～");
}

#[test]
fn matches_titles_despite_width_spacing_and_punctuation() {
    let catalog = catalog(&["ＡＬＩＣＥぱれーど", "サクラノ詩　－櫻の森の上を舞う－"]);
    assert_eq!(
        find(&catalog, &["ALICEぱれーど"]),
        Some("ＡＬＩＣＥぱれーど")
    );
    assert_eq!(
        find(&catalog, &["サクラノ詩 -櫻の森の上を舞う-"]),
        Some("サクラノ詩　－櫻の森の上を舞う－")
    );
}

#[test]
fn matches_on_the_main_title_when_subtitles_differ() {
    let catalog = catalog(&[
        "くりくりクリニック～悩める制服の癒し方～",
        "D.C.4 ～ダ・カーポ4～",
    ]);
    assert_eq!(find(&catalog, &["D.C.4"]), Some("D.C.4 ～ダ・カーポ4～"));
    assert_eq!(
        find(&catalog, &["くりくりクリニック"]),
        Some("くりくりクリニック～悩める制服の癒し方～")
    );
}

#[test]
fn never_links_a_different_installment() {
    let sequels = catalog(&["放課後シンデレラ2", "アイベヤ3"]);
    assert_eq!(find(&sequels, &["放課後シンデレラ"]), None);
    assert_eq!(find(&sequels, &["アイベヤ2"]), None);
    let numbered = catalog(&["ランス3"]);
    assert_eq!(find(&numbered, &["ランスⅢ"]), Some("ランス3"));
    assert_eq!(find(&numbered, &["ランスⅣ"]), None);
}

#[test]
fn keeps_plus_editions_apart_from_the_original() {
    let catalog = catalog(&["アマカノ2+", "アマカノ2"]);
    assert_eq!(find(&catalog, &["アマカノ2"]), Some("アマカノ2"));
    assert_eq!(find(&catalog, &["アマカノ2＋"]), Some("アマカノ2+"));
}

#[test]
fn prefers_the_pc_release_over_a_console_port() {
    let catalog = catalog(&["千恋＊万花 Switch版", "千恋＊万花"]);
    assert_eq!(find(&catalog, &["千恋＊万花"]), Some("千恋＊万花"));
}

#[test]
fn falls_back_to_the_main_title_and_rejects_unrelated_games() {
    let catalog = catalog(&["COCORO", "サマーポケッツ"]);
    assert_eq!(find(&catalog, &["ココロ", "COCORO"]), Some("COCORO"));
    assert_eq!(find(&catalog, &["Summer Pockets"]), None);
    assert_eq!(find(&catalog, &["", "x"]), None);
}
