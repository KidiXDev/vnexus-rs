# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

VNexus is a local-first visual novel library/launcher: a Tauri 2 desktop app with a React 19 + Vite frontend (`src/`) and a Rust backend (`src-tauri/`). It targets Windows only (NSIS bundle, Win32 APIs); `#[cfg(not(windows))]` branches exist just so the crate compiles and tests run elsewhere. The package manager is **bun**.

## Commands

```bash
bun run tauri dev          # full app (starts Vite on :1420 via beforeDevCommand)
bun run dev                # frontend only, in a browser (no Tauri backend)
bun run check              # full gate: typecheck, lint, line cap, vitest, cargo fmt/clippy/test, build
bun run typecheck          # tsc -b
bun run lint               # oxlint --deny-warnings (warnings fail)
bun run check:lines        # enforces the 800-line cap on src/ and src-tauri/src/
bun run test               # vitest (src/**/*.test.{ts,tsx})
```

Single tests:

```bash
bunx vitest run src/lib/frontend.test.tsx -t "test name"
cargo test --manifest-path src-tauri/Cargo.toml session::tests
```

Clippy runs with `--all-targets -- -D warnings`. Use `cargo fmt` for Rust and `bun run format` for the frontend. Oxfmt sorts imports and Tailwind classes.

## Hard constraints

- **800-line limit per `.ts`/`.tsx`/`.rs` file**, enforced by `scripts/check-lines.ts` and oxlint `max-lines`. Larger Rust modules use normal child modules for tests, declared with `#[cfg(test)] mod tests;`. See `session/tests.rs` and `translator/text_processing/tests.rs`.
- Vitest defaults to the node environment; component/hook tests need a `// @vitest-environment jsdom` first line.
- The CSP in `src-tauri/tauri.conf.json` only allows images from `self`, `cover:` (`http://cover.localhost`), `data:` and `https://*.vndb.org`. Local images are served by the custom async `cover` protocol (`app/cover_protocol.rs`, frontend `localImage()` in `src/lib/covers.ts`), which only serves files under `app_local_data_dir/covers/` with immutable caching; Tauri's `asset` protocol is disabled because it reads files on the WebView2 UI thread and stalls scrolling. New remote image hosts need a CSP change; new local image locations must live under `covers/` with content-addressed names.

## Architecture

### IPC contract (touches several files per change)

Adding or changing a backend command means updating, in lockstep:
1. the `#[tauri::command]` under `src-tauri/src/commands/`,
2. its registration in `generate_handler![...]` in `src-tauri/src/app.rs`,
3. the typed wrapper in `src/lib/api.ts` (all calls go through `call()`, which rethrows as `BackendError`),
4. the shapes in `src/types/models.ts`, a hand-maintained mirror of the types under `src-tauri/src/models/` (serde `rename_all = "camelCase"`; no codegen).

Errors cross the boundary as `AppError { code, message, field?, retryAfterMs? }` (`src-tauri/src/error.rs`). `From<rusqlite::Error>`/`From<io::Error>` log the detail and return a generic user-facing message.

Long-running transfers (package import/export) stream progress over a Tauri `Channel<TransferProgress>`. Game session state is pushed as the global `game-session` event (`started` / `checkpoint` / `stopped` / `error`).

### Backend (`src-tauri/src`)

- `app.rs` builds `AppState` and registers Tauri plugins and commands. `app/window.rs` manages the tray and window lifecycle. Closing the window **hides to tray**; real exit goes through the tray's Exit, which detaches running sessions after a final playtime save. Window geometry is persisted to config; `app/aspect.rs` enforces a 16:9 window on Windows.
- `commands/` holds command handlers grouped by feature. Handlers use `app::background` (`spawn_blocking`) for synchronous SQLite and filesystem work.
- `library.rs` is the domain layer over `Database` + `AssetStore`: input validation (`validation.rs`), cover ingestion, and VNDB overview application.
- `db.rs` and its submodules under `db/` wrap SQLite (rusqlite, bundled). Each operation opens a fresh connection (WAL, 5s busy timeout). The schema version lives in `PRAGMA user_version`. Search is an FTS5 trigram table kept in sync by triggers. Listing uses **keyset pagination** with opaque cursors that encode sort key + id and must match the query's sort/direction.
- `assets.rs` downloads/decodes covers and writes 320/640 variants under `covers/<game id>/`, with size and pixel limits and staged promotion for imports. Startup removes `covers/<uuid>/` folders with no game row; deleting a game also removes its `covers/screenshots/` thumbnails unless another install shares its VNDB ID.
- `session.rs` + `session/process.rs` launch games as a tracked Win32 process tree (job objects plus descendant snapshotting, so launcher-spawned children still count), checkpoint playtime every 60s, and emit `game-session` events. With `idleDetection` on, `IdleClock` polls `GetLastInputInfo` every 5s and retroactively excludes stretches of 5+ minutes without input; checkpoints hold back the in-progress idle time so the committed playtime never exceeds the final value.
- `app/startup.rs` writes/removes the `HKCU\…\Run` entry (`--autostart` arg; `startup: "tray"` keeps the window hidden on that launch). `commands/updates.rs` (`check_for_update`) compares the latest GitHub release tag with the app version. Game-launch minimize/hide and close-to-tray are handled in `app/window.rs`. "Launch in Japanese" downloads a pinned, SHA-256-verified Locale Emulator CLI into `locale-emulator/`.
- `vndb.rs` is the client for `api.vndb.org/kana` with a client-side rate limiter (190 req / 5 min) and retry/backoff. Responses are cached per game in `vndb_cache` (sections `overview`, `screenshots`, `characters`; characters expire after 24h). Once a game is VNDB-linked, its title/developer/description/release date are VNDB-owned: `update_game` rejects changing the link and ignores edits to those fields. A VNDB ID may be linked to only one game: `create_game`/`update_game` reject duplicates with `duplicate_game`, and on that error the editor's submit looks up the existing game with `find_game_by_vndb_id` to show a "Game Already Exists" dialog. Libraries created before this rule (and package imports) can still hold duplicates, so cache code keeps handling several installs per VNDB ID.
- `steam.rs` + `steam/` import installed Steam games (Add Game → Import from Steam, `scan_steam_library`). It reads `SteamPath` from `HKCU\Software\Valve\Steam`, every library in `steamapps/libraryfolders.vdf` and each `appmanifest_<id>.acf` (fully installed only, via a small hand-written VDF reader), then keeps only apps VNDB links to a release through `extlink = ["steam", id]` (`vndb/steam.rs`, 50 ids per request). `steam/executable.rs` guesses the exe (name match, `steam_api` neighbor, size; helpers like uninstallers and updaters dropped) and flags uncertain picks. Games store `steam_app_id`. The dialog adds picks through the normal `create_game`, and a game already in the library by app id or VNDB id is shown as In Library. Steam games launch through `steam.exe -applaunch <id>` so Steam injects its overlay (and F12 screenshots), and the session adopts the first new process whose image lies in the app's install folder (`_CommonRedist` installers skipped, 120s timeout). With Launch in Japanese they instead run their exe directly through Locale Emulator with `SteamAppId`/`SteamGameId` set (no overlay), since SteamStub-wrapped exes without them exit and restart under `steam.exe`, which would lose tracking. `steam::ensure_running` starts `steam.exe -silent` first and waits up to 60s for `ActiveProcess` (live `pid`, non-zero `ActiveUser`).
- `walkthrough.rs` finds a Seiya Saiga walkthrough for a game (`find_walkthrough`); a per-game `walkthrough_url` (HTTPS only, set in the editor) overrides it and the frontend then skips the lookup. It scans every `<a>` link on the Shift-JIS/CP932 index pages (main `kouryaku.html` plus the `galge.seiya-saiga.com` all-ages indexes), keeps only `https://*.seiya-saiga.com/game/<brand>/<page>.html` links, and caches them in memory plus `walkthroughs.json` (refresh after 12h, stale copy used when offline). Matching compares the game's Japanese title and main title against folded keys (full-width → ASCII, punctuation dropped, roman numerals → digits, platform markers removed): exact key 1.0, same main title before a `～`/`－`/` -` subtitle 0.9+, otherwise character-bigram Dice; differing installment numbers halve the score, console-only ports lose ties to PC, and anything below 0.85 is no match.
- `walkthrough/page.rs` turns a Seiya Saiga walkthrough page into structured data for the in-app reader (`get_walkthrough_page`, only `https://*.seiya-saiga.com/game/**.html`). Pages mix Shift-JIS and EUC-JP, so `decode` reads the charset from the header or `<meta>`. It parses with `scraper` (html5ever), keeps only leaf tables, uses the first single-cell table as the title, drops image links, product rows, and link-only tables, and emits cells as lines of spans (`<br>` splits lines, `<hr>` is a rule, `<input type=checkbox>` marks a choice, `<font color>` becomes a theme-safe tone). The frontend renders it with React elements (never raw HTML) in `WalkthroughDialog`, which keeps Seiya Saiga links in-app and stores ticked choices in localStorage.
- `config.rs` stores `AppConfig` as a compressed `config.vnxcfg` with a backup and atomic replace, and reports recoverable problems via `config_warning`.
- `transfers/package.rs` handles `.vnxpkg` archives, including version 2 imports and version 3 imports and exports. It enforces conflict policies and strict size limits.
- `magpie.rs` scales game windows in-process through `pixelift.dll` (Magpie.Core behind a C API, from [KidiXDev/pixelift](https://github.com/KidiXDev/pixelift)). The DLL, its `effects/` shaders and licenses are committed under `src-tauri/pixelift/` and bundled next to `vnexus.exe` via `bundle.resources`. The DLL is loaded from `current_exe()`'s folder on first use and its ABI major must be 0. Settings stay in `translator.magpie` (effect id, auto scale, windowed) but no longer need the LunaTranslator download: auto scale runs on `game-session` start, independent of the translator. Pixelift allows one session per process, and `px_start` fails while a stop is still in progress, so `start` waits it out.
- `remote_play.rs` streams games to the Android client through the Xenon engine ([KidiXDev/xenon](https://github.com/KidiXDev/xenon)). `xenon-host.exe` and `libxe54.dll` are committed under `src-tauri/xenon/` and bundled next to `vnexus.exe`. The host runs as a child process speaking line-delimited JSON over stdio (state dir `app_local_data_dir/remote-play`) and exits on tray Exit. While `remotePlay.enabled`, `RemotePlay::watch` keeps it listening (`listen`: server and discovery, nothing captured), so paired phones can connect with no game running. Each `game-session` start `attach`es the game's main window and its stop `detach`es it, without dropping the phone. While a game is hosted, `RemotePlay::follow_game` checks every second and re-attaches when the game settles on a different main window (fullscreen toggles, launcher to game) or when Xenon reaped a failed capture (`info.target` is null, and the phone was sent `StreamActive(false)`). Attach sends `followMagpie`: while Magpie scales the game, Xenon streams Magpie's scaling window cropped to its `Magpie.Dest*` rect and maps taps through `Magpie.Src*` and Magpie's cursor capture state, switching back when Magpie stops. Xenon paces clicks (move, 16 ms, press, at least 50 ms hold) and holds key taps and combos at least 50 ms on a per-session input thread so games that poll the mouse once per frame see taps, and re-encodes the last frame a few times after each keyframe so a static picture reaches the phone. Pairing needs no stream. Remote Play works on Windows Public, Private and Domain profiles subject to the firewall. Xenon restricts peer addresses and requires device authentication, with new pairing initiated on the PC. State changes are forwarded as the `remote-play` event (state, hosting game, client, size, LAN address), which `remote_play_status` also returns. Older phones without the app channel get `Bye` when nothing is attached, show "Waiting for a Game" and reconnect every 3s.
- Phones with Xenon's app channel send JSON requests that the sidecar relays as `{"event":"app"}`. `remote_play/companion.rs` answers them from a typed `Request` enum (the allow-list: `library.list`, `game.get`, `game.cover`, `session.current`, `session.launch`, `session.stop`, `walkthrough.find`, `walkthrough.page`, `walkthrough.translate`, `translator.history`, four `translator.action`s, `magpie.toggle`) using the same services as the desktop commands, and replies with `appReply`. Requests are handled on the async runtime and replies go through a stdin writer separate from the lifecycle lock (`remote_play/host.rs`), so a launch from the phone that ends in `attach` can't deadlock. `game-session`, `translator-line` and `translator-result` are forwarded as `appEvent` while a phone is connected.
- The Android client lives in `mobile/vnexus-play/` (Kotlin, Compose, its own Gradle build, not part of `bun run check`). See its README.
- `discord.rs` runs Rich Presence on its own thread; `app::sync_discord` is re-run after config changes, game edits, and session start/stop.

- Logging: `tauri-plugin-log` writes to `app_log_dir` (2 MB files, 3 kept; Settings → Open Logs Folder). Panics are logged by a hook in `app.rs`. The frontend forwards uncaught errors, unhandled rejections, render errors, and failed queries/mutations through `logToFile` (`src/lib/log.ts`, the plugin's `plugin:log|log` command, granted by `log:default` in both capability files).
- `app/webview_memory.rs` lowers the WebView2 memory target while the main window is hidden (tray, hide-on-launch, start minimized) and restores it on show. `webview2-com`/`windows-core` are pinned to the versions Tauri itself uses; bump them together with Tauri.

Data locations: `app_local_data_dir/{library.sqlite3, covers/, locale-emulator/}`, `app_config_dir/config.vnxcfg`, `app_log_dir/`.

### Frontend (`src/`)

- Routing: `HashRouter` in `App.tsx`. The library page is eager; detail, editor, and settings are `lazy` (loaders in `src/lib/routes.ts`, also used for hover preloading).
- Server state lives in TanStack Query (`src/lib/query.ts`: `queryClient`, `queryKeys`). `bootstrap` loads once (`staleTime: Infinity`) and carries config, stats, and running games. The library list is an infinite query keyed `['library', ...]`.
- Session events do not refetch. `applyGameSessionEvent` **patches cached queries in place** (library pages, game detail, bootstrap stats) and only invalidates library queries whose filter/sort depends on playtime or last-played. While any game runs, `App.tsx` also polls `list_running_games` every 2s to reconcile.
- Client UI state (view mode/sort, search, scroll positions, running map) lives in the Zustand store `src/stores/ui-store.ts`. Toasts use sonner (`toast` from `sonner`, `<Toaster>` mounted in `AppShell`).
- UI primitives in `src/components/ui/` are shadcn (`base-vega` style, built on `@base-ui/react`, not Radix). Styling is Tailwind v4 via `@tailwindcss/vite` with tokens in `src/index.css`.
- Large libraries are virtualized with `@tanstack/react-virtual` using exact fixed row sizes (`useCachedMeasurements`, no DOM measuring) and `directDomUpdatesMode: 'position'` (rows placed with `top`, not `translate3d`; per-row compositor layers made every row mount/unmount cost ~2 dropped frames in WebView2) and a virtual count of the full `filteredCount`, with skeleton placeholders for unloaded pages. `use-library-lookahead.ts` fetches pages and prefetches covers ~2 screens ahead in the scroll direction through `src/lib/image-cache.ts` (bounded LRU of decoded images); `RemoteImage` paints already-decoded images synchronously and fades in only first loads. The library shares one `GameContextMenu` located by `data-game-id`, rather than one menu per card.
