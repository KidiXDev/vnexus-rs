<div align="center">

<img src="src-tauri/icons/128x128.png" alt="VNexus logo" width="96" height="96" />

# VNexus

**A fast, local-first visual novel library and launcher for Windows, with a built-in in-game translator.**

[![License: GPL v3](https://img.shields.io/badge/license-GPL--3.0-blue.svg)](LICENSE)
![Platform: Windows](https://img.shields.io/badge/platform-Windows%2010%20%7C%2011-0078d4.svg)
[![Built with Tauri](https://img.shields.io/badge/built%20with-Tauri%202-24c8db.svg)](https://tauri.app)

</div>

---

VNexus keeps your visual novel collection in one place. It tracks how long you play, pulls
metadata from [VNDB](https://vndb.org), and can translate games while you play them. Your
library stays on your own machine: there is no account, no cloud sync and no telemetry.

## Features

### Library
- Fast, virtualized library that stays smooth with thousands of games, in grid or list view
- Search, filter and sort by title, playtime, last played and more
- Cover art from VNDB or your own images, stored and resized locally
- Favorites, custom tags and per-game launch arguments

### Playtime and statistics
- Accurate playtime tracking that follows the whole process tree, including games started
  through launchers
- Statistics page with daily history, weekday and hour-of-day charts, and session records
- Discord Rich Presence for the game you are playing

### VNDB integration
- Link games to VNDB to fill in title, developer, description, release date and cover
- Browse screenshots and characters, with content filters for explicit and violent material
  and spoiler levels

### Launching
- Launch games in a Japanese locale through [Locale Emulator](https://github.com/xupefei/Locale-Emulator)
- Built-in walkthrough reader for [Seiya Saiga](https://seiya-saiga.com) guides

### In-game translator
- Reads text straight from running games using the LunaTranslator hook engine
- Translates with Google Translate or any OpenAI-compatible service (OpenAI, DeepSeek,
  OpenRouter, Gemini, Ollama or your own endpoint), with streaming output and several
  providers side by side
- LunaTranslator's built-in text cleanup filters, plus replacement rules and a proper noun
  dictionary that can import character names from VNDB
- Floating overlay that follows the game window, with auto height, auto hide, click-through,
  custom fonts and text effects
- Per-game overrides for languages, providers and dictionaries
- Global hotkeys and one-click window upscaling with [Magpie](https://github.com/Blinue/Magpie)
- API keys are encrypted with Windows DPAPI and never leave the backend

### Data portability
- Export and import your whole library as a `.vnxpkg` package
- Migrate an existing library from the earlier Electron version of VNexus

## Installation

Download the latest installer from the [Releases](https://github.com/KidiXDev/vnexus-rs/releases)
page and run it.

VNexus requires Windows 10 or 11 with the Microsoft Edge WebView2 runtime, which is already
installed on Windows 11. Translator components (about 66 MB) are downloaded on demand from the
official LunaTranslator release the first time you enable the translator.

## Building from source

### Prerequisites

- Windows 10 or 11
- [Rust](https://rustup.rs) (stable, 2024 edition)
- [Bun](https://bun.sh)
- The [Tauri prerequisites for Windows](https://tauri.app/start/prerequisites/): Microsoft
  C++ Build Tools and WebView2

### Development

```bash
git clone https://github.com/KidiXDev/vnexus-rs.git
cd vnexus-rs
bun install
bun run tauri dev
```

`bun run dev` starts only the frontend in a browser, without the Rust backend.

### Production build

```bash
bun run tauri build
```

The NSIS installer is written to `src-tauri/target/release/bundle/nsis/`.

### Checks

Run the full quality gate before opening a pull request:

```bash
bun run check
```

It runs TypeScript type checking, oxlint, the 800-line file limit, Vitest, `cargo fmt`,
Clippy with warnings as errors, the Rust tests and a production build.

## Tech stack

| Layer | Technologies |
| --- | --- |
| Desktop shell | [Tauri 2](https://tauri.app) |
| Frontend | React 19, TypeScript, Vite, Tailwind CSS 4, shadcn/ui on Base UI, TanStack Query and Virtual, Zustand |
| Backend | Rust, SQLite (rusqlite with FTS5 search), reqwest, Win32 APIs |
| Tooling | Bun, oxlint, Prettier, Vitest, Clippy |

## Project structure

```
src/               React frontend
  pages/           Library, game detail, editor, statistics, settings and translator pages
  components/      Shared components, with shadcn/ui primitives in components/ui
  overlay/         Floating translation overlay window
  translator-*/    Translator settings and tool windows
  lib/             Typed backend API, query client and helpers
src-tauri/src/     Rust backend
  commands.rs      Tauri command handlers
  library.rs, db*.rs   Library domain logic and SQLite storage
  session*.rs      Game launching and playtime tracking
  vndb.rs          VNDB API client with rate limiting and caching
  translator*.rs, texthook.rs, overlay.rs   In-game translator
```

## Where your data lives

| Data | Location |
| --- | --- |
| Library database, covers, translator components | `%LOCALAPPDATA%\com.kidixdev.vnexus.tauri` |
| Settings and encrypted API keys | `%APPDATA%\com.kidixdev.vnexus.tauri` |

Uninstalling VNexus never touches your installed games.

## Contributing

Contributions are welcome. Please open an issue first for larger changes so the approach can
be discussed.

1. Fork the repository and create a branch from `main`.
2. Make your change and keep each `.ts`, `.tsx` and `.rs` file under 800 lines.
3. Run `bun run check` and make sure it passes.
4. Open a pull request that describes what changed and why.

## License

VNexus is free software, licensed under the [GNU General Public License v3.0](LICENSE).

## Acknowledgements

- [LunaTranslator](https://github.com/HIllya51/LunaTranslator) by HIllya51 provides the text
  hook engine behind the in-game translator. VNexus downloads it from the official release and
  loads it unmodified.
- [Magpie](https://github.com/Blinue/Magpie) by Blinue provides window upscaling.
- [Locale Emulator](https://github.com/xupefei/Locale-Emulator) by xupefei runs games in a
  Japanese locale.
- [VNDB](https://vndb.org) provides visual novel metadata.
- [Seiya Saiga](https://seiya-saiga.com) hosts the walkthroughs shown in the reader.

See [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) for license details of the components
VNexus downloads.
