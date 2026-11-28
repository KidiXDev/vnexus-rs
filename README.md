

<div align="center">

<img src="src-tauri/icons/128x128.png" alt="VNexus logo" width="96" height="96" />

# VNexus

**A fast, local-first visual novel library and launcher for Windows, with a built-in in-game translator.**

[![License: GPL v3](https://img.shields.io/badge/license-GPL--3.0-blue.svg)](LICENSE)
![Platform: Windows](https://img.shields.io/badge/platform-Windows%2010%20%7C%2011-0078d4.svg)
[![Built with Tauri](https://img.shields.io/badge/built%20with-Tauri%202-24c8db.svg)](https://tauri.app)

[Website](https://vnexus.logiclab.id/) · [Download](https://github.com/KidiXDev/vnexus-rs/releases/latest)

</div>

---

VNexus keeps your visual novel collection in one place. It tracks how long you play, pulls
metadata from [VNDB](https://vndb.org), and can translate games while you play them. Your
library stays on your own machine: there is no account, no cloud sync and no telemetry.

https://github.com/user-attachments/assets/16cf59d2-10d2-43c8-bd7b-04a2c2212065

## Screenshots

![Library view](assets/library.png)

![Game detail view](assets/detail.png)

![Character browser](assets/character.png)

![Statistics dashboard](assets/statistic.png)

## Features

### Library
- Fast, virtualized library that stays smooth with thousands of games, in grid or list view
- Search, filter and sort by title, playtime, last played and more
- Cover art from VNDB or your own images, stored and resized locally
- Favorites, custom tags and per-game launch arguments

### Playtime and statistics
- Accurate playtime tracking that follows the whole process tree, including games started
  through launchers
- Statistics page with daily activity, play streaks, top games and tags, and session records
- Discord Rich Presence for the game you are playing

### VNDB integration
- Link games to VNDB to fill in title, developer, description, release date and cover
- Browse screenshots and characters, with content filters for explicit and violent material
  and spoiler levels

### Launching
- Launch games in a Japanese locale with [Locale Emulator](https://github.com/xupefei/Locale-Emulator),
  downloaded on first use
- Find and read [Seiya Saiga](https://seiya-saiga.com) walkthroughs in the app, translate them,
  and check off choices as you play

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
- Saved API keys are stored locally and encrypted with Windows DPAPI

### Data portability
- Export and import your whole library as a `.vnxpkg` package

## Installation

Download and run the `*_x64-setup.exe` installer from the
[latest release](https://github.com/KidiXDev/vnexus-rs/releases/latest).

VNexus requires 64-bit Windows 10 or 11 and the Microsoft Edge WebView2 runtime.
To set up in-game translation, open **Translator** and select **Install Components**.
VNexus downloads and verifies the LunaTranslator hook engine and Magpie. If an existing
installation needs attention, the same page offers **Update Components** or **Reinstall Components**.

## Building from source

### Prerequisites

- Windows 10 or 11
- [Rust](https://rustup.rs) stable with `rustfmt` and Clippy
- [Bun](https://bun.sh)
- [Node.js](https://nodejs.org) 22.22.2 or newer in the 22.x series, as used by CI
- The [Tauri prerequisites for Windows](https://tauri.app/start/prerequisites/): Microsoft
  C++ Build Tools and WebView2

### Development

```bash
git clone https://github.com/KidiXDev/vnexus-rs.git
cd vnexus-rs
bun install --frozen-lockfile
bun run tauri dev
```

`bun run dev` starts only the frontend in a browser, without the Rust backend.

### Production build

```bash
bun run tauri build
```

The NSIS installer is written to `src-tauri/target/release/bundle/nsis/`.

### Windows updates

By default, VNexus checks for new stable releases at startup. You can also check from **Settings → About VNexus**.
Choose **Install and Restart** to download the signed installer and apply the update. If you have a
build that predates in-app updating, install the first signed release from GitHub.

For tagged releases, generate a Tauri signing key with `bun run tauri signer generate -w <private-key-path>`.
Store the public key contents as the GitHub Actions variable `TAURI_UPDATER_PUBLIC_KEY`, and the private
key contents and its password as the Actions secrets `TAURI_SIGNING_PRIVATE_KEY` and
`TAURI_SIGNING_PRIVATE_KEY_PASSWORD`. Keep a secure backup of the signing key. Installed copies use the
same public key to verify future installers. Local builds can still be built without signing.

### Checks

Run the project checks before opening a pull request.

```bash
bun run check
```

It runs TypeScript checks, oxlint, Knip, jscpd, the 800-line source file limit, Vitest, Rust formatting
checks, Clippy, Rust tests, and a frontend production build. The [Windows CI workflow](.github/workflows/ci.yml)
runs these checks on pushes to `main` and `dev` and on pull requests targeting either branch.

Run `bun run knip` to check the desktop app on its own. Dependency and import issues can fail
the check. Unused files, exports, and types are reported as warnings outside the shadcn components.

Run `bun run lint:tailwind` for canonical Tailwind class and theme-scale suggestions.
`bun run lint` also reports these as warnings, including in the shadcn components.

Run `bun run jscpd` for a duplication report on the desktop app's TypeScript and Rust source.
Duplicate blocks are reported in CI without failing the build.

## Tech stack

| Layer | Technologies |
| --- | --- |
| Desktop shell | [Tauri 2](https://tauri.app) |
| Frontend | React 19, TypeScript, Vite, Tailwind CSS 4, shadcn/ui on Base UI, TanStack Query and Virtual, Zustand |
| Backend | Rust, SQLite (rusqlite with FTS5 search), reqwest, Win32 APIs |
| Tooling | Bun, oxlint, oxfmt, Vitest, Clippy |

## Where your data lives

| Data | Location |
| --- | --- |
| Library database, covers, translator components | `%LOCALAPPDATA%\com.kidixdev.vnexus.tauri` |
| Settings and encrypted API keys | `%APPDATA%\com.kidixdev.vnexus.tauri` |

Uninstalling VNexus never touches your installed games.

## Contributing

Contributions are welcome. Please open an issue first for larger changes so the approach can
be discussed.

1. Fork the repository and create a branch from your intended pull request base.
2. Keep TypeScript and Rust source files under `src` and `src-tauri/src` at 800 lines or fewer.
3. Run `bun run check` and make sure it passes.
4. Open a pull request that describes what changed and why.

## License

VNexus is free software, licensed under the [GNU General Public License v3.0](LICENSE).

## Acknowledgements

- [LunaTranslator](https://github.com/HIllya51/LunaTranslator) by HIllya51 provides the text
  hook engine behind the in-game translator.
- [Magpie](https://github.com/Blinue/Magpie) by Blinue provides window upscaling.
- [Locale Emulator](https://github.com/xupefei/Locale-Emulator) by xupefei runs games in a
  Japanese locale.
- [VNDB](https://vndb.org) provides visual novel metadata.
- [Seiya Saiga](https://seiya-saiga.com) hosts the walkthroughs.

