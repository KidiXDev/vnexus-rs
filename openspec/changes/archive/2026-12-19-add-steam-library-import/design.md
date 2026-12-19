# Design

## Context

See proposal.md for the motivation and specs/ for the required behavior.

Current state that shapes the approach:

- `SessionManager::launch_reserved` (`session.rs`) starts the exe with `CreateProcessW` inside a job object, and `session/process.rs` adopts descendants by snapshot. Playtime, idle exclusion, `process_ids` (used by the translator and Magpie) and Stop all depend on VNexus being the parent of the game process. Locale Emulator works by starting `LEProc.exe -run <exe>` through that same path.
- A game that calls `SteamAPI_RestartAppIfNecessary` and finds no Steam launch context exits right away and asks Steam to start it again. The new copy is a child of `steam.exe`, so today VNexus would record a session of a few seconds and lose the game.
- On disk, `HKCU\Software\Valve\Steam\SteamPath` gives the Steam folder. `steamapps\libraryfolders.vdf` lists every library and the app ids in it. Each `appmanifest_<id>.acf` holds `name`, `installdir`, `StateFlags` and `SizeOnDisk`. None of these records the exe. The binary `appcache\appinfo.vdf` does, but it is missing on at least one real install, so it cannot be relied on.
- VNDB's `/release` endpoint accepts `["extlink","=",["steam",<id>]]` filters joined with `or`. A test with Steins;Gate, OBS Studio and Wallpaper Engine returned only Steins;Gate, linked to `v2002`.
- `create_game` already links VNDB, fetches the overview and cover and rolls back on failure. `linked_game` finds an existing game by VNDB id.
- `.vnxpkg` stores `Vec<GameDetail>` through serde, so a new field marked `#[serde(default)]` stays compatible with version 2 and 3 packages.
- The `windows` crate already has `Win32_System_Registry` enabled.

## Goals / Non-Goals

**Goals:**

- Keep a single launch and tracking path for every game. Steam games go through the same job object as manual games.
- Do the scan with no new dependencies and no files written into Steam folders.
- Reuse `create_game` for adding, so imported games cannot drift from manual adds.

**Non-Goals:**

- Launching through `steam://rungameid` and adopting a process VNexus did not start.
- Reading Steam launch options, the Steam overlay or `appinfo.vdf`.
- Changing an existing library game during import.

## Decisions

### 1. Launch the exe directly with `SteamAppId` and `SteamGameId` set

When `steam_app_id` is set, `launch_reserved` adds `SteamAppId=<id>` and `SteamGameId=<id>` to the child's environment. These are the variables Steam sets when it launches a game, and the Steam API uses them to skip the restart through Steam. With Launch in Japanese on, the variables go on `LEProc.exe`, which passes its environment to the game.

`start_process_tree` gains an extra-environment argument. It builds a Unicode environment block from the current environment plus the extras and passes `CREATE_UNICODE_ENVIRONMENT`. Manual games pass an empty list and keep today's behavior.

Alternatives considered:

- Launch through `steam://rungameid/<id>` and adopt the game process by its image path under the install folder. This handles DRM wrappers for sure, but it needs new adoption code with timeouts (updates, EULA dialogs), it loses the job object from the first instant, and Locale Emulator cannot work because Steam starts the exe. It stays as the fallback if the spike fails (see Risks).
- Write `steam_appid.txt` next to the exe. It also stops the restart, but it writes into the user's Steam folder and Steam's file verification can delete it.

**Confirmed by spike (2026-12-19)** with DRACU-RIOT! (app 1340140), whose `dracuriot64.exe` ships `steam_api64.dll` and is SteamStub-wrapped (`.bind` section). Summer Pockets REFLECTION BLUE and Sakura no Uta are wrapped the same way. All runs had Steam running.

| Run | Result |
|-----|--------|
| Direct, no variables | started process exits with code 53 and Steam relaunches the game as a child of `steam.exe` |
| Direct, `SteamAppId` + `SteamGameId` | started process is still the game after 15 s, parent is the launcher |
| `LEProc.exe -run`, both variables | `LEProc` stays alive and the game runs as its child, so it lands in the job object |

### 2. Start Steam first when it is not running

Steam must be running and logged in for the Steam API to start inside the game. Before launching a Steam game, check `HKCU\Software\Valve\Steam\ActiveProcess`: `pid` must name a live `steam.exe` and `ActiveUser` must be non-zero. Otherwise run `SteamExe` (or `<SteamPath>\steam.exe`) with `-silent`, outside the game's job object, and poll every 500 ms for up to 60 s. Cold starts often run an update check, so 30 s was too tight. On timeout, return `AppError` with code `steam` and the message "Steam could not be started". The launch reservation is released as on any other launch failure.

Alternative: refuse with "Start Steam first". This is simpler, but it adds a manual step to every launch after a reboot.

### 3. Hand-written VDF reader in a new `steam` module

Text KeyValues are quoted strings, braces and `//` comments. A reader of about 60 lines turns them into a nested map. `steam/mod.rs` owns `steam_path()` (registry), `library_folders()`, `installed_apps()` (manifests with `StateFlags & 4` and an existing install folder) and `detect_executable()`. All of it is synchronous and runs through `app::background`. Unit tests use fixture strings copied from a real `libraryfolders.vdf` and `.acf`.

Alternative: the `keyvalues-parser` crate. Rejected, since a dependency for a format this small is not worth it.

### 4. One batched VNDB lookup per 50 app ids

New `VndbClient::releases_by_steam_ids(&[u32]) -> HashMap<u32, Vec<VnRef>>`. It posts to `/release` with an `or` of `extlink` filters, 50 ids per request, fields `extlinks{name,id},vns{id,title}`, `results: 100`, and follows `page` while `more` is true. Each release is mapped back to its app id through its `steam` extlink. VNs are deduplicated per app id. It goes through the existing `post` helper, so rate limiting, retry and error mapping come for free.

### 5. `scan_steam_library` returns only verified VNs

The command returns `SteamScan { games: Vec<SteamCandidate> }`, or an error with code `steam_not_found`. Each `SteamCandidate` has `app_id`, `name`, `install_dir`, `executable_path: Option<String>`, `executable_uncertain: bool`, `size_on_disk`, `vns: Vec<VnRef>` (one or more) and `existing: Option<LinkedGame>`. `existing` is filled when a game with the same `steam_app_id`, or with any of the candidate VNDB ids, is already in the library. Non-VN apps never leave the backend.

### 6. Executable detection heuristic

The heuristic looks at `*.exe` files in the install folder and one level below. It drops names containing `unins`, `setup`, `redist`, `dotnet`, `unitycrashhandler`, `crashpad`, `crashreport`, `updater`, `config` or `setting` (NekoNyan ships a 103 MB updater that would otherwise win on size). Candidates are ranked by:

1. File stem equal to the install folder name or the app name, after both are lowercased and stripped of everything but ASCII letters and digits. A trailing `64` on the stem is ignored, so `dracuriot64.exe` matches `Dracu-Riot` and wins over `dracuriot.exe` on size.
2. File stem of at least 4 characters that starts the install folder name or app name (`Futamata.exe` for *Futamata Ren'ai Two Times the Trouble*).
3. A `steam_api*.dll` in the same folder.
4. File size, largest first.

`executable_uncertain` is true when the best candidate has no exact match (rule 1) and more than one candidate exists. An empty candidate list gives `executable_path: None`, and the row needs a pick before it can be added.

### 7. Data model: `steam_app_id INTEGER`, nullable, indexed, not unique

The column is added through `add_missing_column`, with `SCHEMA_VERSION` set to 7 and `CREATE INDEX IF NOT EXISTS games_steam_app_id`. It is not unique, because package imports with "Import as copies" may legitimately duplicate a row. `GameInput` and `GameDetail` get `#[serde(default)] steam_app_id: Option<u32>`, and so do the TS mirrors. `gameInputFromDetail` round-trips it, so editing a game keeps the id. The editor shows no field for it.

### 8. Adding reuses `create_game` from the dialog

The review dialog calls the existing `createGame` once per picked row, one at a time, with `vndbId`, `executablePath`, `steamAppId`, an empty title (VNDB fills it) and the VNDB cover. Calls run in sequence, so the VNDB rate limiter and the asset lock stay simple. Failures are collected per row and shown in the dialog. The library query is invalidated once at the end. No bulk backend command is needed.

### 9. UI entry point

An Import from Steam button sits in the Add Game page header and opens `SteamImportDialog`. The dialog has one checkbox per row, a VN select when a row has several candidates, the proposed exe with a Change button (existing file picker) and a warning mark when `executableUncertain` is true. Rows with `existing` are disabled and labeled In Library.

## Risks / Trade-offs

- [Some DRM-wrapped exes (SteamStub) may restart through Steam even with the environment set] → Task group 1 is a spike with one Steam API VN and one SteamStub-wrapped game. If the restart still happens, stop before task group 4 and revise this design toward the `steam://` launch with adoption.
- [Locale Emulator may not pass the environment to the game] → Covered by the same spike. If it does not, revise this design before task group 4 as well.
- [`ActiveProcess\pid` can be stale after a Steam crash] → Check that the pid names a live `steam.exe` before trusting it.
- [The exe heuristic picks a launcher or config tool] → The row is flagged when the choice is uncertain, and the exe can be changed in the dialog or later in the editor.
- [Large Steam libraries (hundreds of VNs) make the add loop slow] → Each add costs one VNDB overview request. The rate limiter allows 190 per 5 minutes, and the dialog shows per-row progress.
- [Steam may count playtime twice] → Steam records its own playtime while the Steam API runs. This is expected and VNexus does not read it.

## Migration Plan

Schema version 7 only adds a nullable column and an index, so existing databases upgrade in place. Downgrading to an older VNexus leaves an unknown column that the older schema code ignores. Packages stay readable in both directions through serde defaults.
