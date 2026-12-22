<div align="center">

<img src="src-tauri/icons/128x128.png" alt="VNexus logo" width="96" height="96" />

# VNexus

**A fast visual novel library and launcher for Windows, with a built-in in-game translator and streaming to your phone.**

[![License: GPL v3](https://img.shields.io/badge/license-GPL--3.0-blue.svg)](LICENSE)
![Platform: Windows](https://img.shields.io/badge/platform-Windows%2010%20%7C%2011-0078d4.svg)

[Website](https://vnexus.logiclab.id/) · [Download](https://github.com/KidiXDev/vnexus-rs/releases/latest)

</div>

---

VNexus keeps your visual novel collection in one place. It tracks how long you play, fills in
game details from [VNDB](https://vndb.org), can translate games while you play them, and can stream
them to your Android phone.
Everything stays on your own computer: there is no account, no cloud sync and no telemetry.

https://github.com/user-attachments/assets/16cf59d2-10d2-43c8-bd7b-04a2c2212065

## Screenshots

![Library view](assets/library.png)

![Game detail view](assets/detail.png)

![Character browser](assets/character.png)

![Statistics dashboard](assets/statistic.png)

## Features

### Your library
- Stays smooth even with thousands of games, in grid or list view
- Import your installed visual novels from Steam in one go, already linked to VNDB
- Search, filter and sort by title, playtime, last played and more
- Cover art from VNDB or your own images
- Favorites, hidden games, custom tags and per-game launch options

### Play on your phone

![VNexus Play on Android: the library, a game page and a streamed game](assets/vnexus-play.webp)

- **VNexus Play**, the Android app, streams games from your PC over your local network
- Browse your library, start a game and pick it up from the couch
- Play with touch, a game controller you can remap, or an on-screen PC keyboard
- Read walkthroughs and live translations beside the video
- Pair with a QR code or PIN, and only paired phones can connect

### Playtime and statistics
- Accurate playtime tracking, even for games started through a launcher
- Optional idle detection, so time away from the keyboard isn't counted
- Statistics with daily activity, play streaks, top games and tags, and session records
- Shows the game you're playing on Discord

### Game details from VNDB
- Link a game to VNDB to fill in its title, developer, description, release date and cover (Steam games use their Steam artwork)
- Browse screenshots and characters, with filters for explicit content, violence and spoilers

### Playing
- Launch games in a Japanese locale with one click (uses [Locale Emulator](https://github.com/xupefei/Locale-Emulator),
  downloaded on first use)
- Take screenshots of only the game with a shortcut, without the overlay or window borders
  (for games not launched through Steam, which has its own)
- Steam games start through Steam, so its overlay keeps working
- Find and read [Seiya Saiga](https://seiya-saiga.com) walkthroughs inside the app, translate
  them, and tick off choices as you play

### In-game translator
- Reads text straight from running games
- Translates with Google Translate or any OpenAI-compatible service (OpenAI, DeepSeek,
  OpenRouter, Gemini, Ollama or your own), and can show several translations side by side
- Text cleanup, replacement rules and a name dictionary that can import character names from VNDB
- A floating overlay that follows the game window, with auto hide, click-through, custom fonts
  and text effects
- Separate settings per game for languages, translation services and dictionaries
- Global hotkeys and one-click window upscaling with [Magpie](https://github.com/Blinue/Magpie),
  built in through [Pixelift](https://github.com/KidiXDev/pixelift)
- API keys are stored encrypted on your computer

### Backup
- Export your whole library to a single `.vnxpkg` file and import it on another computer

## Installation

1. Download the `*_x64-setup.exe` installer from the
   [latest release](https://github.com/KidiXDev/vnexus-rs/releases/latest).
2. Run it and follow the steps.

VNexus needs 64-bit Windows 10 or 11. The Microsoft Edge WebView2 runtime is already included
in Windows 11 and most Windows 10 installs.

### Setting up the translator

Open **Translator** and select **Install Components**. VNexus downloads the text hook engine for
you. If something goes wrong later, the same page offers **Update Components** or
**Reinstall Components**.

### Setting up VNexus Play

1. Download `VNexus-Play-<version>.apk` from the
   [latest release](https://github.com/KidiXDev/vnexus-rs/releases/latest) and open it on your
   phone. It needs Android 10 or newer.
2. In VNexus, open **Settings → Remote Play** and turn it on.
3. Select **Pair Device** and scan the QR code with VNexus Play, or type the PIN.

Your phone and PC need to be on the same local network. Games in exclusive fullscreen can't be
streamed, so use windowed or borderless mode.

## Updates

VNexus checks for new releases when it starts. You can also check from
**Settings → About VNexus**, then choose **Install and Restart**. If your copy is older than
in-app updates, install the latest release from GitHub once by hand.

## Your data

| What | Where |
| --- | --- |
| Library, covers and translator components | `%LOCALAPPDATA%\com.kidixdev.vnexus.tauri` |
| Settings and encrypted API keys | `%APPDATA%\com.kidixdev.vnexus.tauri` |
| Screenshots | `Pictures\VNexus` |

Uninstalling VNexus never touches your installed games.

## Contributing

Want to build VNexus yourself or help out? See [CONTRIBUTING.md](CONTRIBUTING.md).

## License

VNexus is free software, licensed under the [GNU General Public License v3.0](LICENSE).

## Acknowledgements

- [LunaTranslator](https://github.com/HIllya51/LunaTranslator) by HIllya51 provides the text
  hook engine behind the in-game translator.
- [Magpie](https://github.com/Blinue/Magpie) by Blinue provides window upscaling, loaded through
  [Pixelift](https://github.com/KidiXDev/pixelift).
- [OBS Studio](https://github.com/obsproject/obs-studio) provides the game capture hook behind
  screenshots.
- [Xenon](https://github.com/KidiXDev/xenon) streams games to VNexus Play.
- [Locale Emulator](https://github.com/xupefei/Locale-Emulator) by xupefei runs games in a
  Japanese locale.
- [VNDB](https://vndb.org) provides visual novel metadata.
- [Seiya Saiga](https://seiya-saiga.com) hosts the walkthroughs.
