# Product

<!-- impeccable:product-schema 1 -->

## Platform

web (marketing site in `website/`); the product itself is a Windows desktop app (Tauri 2).

## Users

Windows visual novel readers. Two audiences weigh equally: collectors who keep large local libraries and want them organized, tracked, and fast; and readers of untranslated Japanese releases who want to read them live with a translation overlay instead of alt-tabbing.

## Product Purpose

VNexus is a free, open-source (GPL-3.0), local-first visual novel library and launcher. It replaces a stack of scattered tools (folders of shortcuts, spreadsheets for playtime, separate hook and translation apps, locale switchers) with one desktop app. Success on the website: a visitor understands what VNexus does within seconds and downloads the installer from GitHub Releases.

## Positioning

One app that both keeps the collection (VNDB-linked library, process-tree playtime tracking) and reads it (LunaTranslator hook plus streaming Google or OpenAI-compatible translation overlay, Locale Emulator launch, Seiya Saiga walkthroughs), entirely local with no account or telemetry.

## Operating Context

Windows 10/11 desktop, WebView2. Games are launched from VNexus, often via Locale Emulator. The translator overlay floats over a running game window. Data lives in `%LOCALAPPDATA%` / `%APPDATA%`; libraries move between PCs as `.vnxpkg` archives.

## Capabilities and Constraints

Virtualized grid/list library with FTS5 trigram search, tags, favorites. VNDB metadata, screenshots, characters with spoiler and content filters. Playtime via Win32 job objects and descendant snapshots, idle detection, statistics, Discord Rich Presence. In-game translator: LunaTranslator hook (~66 MB on-demand download), Google or OpenAI-compatible providers side by side, VNDB name glossary, overlay with click-through and hotkeys, Magpie upscaling, DPAPI-encrypted keys. Distribution: NSIS installer on GitHub Releases, or build from source with Rust and Bun.

## Brand Commitments

Name "VNexus" and the app icon (`website/public/images/icon.png`). The website keeps the app's identity: deep navy ground, the app's blue primary, and Inter, so the site matches the screenshots (confirmed by the user, 2026-11-28). The site is dark only (user decision, 2026-11-28). Copy is short and direct, with no em dashes and no semicolons.

## Evidence on Hand

Real app screenshots: `website/public/images/{library,detail,character,statistic}.webp`, and VNexus Play in `website/og/play-{library,detail,stream}.webp`. No testimonials, user counts, download numbers, benchmarks, or press exist; do not invent them. Translator demo dialogue is illustrative sample text, not a real game's script.

## Product Principles

- Local-first and private: nothing leaves the machine unless the user configures a translation provider.
- Show the real app: screenshots and working demos over claims.
- One app for the whole reading ritual: find, launch, read, track.
- Respect the reader: spoiler controls, honest playtime, no accounts.
