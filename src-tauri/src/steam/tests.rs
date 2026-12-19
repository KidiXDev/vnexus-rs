use super::*;
use std::fs;
use uuid::Uuid;

const LIBRARY_FOLDERS: &str = r#""libraryfolders"
{
	// written by Steam
	"0"
	{
		"path"		"C:\\Program Files (x86)\\Steam"
		"label"		""
		"apps"
		{
			"228980"		"432578926"
		}
	}
	"1"
	{
		"path"		"E:\\SteamLibrary"
		"apps"	[$WIN32]
		{
			"1340140"		"1231949836"
		}
	}
}
"#;

fn manifest(app_id: u32, name: &str, install_dir: &str, flags: u32) -> String {
    format!(
        "\"AppState\"\n{{\n\t\"appid\"\t\t\"{app_id}\"\n\t\"name\"\t\t\"{name}\"\n\t\"StateFlags\"\t\t\"{flags}\"\n\t\"installdir\"\t\t\"{install_dir}\"\n\t\"SizeOnDisk\"\t\t\"616832610\"\n\t\"InstalledDepots\"\n\t{{\n\t\t\"1340141\"\n\t\t{{\n\t\t\t\"manifest\"\t\t\"1\"\n\t\t}}\n\t}}\n}}\n"
    )
}

fn temp_root(label: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!("vnexus-steam-{label}-{}", Uuid::new_v4()));
    fs::create_dir_all(&root).unwrap();
    root
}

fn write(path: &Path, bytes: usize) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, vec![0u8; bytes]).unwrap();
}

fn add_app(library: &Path, app_id: u32, name: &str, install_dir: &str, flags: u32) {
    let steamapps = library.join("steamapps");
    fs::create_dir_all(steamapps.join("common").join(install_dir)).unwrap();
    fs::write(
        steamapps.join(format!("appmanifest_{app_id}.acf")),
        manifest(app_id, name, install_dir, flags),
    )
    .unwrap();
}

#[test]
fn vdf_reads_escapes_comments_conditionals_and_nesting() {
    let root = vdf::parse(LIBRARY_FOLDERS).unwrap();
    let folders = root.get("LibraryFolders").unwrap();
    assert_eq!(
        folders.get("0").unwrap().text("path"),
        Some(r"C:\Program Files (x86)\Steam")
    );
    assert_eq!(
        folders
            .get("1")
            .unwrap()
            .get("apps")
            .unwrap()
            .text("1340140"),
        Some("1231949836")
    );
    assert_eq!(vdf::parse("\"a\" { \"b\" \"c\""), None);
    assert_eq!(vdf::parse("\"a\" }"), None);
}

#[test]
fn manifest_fields_are_read() {
    let root = temp_root("manifest");
    add_app(&root, 1340140, "DRACU-RIOT!", "Dracu-Riot", 4);
    assert_eq!(
        installed_apps(&root),
        vec![SteamApp {
            app_id: 1340140,
            name: "DRACU-RIOT!".into(),
            install_dir: root.join("steamapps").join("common").join("Dracu-Riot"),
            size_on_disk: Some(616832610),
        }]
    );
}

#[test]
fn every_listed_library_is_scanned_and_broken_ones_are_skipped() {
    let steam = temp_root("main");
    let second = temp_root("second");
    let missing = steam.join("gone");
    let folders = format!(
        "\"libraryfolders\"\n{{\n\"0\" {{ \"path\" \"{}\" }}\n\"1\" {{ \"path\" \"{}\" }}\n\"2\" {{ \"path\" \"{}\" }}\n}}",
        steam.display().to_string().replace('\\', "\\\\"),
        second.display().to_string().replace('\\', "\\\\"),
        missing.display().to_string().replace('\\', "\\\\"),
    );
    fs::create_dir_all(steam.join("steamapps")).unwrap();
    fs::write(steam.join("steamapps").join("libraryfolders.vdf"), folders).unwrap();
    add_app(&steam, 10, "Main VN", "Main", 4);
    add_app(&second, 20, "Second VN", "Second", 4);
    add_app(&second, 30, "Downloading", "Downloading", 1026);
    add_app(&second, 40, "Removed", "Removed", 4);
    fs::remove_dir(second.join("steamapps").join("common").join("Removed")).unwrap();
    add_app(&second, 10, "Duplicate", "Main", 4);

    assert_eq!(library_folders(&steam).len(), 3);
    let ids: Vec<u32> = installed_apps(&steam)
        .iter()
        .map(|app| app.app_id)
        .collect();
    assert_eq!(ids.len(), 2);
    assert!(ids.contains(&10) && ids.contains(&20));
}

#[test]
fn missing_library_list_still_scans_the_steam_folder() {
    let steam = temp_root("bare");
    add_app(&steam, 10, "Main VN", "Main", 4);
    assert_eq!(library_folders(&steam), vec![steam.clone()]);
    assert_eq!(installed_apps(&steam).len(), 1);
}

#[test]
fn exact_name_match_wins_and_prefers_the_64_bit_build() {
    let dir = temp_root("exact");
    write(&dir.join("dracuriot.exe"), 40);
    write(&dir.join("dracuriot64.exe"), 70);
    write(&dir.join("bigtool.exe"), 900);
    let guess = detect_executable(&dir, &["Dracu-Riot", "DRACU-RIOT!"]).unwrap();
    assert_eq!(guess.path, dir.join("dracuriot64.exe"));
    assert!(!guess.uncertain);
}

#[test]
fn steam_api_neighbor_beats_size_and_is_flagged_without_a_name_match() {
    let dir = temp_root("api");
    write(&dir.join("bin").join("game.exe"), 10);
    write(&dir.join("bin").join("steam_api64.dll"), 1);
    write(&dir.join("other.exe"), 500);
    let guess = detect_executable(&dir, &["Some Title"]).unwrap();
    assert_eq!(guess.path, dir.join("bin").join("game.exe"));
    assert!(guess.uncertain);
}

#[test]
fn largest_candidate_is_the_fallback_and_a_single_exe_is_certain() {
    let dir = temp_root("size");
    write(&dir.join("engine.exe"), 10);
    write(&dir.join("tool.exe"), 20);
    let guess = detect_executable(&dir, &["Some Title"]).unwrap();
    assert_eq!(guess.path, dir.join("tool.exe"));
    assert!(guess.uncertain);

    let single = temp_root("single");
    write(&single.join("SummerPocketsRB.exe"), 10);
    let guess = detect_executable(&single, &["Summer Pockets REFLECTION BLUE"]).unwrap();
    assert!(!guess.uncertain);
}

#[test]
fn helper_programs_are_never_proposed() {
    let dir = temp_root("helpers");
    for helper in [
        "unins000.exe",
        "vc_redist.x64.exe",
        "DXSETUP.exe",
        "UnityCrashHandler64.exe",
        "crashpad_handler.exe",
        "NekoNyanUpdater.exe",
        "config.exe",
        "FFXII_TZA_GameSetting.exe",
    ] {
        write(&dir.join(helper), 1000);
    }
    assert_eq!(detect_executable(&dir, &["Game"]), None);
    write(&dir.join("game.exe"), 1);
    assert_eq!(
        detect_executable(&dir, &["Other"]).unwrap().path,
        dir.join("game.exe")
    );
}

#[test]
fn empty_folder_has_no_executable() {
    assert_eq!(detect_executable(&temp_root("empty"), &["Game"]), None);
}

#[test]
fn title_prefix_beats_a_size_tie_but_stays_flagged() {
    let dir = temp_root("prefix");
    write(&dir.join("engine.exe"), 20);
    write(&dir.join("Futamata.exe"), 20);
    write(&dir.join("abc.exe"), 900);
    let guess = detect_executable(&dir, &["Futamata Ren'ai Two Times the Trouble"]).unwrap();
    assert_eq!(guess.path, dir.join("Futamata.exe"));
    assert!(guess.uncertain);
}
