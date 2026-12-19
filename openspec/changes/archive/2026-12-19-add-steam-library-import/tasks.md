# Tasks

## 1. Launch spike (decision gate)

- [x] 1.1 Install one Steam visual novel that ships `steam_api*.dll` and one SteamStub-wrapped Steam game. Start each exe by hand with `SteamAppId` and `SteamGameId` set while Steam runs, and verify the original process keeps running (it does not exit and reappear as a child of `steam.exe`). Record both results in design.md.
- [x] 1.2 Repeat 1.1 through `LEProc.exe -run <exe>` and verify the game process inherits both variables and stays alive. Record the result in design.md.
- [x] 1.3 If 1.1 or 1.2 fails, stop and revise design.md Decision 1 before starting group 4. If both pass, mark Decision 1 as confirmed in design.md.

## 2. Data model

- [x] 2.1 Add the nullable `steam_app_id INTEGER` column and the `games_steam_app_id` index in `db/schema.rs` and bump `SCHEMA_VERSION` to 7. Verify with a db test that a version 6 database upgrades and keeps its rows.
- [x] 2.2 Add `#[serde(default)] steam_app_id: Option<u32>` to `GameInput` and `GameDetail`, read and write it in the db create, update and get paths, and verify a db test round-trips the value through create, update and get.
- [x] 2.3 Mirror `steamAppId` in `src/types/models.ts` and round-trip it in `gameInputFromDetail` (`src/lib/games.ts`). Verify with a vitest case that editing a game keeps its `steamAppId`.
- [x] 2.4 Verify with a package test in `transfers/package/tests.rs` that `steam_app_id` survives export and import, and that a package without the field still imports.

## 3. Steam discovery

- [x] 3.1 Add the `steam` module with a text VDF reader for quoted keys, nested braces, escapes and `//` comments. Verify with unit tests on fixture text copied from a real `libraryfolders.vdf` and `appmanifest_*.acf`.
- [x] 3.2 Add `steam_path()` reading `HKCU\Software\Valve\Steam\SteamPath` (with a non-Windows stub), plus `library_folders()` and `installed_apps()`. Apps count only when `StateFlags & 4` is set and the install folder exists. Verify with unit tests on a temp folder tree with an installed app, a downloading app, a missing folder and an unreadable library.
- [x] 3.3 Add `detect_executable()` following design Decision 6. Verify with unit tests covering an exact-name match, a `steam_api` neighbor, a size fallback with the uncertain flag, helper exes being ignored and an empty folder.

## 4. Steam launch

- [x] 4.1 Give `start_process_tree` an extra-environment argument that builds a Unicode environment block from the current environment plus the extras. Pass an empty list from existing callers. Verify with a Windows test that a child process sees an added variable, and that `bun run check` passes.
- [x] 4.2 In `launch_reserved`, pass `SteamAppId` and `SteamGameId` when `steam_app_id` is set, for both the direct and the Locale Emulator path. Verify in the real app that a Steam VN keeps running and its session is recorded.
- [x] 4.3 Add `ensure_steam_running()` per design Decision 2 (ActiveProcess pid check, live process check, detached `steam.exe -silent`, 30 s poll, `steam` error code) and call it before Steam launches. Verify in the real app that launching with Steam closed starts Steam silently and then the game, and that a missing Steam install gives the Steam error with no session recorded.

## 5. VNDB verification and scan command

- [x] 5.1 Add `VndbClient::releases_by_steam_ids` per design Decision 4. Verify with a unit test that a captured response is mapped by `steam` extlink, VNs are deduplicated per app id and app ids are batched by 50.
- [x] 5.2 Add the `SteamScan`, `SteamCandidate` and `VnRef` models with `rename_all = "camelCase"`, and add a db lookup of existing games by Steam app id and by a set of VNDB ids. Verify with a db test that both lookups find their game.
- [x] 5.3 Add the `scan_steam_library` command in `commands/steam.rs`, register it in `app.rs` and add the `api.ts` wrapper and TS types. Verify by running it in the real app against an installed Steam library: only VNs come back, and an imported or already linked VN has `existing` set.

## 6. Review dialog

- [x] 6.1 Add `SteamImportDialog` with the Import from Steam button on the Add Game page: one row per candidate, a checkbox, a VN select for multi-VN rows, the exe with a Change button using the existing file dialog, an uncertain mark and disabled In Library rows. Verify with a jsdom vitest that disabled rows cannot be picked and that the add button needs at least one picked row with an exe.
- [x] 6.2 Add picked rows by calling `createGame` once per row in sequence, collect per-row errors, show progress and invalidate library queries once at the end. Verify with a vitest using a mocked api that one failing row does not stop the others and its error is shown.
- [x] 6.3 Update CLAUDE.md (backend `steam` module, `steam_app_id`, Steam launch environment) and verify `bun run check` passes.

## 7. Integration check

- [x] 7.1 In the real app, scan, import two Steam VNs, launch one with and one without Launch in Japanese, play past a checkpoint, stop one from VNexus, and verify playtime, the play session, the translator attach and Magpie auto scale all behave like a manually added game.
