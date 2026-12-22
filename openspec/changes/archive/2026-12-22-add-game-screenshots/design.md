# Design

## Context

See proposal.md for the motivation. These facts shape the approach:

- `session.rs` starts a Steam game with `steam.exe -applaunch` unless Launch in Japanese is on. Only the first kind has Steam's overlay. (The main `game-launch` spec still says every Steam game's executable is started directly, which no longer matches the code. This change follows the code and does not touch that spec.)
- `translator/hotkeys.rs::apply` calls `unregister_all` and then registers only translator actions. It is called from three places: app setup, `reset_config` and `update_translator_config`.
- `game_window.rs` already finds a session's main window, the foreground window, a process's bitness and exclusive fullscreen.
- Xenon's `win/capture.rs` and `geometry.rs` hold working Windows Graphics Capture (WGC) and client-area crop code, by the same author and under the GPL.
- Third-party binaries are committed under `src-tauri/<name>/` and bundled next to `vnexus.exe` through `bundle.resources` (`pixelift/`, `xenon/`).
- OBS Studio's hook was read from the `master` branch on 2026-12-22, when 33.0.3 was the latest release. The hook version is 1.8.8. `libobs/obs.h` says "version 2 of the License, or (at your option) any later version".

## Goals / Non-Goals

**Goals:**

- Reuse OBS's hook binaries unchanged, with a small Rust client for their protocol.
- Always have a fallback, so a hook failure never means no attempt at a picture.

**Non-Goals:**

- Writing or building our own hook.
- Capturing Vulkan through the hook. OBS needs a Vulkan layer registered in the system for that, so Vulkan games use the fallback.
- Capturing games that run as administrator through the hook. That would need a UAC prompt in the middle of the game, so they use the fallback.
- A per-game off switch. Nothing is loaded until the user presses the shortcut in that game, so not pressing it is the switch.

## Decisions

### Use OBS's prebuilt hook

The files come from the official `OBS-Studio-33.0.3-Windows-x64.zip`: `graphics-hook32/64.dll`, `inject-helper32/64.exe` and `get-graphics-offsets32/64.exe`. They are committed under `src-tauri/obs-hook/` with the license and a `build-info.txt` that records the release, the archive's SHA-256 and the matching source link.

The hook covers Direct3D 8 to 12 and OpenGL in 32-bit and 64-bit games, and official binaries are less likely to be flagged by antivirus software than new ones.

Alternatives: writing our own hook means maintaining hooks for each API in two architectures. `hudhook` is made for drawing overlays and has no Direct3D 8 support. LunaHook only reads text, and its injector is part of an optional download.

### Hook client in `screenshot/hook.rs`

All named objects end with the game's process id. The steps for one frame are:

1. Create the mutex `CaptureHook_KeepAlive<pid>`. If it already exists, OBS is capturing this game, so close it and use the fallback. Signalling the shared events would break the OBS capture.
2. Try to open the event `CaptureHook_Restart<pid>`. If it is missing, run `inject-helper<bits>.exe "<dll>" 0 <pid>` without a console window and require exit code 0. The DLL creates its objects before the helper returns.
3. Map `CaptureHook_HookInfo<pid>` and write the offsets, `force_shmem = false`, `capture_overlay = false` and `frame_interval = 0`.
4. Reset the `CaptureHook_HookReady` event, so nothing is left from the previous screenshot. `CaptureHook_Stop` is left alone: a stop the hook has not handled yet makes it free the old capture and start again, which is what we want. Then signal `CaptureHook_Initialize` and `CaptureHook_Restart`.
5. Wait for `CaptureHook_HookReady`, then map `CaptureHook_Texture_<root window>_<map_id>`.
6. For a shared texture, open its handle with Direct3D 11 on the graphics card that accepts it and read it back. A black picture is accepted only after 500 ms, because the first copy may not be finished. For shared memory, wait until `last_tex` is 0 or 1, take the matching `CaptureHook_TextureMutex1/2`, copy the pixels and release the mutex.
7. Signal `CaptureHook_Stop` and close the keepalive mutex. This happens on every exit path, through a drop guard.

Steps 5 and 6 share a 3 second limit. The hook only runs when the game presents a frame, and some engines present only when something changes, so when no frame has arrived after 1 second, the wait loop asks the game window to repaint every 100 ms with `RedrawWindow`. It waits first because a repaint request can make a game that draws all the time flicker. The fallback does the same after 500 ms. The hook copies through a few staging buffers, so one screenshot needs several presents.

The hook chooses between a shared texture and shared memory, and the client reads both. The first plan was to always force shared memory, but a test with a Direct3D 9 window showed that the 33.0.3 hook then never copies a frame: `d3d9_capture` only runs when the shared texture handle is set. Direct3D 12 has no shared memory mode either. Shared memory is still used for Direct3D 8 and for OpenGL without NVIDIA's interop extension. OBS also uses a named pipe for the hook's log messages. The hook works without it, so we skip it.

`hook_info` is a `#[repr(C)]` struct with a compile-time check that it is 648 bytes, the same check OBS has. The client accepts hook major version 1 only.

The game's process can write to the shared memory, so its values are not trusted. Width, height, pitch, texture offsets and map size are checked against each other with checked arithmetic before any slice is made. A side longer than 16384 pixels is rejected.

BGRA, BGRX and RGBA 8-bit formats are converted, rows are flipped when `flip` is set, and alpha is always set to 255. Other formats use the fallback.

### Offsets are read once per run

`get-graphics-offsets<bits>.exe` prints the function offsets as an INI text. The result is kept in memory per architecture until VNexus exits. OBS caches it on disk with DLL version checks, which is not worth it for one short process per run.

### The hook runs from a versioned copy

A loaded DLL stays locked until the game exits. If the game loaded it from the install folder, the VNexus installer could not replace it. Before use, the hook DLL is copied to `app_local_data_dir/obs-hook/<hook version>/`, and the game loads that copy. A copy is replaced only when its SHA-256 differs from the bundled file. A new hook version gets a new folder, and old folders are removed at startup when they are not locked.

### Fallback in `screenshot/window.rs`

It captures the game's window (not Magpie's) with WGC, using Xenon's device setup and full-color CPU readback. It has the same client-area crop, without rounding to even sizes. It looks at frames for up to 1 second and keeps the first one that is not completely black.

It is skipped with a clear error when the game is minimized or in exclusive fullscreen, since WGC cannot capture either.

A black frame from the hook is accepted, because there it is what the game really drew. A black frame from the fallback is treated as a failed read, because the two cannot be told apart.

`PrintWindow` was the alternative. It is less code, but it can return black for games drawn on the GPU, and WGC is already proven in Xenon.

### Which games count

`Session` gets a private `through_steam` flag, set in `launch_reserved` in the same `match` that chooses the launch method, so the two cannot drift apart. `RunningGame` stays unchanged because it is also sent to the frontend and the phone. A new `SessionManager::screenshot_targets()` returns the running games without the flag, in start order.

The target is the game that owns the foreground window, or else the last one started.

### One owner for all shortcuts

`hotkeys::apply` changes to take only the `AppHandle`. It reads the config and `screenshot_targets()`, registers the translator actions, and then registers the screenshot shortcut if a target exists. Bindings map to `HotkeyAction::Translator(action)` or `HotkeyAction::Screenshot`. It is called from the existing three places, from `update_config` when the shortcut changes, and when a session starts or stops.

These calls can now overlap, so they are serialized by a lock of their own. Registration is carried out on the main thread, so that lock must not be waited for on the main thread once setup is done.

A failed translator registration is still reported through `Hotkeys::errors()`. A failed screenshot registration is sent as a `screenshot-failed` event.

### Default shortcut is `Shift+F11`

F12 is reserved for debuggers according to the `RegisterHotKey` documentation. Ctrl skips text in many visual novels, and Alt opens menus. Print Screen can be taken by the Snipping Tool.

### Setting is a string, empty means off

`AppConfig.screenshot_hotkey: String` has a serde default of `Shift+F11`. An empty string turns the feature off, so no separate switch is needed. `update_config` rejects an accelerator that does not parse or that a translator action already uses, with the field `screenshotHotkey`.

### Saving and feedback

The path is `picture_dir()/VNexus/<folder>/<YYYY-MM-DD HH-MM-SS>.png`, with ` (2)` and so on when the name is taken. Files are opened with `create_new` and removed if encoding fails. The folder name replaces `<>:"/\|?*` and control characters, trims trailing dots and spaces, avoids reserved device names such as `CON`, is cut to 100 characters, and falls back to the game id when nothing is left. Local time comes from `GetLocalTime`, because the `time` crate's local offset feature is not enabled.

The capture sound (`screenshot/capture-sfx.wav`, embedded in the exe) plays as soon as the shortcut is pressed, before the capture starts, so the player gets an answer at once. A failure then plays the standard Windows error sound with `MessageBeep`. Failures also emit `screenshot-failed`, which `App.tsx` shows as a toast.

An `AtomicBool` ignores presses while a screenshot is being taken. The work runs on a blocking thread.

## Risks / Trade-offs

- [The flickering games may use DirectDraw or GDI, which the hook does not cover] → The fallback tries several frames. Task 2.6 checks this on a real game before the shortcut and settings are built.
- [Antivirus software may flag the injection] → Use OBS's unmodified files and inject only on demand. When the injection fails, the fallback still runs.
- [A copy-protected game may crash when the DLL is loaded] → Nothing is loaded until the first screenshot. The screenshot shortcut can be cleared.
- [The hook could conflict with Locale Emulator or LunaHook in the same game] → Task 5.2 tests all three together.
- [Browser-based games draw in a separate process, so the hook may never see a frame] → The 3 second limit ends the wait and the fallback runs.
- [The first screenshot in a game is late, because the hook has to load] → The offset helpers take about a second, so they run in the background as soon as the screenshot shortcut is registered. They do not touch the game. Loading the hook itself still waits for the first screenshot. Later ones reuse the loaded hook. The picture shows the moment the frame is copied, not the moment of the key press.
- [A game that hangs on repaint requests] → `RedrawWindow` is called without `RDW_UPDATENOW`, so it only queues the repaint.
- [The OBS protocol is internal and could change] → The binaries are pinned and committed, and the major version is checked.
- [The error sound is silent when the user turned off Windows sounds] → Accepted. Failures still show in the VNexus window.

## Migration Plan

The new config field has a default, so existing config files load as before. Older VNexus versions ignore the field. There is no database change. To roll back, remove the module and the bundled files. Saved pictures stay where they are.

## Open Questions

- Do the rounded window corners of Windows 11 show up in fallback pictures of windowed games? Task 2.6 checks it. If they do, the fallback turns them off for the game window during the capture, inside the same module.
