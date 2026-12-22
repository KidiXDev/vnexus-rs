# Proposal

## Why

Games launched through Steam get Steam's screenshot key, which saves only the game's own picture. Every other game in VNexus has nothing like it, and general screenshot tools also catch the translator overlay, notifications and window borders. Window capture alone is not reliable enough, because some visual novel engines flicker black under it.

## What Changes

- Add a global screenshot shortcut that works while a game that was not launched through Steam is running. The default is `Shift+F11`. It can be changed or cleared in Settings, and clearing it turns the feature off.
- Capture the game's own rendered frame from inside the game, the way Steam does, so overlays, notifications, window borders, the mouse pointer and Magpie scaling are not in the picture.
- Fall back to capturing the game window when the game cannot be captured from inside, for example DirectDraw, GDI and Vulkan games. Black frames are skipped.
- Touch a game only when the user takes the first screenshot in it. Games that are never captured are never modified.
- Save each screenshot as a PNG in `Pictures\VNexus\<game title>\`.
- Play a capture sound when the shortcut is pressed and an error sound if the screenshot fails. A failure also shows its reason in the VNexus window.
- Add a Screenshots section to Settings with the shortcut and an Open Screenshots Folder button.
- Bundle the game capture hook from OBS Studio.
- Add a Screenshot button to the stream controls in VNexus Play. The picture is saved on the PC.

Out of scope: showing screenshots inside VNexus, importing Steam's screenshots, sending screenshots to the phone, video recording, and using the hook for Remote Play.

## Capabilities

### New Capabilities

- `game-screenshots`: Taking a picture of only the running game with a shortcut, which games it applies to, what is in the picture, where it is saved and how the result is reported.

### Modified Capabilities

- `remote-play-companion`: The phone can take a screenshot of the streamed game.

## Impact

- **Backend**: a new `screenshot` module with the hook client, the window capture fallback and file saving. `session.rs` records whether a session was launched through Steam. `translator/hotkeys.rs` also registers the screenshot shortcut. `app.rs`, `commands/settings.rs`, `commands/shell.rs` and `models/settings.rs` get the wiring.
- **Frontend**: `SettingsPage`, `App.tsx`, `api.ts` and `models.ts`. The shortcut input moves out of the translator's Shortcuts tab so both pages use it.
- **Mobile**: `StreamControls.kt` and `StreamScreen.kt` in VNexus Play, and a `screenshot.take` request in `remote_play/companion.rs`.
- **Dependencies**: more features on the existing `windows` crate and no new crates.
- **Bundle**: six OBS Studio binaries (32-bit and 64-bit hook DLL, injector and offset reader) with their license under `src-tauri/obs-hook/`. OBS Studio is GPL 2 or later, which is compatible with VNexus's GPL 3 or later.
- **Users**: antivirus software may flag loading a DLL into a game. Config files stay compatible because the new setting has a default.
