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

Clippy runs with `--all-targets -- -D warnings`. Formatting: `cargo fmt` for Rust, Prettier (`.prettierrc`: single quotes, no trailing commas, tailwind + organize-imports plugins) for TS.

## Hard constraints

- **800-line limit per `.ts`/`.tsx`/`.rs` file**, enforced by `scripts/check-lines.ts` and oxlint `max-lines`. Larger Rust modules keep their tests in sibling files wired with `#[cfg(test)] #[path = "x_tests.rs"] mod tests;` (see `db.rs`, `session.rs`, `textproc.rs`). `session_process.rs` is likewise a `#[path]` submodule of `session.rs`, not a top-level module.
- Vitest defaults to the node environment; component/hook tests need a `// @vitest-environment jsdom` first line.
- The CSP in `src-tauri/tauri.conf.json` only allows images from `self`, `cover:` (`http://cover.localhost`), `data:` and `https://*.vndb.org`. Local images are served by the custom async `cover` protocol (`cover_protocol.rs`, frontend `localImage()` in `src/lib/covers.ts`), which only serves files under `app_local_data_dir/covers/` with immutable caching; Tauri's `asset` protocol is disabled because it reads files on the WebView2 UI thread and stalls scrolling. New remote image hosts need a CSP change; new local image locations must live under `covers/` with content-addressed names.

## Architecture

### IPC contract (touches several files per change)

Adding or changing a backend command means updating, in lockstep:
1. the `#[tauri::command]` in `src-tauri/src/commands.rs` (or `commands/transfer.rs`),
2. its registration in `generate_handler![...]` in `src-tauri/src/lib.rs`,
3. the typed wrapper in `src/lib/api.ts` (all calls go through `call()`, which rethrows as `BackendError`),
4. the shapes in `src/types/models.ts`, a hand-maintained mirror of `src-tauri/src/models.rs` (serde `rename_all = "camelCase"`; no codegen).

Errors cross the boundary as `AppError { code, message, field?, retryAfterMs? }` (`src-tauri/src/error.rs`). `From<rusqlite::Error>`/`From<io::Error>` log the detail and return a generic user-facing message.

Long-running transfers (package import/export) stream progress over a Tauri `Channel<TransferProgress>`. Game session state is pushed as the global `game-session` event (`started` / `checkpoint` / `stopped` / `error`).

### Backend (`src-tauri/src`)

- `lib.rs` builds `AppState` in `setup`, manages the tray, single-instance, and window lifecycle. Closing the window **hides to tray**; real exit goes through the tray's Exit, which detaches running sessions after a final playtime save. Window geometry is persisted to config; `aspect.rs` enforces a 16:9 window on Windows.
- `commands.rs` holds thin command handlers over `AppState`. Blocking work (SQLite, filesystem) runs through `commands::background` (`spawn_blocking`).
- `library.rs` is the domain layer over `Database` + `AssetStore`: input validation (`validation.rs`), cover ingestion, and VNDB overview application.
- `db.rs` / `db_query.rs` / `db_cache.rs` / `db_schema.rs` wrap SQLite (rusqlite, bundled). Each operation opens a fresh connection (WAL, 5s busy timeout). The schema version lives in `PRAGMA user_version`. Search is an FTS5 trigram table kept in sync by triggers. Listing uses **keyset pagination** with opaque cursors that encode sort key + id and must match the query's sort/direction.
- `assets.rs` downloads/decodes covers and writes 320/640 variants under `covers/<game id>/`, with size and pixel limits and staged promotion for imports. Startup removes `covers/<uuid>/` folders with no game row; deleting a game also removes its `covers/screenshots/` thumbnails unless another install shares its VNDB ID.
- `session.rs` + `session_process.rs` launch games as a tracked Win32 process tree (job objects plus descendant snapshotting, so launcher-spawned children still count), checkpoint playtime every 60s, and emit `game-session` events. With `idleDetection` on, `IdleClock` polls `GetLastInputInfo` every 5s and retroactively excludes stretches of 5+ minutes without input; checkpoints hold back the in-progress idle time so the committed playtime never exceeds the final value.
- `startup.rs` writes/removes the `HKCU\…\Run` entry (`--autostart` arg; `startup: "tray"` keeps the window hidden on that launch). `updates.rs` (`check_for_update`) compares the latest GitHub release tag with the app version. Game-launch minimize/hide and close-to-tray are handled in `lib.rs`. "Launch in Japanese" downloads a pinned, SHA-256-verified Locale Emulator CLI into `locale-emulator/`.
- `vndb.rs` is the client for `api.vndb.org/kana` with a client-side rate limiter (190 req / 5 min) and retry/backoff. Responses are cached per game in `vndb_cache` (sections `overview`, `screenshots`, `characters`; characters expire after 24h). Once a game is VNDB-linked, its title/developer/description/release date are VNDB-owned: `update_game` rejects changing the link and ignores edits to those fields. A VNDB ID may be linked to only one game: `create_game`/`update_game` reject duplicates with `duplicate_game`, and on that error the editor's submit looks up the existing game with `find_game_by_vndb_id` to show a "Game Already Exists" dialog. Libraries created before this rule (and package imports) can still hold duplicates, so cache code keeps handling several installs per VNDB ID.
- `walkthrough.rs` finds a Seiya Saiga walkthrough for a game (`find_walkthrough`); a per-game `walkthrough_url` (HTTPS only, set in the editor) overrides it and the frontend then skips the lookup. It scans every `<a>` link on the Shift-JIS/CP932 index pages (main `kouryaku.html` plus the `galge.seiya-saiga.com` all-ages indexes), keeps only `https://*.seiya-saiga.com/game/<brand>/<page>.html` links, and caches them in memory plus `walkthroughs.json` (refresh after 12h, stale copy used when offline). Matching compares the game's Japanese title and main title against folded keys (full-width → ASCII, punctuation dropped, roman numerals → digits, platform markers removed): exact key 1.0, same main title before a `～`/`－`/` -` subtitle 0.9+, otherwise character-bigram Dice; differing installment numbers halve the score, console-only ports lose ties to PC, and anything below 0.85 is no match.
- `walkthrough_page.rs` turns a Seiya Saiga walkthrough page into structured data for the in-app reader (`get_walkthrough_page`, only `https://*.seiya-saiga.com/game/**.html`). Pages mix Shift-JIS and EUC-JP, so `decode` reads the charset from the header or `<meta>`. It parses with `scraper` (html5ever), keeps only leaf tables, uses the first single-cell table as the title, drops image links, product rows, and link-only tables, and emits cells as lines of spans (`<br>` splits lines, `<hr>` is a rule, `<input type=checkbox>` marks a choice, `<font color>` becomes a theme-safe tone). The frontend renders it with React elements (never raw HTML) in `WalkthroughDialog`, which keeps Seiya Saiga links in-app and stores ticked choices in localStorage.
- `config.rs` stores `AppConfig` as a compressed `config.vnxcfg` with a backup and atomic replace, and reports recoverable problems via `config_warning`.
- `packages.rs` handles `.vnxpkg` (version 2) zip export/import with conflict policies and strict size limits; `transfers.rs` fronts it.
- `discord.rs` runs Rich Presence on its own thread; `commands::sync_discord` is re-run after config changes, game edits, and session start/stop.

- Logging: `tauri-plugin-log` writes to `app_log_dir` (2 MB files, 3 kept; Settings → Open Logs Folder). Panics are logged by a hook in `lib.rs`. The frontend forwards uncaught errors, unhandled rejections, render errors, and failed queries/mutations through `logToFile` (`src/lib/log.ts`, the plugin's `plugin:log|log` command, granted by `log:default` in both capability files).
- `webview_memory.rs` lowers the WebView2 memory target while the main window is hidden (tray, hide-on-launch, start minimized) and restores it on show. `webview2-com`/`windows-core` are pinned to the versions Tauri itself uses; bump them together with Tauri.

Data locations: `app_local_data_dir/{library.sqlite3, covers/, locale-emulator/}`, `app_config_dir/config.vnxcfg`, `app_log_dir/`.

### Frontend (`src/`)

- Routing: `HashRouter` in `App.tsx`. The library page is eager; detail, editor, and settings are `lazy` (loaders in `src/lib/routes.ts`, also used for hover preloading).
- Server state lives in TanStack Query (`src/lib/query.ts`: `queryClient`, `queryKeys`). `bootstrap` loads once (`staleTime: Infinity`) and carries config, stats, and running games. The library list is an infinite query keyed `['library', ...]`.
- Session events do not refetch. `applyGameSessionEvent` **patches cached queries in place** (library pages, game detail, bootstrap stats) and only invalidates library queries whose filter/sort depends on playtime or last-played. While any game runs, `App.tsx` also polls `list_running_games` every 2s to reconcile.
- Client UI state (view mode/sort, search, scroll positions, running map) lives in the Zustand store `src/stores/ui-store.ts`. Toasts use sonner (`toast` from `sonner`, `<Toaster>` mounted in `AppShell`).
- UI primitives in `src/components/ui/` are shadcn (`base-vega` style, built on `@base-ui/react`, not Radix). Styling is Tailwind v4 via `@tailwindcss/vite` with tokens in `src/index.css`.
- Large libraries are virtualized with `@tanstack/react-virtual` using exact fixed row sizes (`useCachedMeasurements`, no DOM measuring) and `directDomUpdatesMode: 'position'` (rows placed with `top`, not `translate3d`; per-row compositor layers made every row mount/unmount cost ~2 dropped frames in WebView2) and a virtual count of the full `filteredCount`, with skeleton placeholders for unloaded pages. `use-library-lookahead.ts` fetches pages and prefetches covers ~2 screens ahead in the scroll direction through `src/lib/image-cache.ts` (bounded LRU of decoded images); `RemoteImage` paints already-decoded images synchronously and fades in only first loads. The library shares one `GameContextMenu` located by `data-game-id`, rather than one menu per card.
