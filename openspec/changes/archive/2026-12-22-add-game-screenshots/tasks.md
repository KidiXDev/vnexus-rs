# Tasks

## 1. Bundle the OBS hook

- [x] 1.1 Ask the user before downloading `OBS-Studio-33.0.3-Windows-x64.zip` (about 236 MB, from the obsproject/obs-studio GitHub release). Check that its SHA-256 is `18a68c325adbda6f6082d5281021a8d1e35a6432842800618e8690b71925c107`, then copy `graphics-hook32/64.dll`, `inject-helper32/64.exe` and `get-graphics-offsets32/64.exe` to `src-tauri/obs-hook/`. Verify that all six files have a valid Authenticode signature, or record in `build-info.txt` which ones do not
- [x] 1.2 Add `licenses/LICENSE` (OBS's `COPYING`) and `licenses/build-info.txt` with the release, archive hash, hook version and source link. Verify that the hook version in the DLL's file properties matches the text
- [x] 1.3 Add the files to `bundle.resources` in `tauri.conf.json` and credit OBS Studio in `README.md` beside Pixelift. Verify that `cargo build` places the six files next to the dev executable

## 2. Capture a frame

- [x] 2.1 Add the needed `windows` crate features (memory mapping, GDI, Direct3D 11, DXGI, WinRT capture) and a `screenshot` module with a `Frame` type (width, height, RGBA pixels). Verify that `cargo clippy --all-targets -- -D warnings` passes
- [x] 2.2 Add the versioned copy of the hook files, including the cleanup of old versions at startup. Verify with unit tests for a missing copy, a matching copy that is left alone, a damaged copy that is replaced and an old version that is removed
- [x] 2.3 Add the offset reader with its INI parser and the `hook_info` struct with the 648 byte compile-time check. Verify with parser tests for good output, missing keys and garbage
- [x] 2.4 Add the pixel conversion (BGRA, BGRX, RGBA, flipped rows, padded pitch, alpha set to 255) and the bounds checks on shared memory values. Verify with unit tests, including offsets past the map size, a pitch smaller than the row, sizes that overflow and an unsupported format
- [x] 2.5 Add the hook client with the handshake from design.md, the 3 second limit, the repaint requests and the drop guard that stops the capture. Verify that an existing keepalive mutex makes it return without signalling any event, using a test that creates the mutex for its own process id
- [x] 2.6 Add the window capture fallback with the client-area crop and the black frame check, and `capture(target)` that tries the hook first. Verify with unit tests for the crop and the black check, then with an ignored test that saves a PNG for a process id given in an environment variable. Run it on the game that flickered black, a Direct3D 9 game and a game under Magpie, and record the results here. If the flickering game still fails, stop and discuss it with the user before group 3
- [x] 2.7 Describe the module, the bundled files and the versioned copy in `CLAUDE.md`. Verify that the text matches the code

## 3. Save and trigger

- [x] 3.1 Add folder name cleaning, local time file names and PNG saving. Verify with unit tests for forbidden characters, reserved names, trailing dots, long titles, an empty result, a name that is taken and no leftover file after a failed write
- [x] 3.2 Add `through_steam` to `Session` and `SessionManager::screenshot_targets()`. Verify with tests for a normal game, a Steam game and a Steam game with Launch in Japanese
- [x] 3.3 Add target selection (focused game, else the last one started) and the `take` function with the guard against overlapping presses, the sounds, the `screenshot-failed` event and the errors for minimized and exclusive fullscreen games. Verify the selection with unit tests
- [x] 3.4 Add `screenshot_hotkey` to `AppConfig` and `ConfigChanges` with validation. Verify with tests that an old config file loads with `Shift+F11`, an empty value is accepted, and an invalid or translator-owned shortcut is rejected with the field `screenshotHotkey`
- [x] 3.5 Change `hotkeys::apply` to handle both kinds of shortcut, serialize its calls and run it on config changes and on session start and stop. Verify with a unit test for which shortcuts are wanted with no game, a Steam game and a normal game, and by hand that changing a translator shortcut during a game keeps the screenshot shortcut working
- [x] 3.6 Update the hotkey, session and data location notes in `CLAUDE.md`. Verify that the text matches the code

## 4. Settings

- [x] 4.1 Add the `open_screenshots_folder` command in `commands/shell.rs`, register it in `app.rs` and add it to `api.ts`. Verify that the folder is created and opens when it does not exist
- [x] 4.2 Move `ShortcutInput` from the translator's `ShortcutsTab.tsx` to `src/components/ShortcutInput.tsx`. Verify that the translator page still sets and clears shortcuts and that `bun run typecheck` passes
- [x] 4.3 Add `screenshotHotkey` to `models.ts` and to the config fixtures in `frontend.test.tsx` and `SettingsPage.test.tsx`, and add a Screenshots section with the shortcut and the Open Screenshots Folder button to `SettingsPage`. Verify with tests for changing it, clearing it and showing a rejected shortcut
- [x] 4.4 Show `screenshot-failed` as a toast in `App.tsx`. Verify with a frontend test that emits the event
- [x] 4.5 Mention screenshots in the feature list of `README.md`. Verify that it says which games they work for

## 5. Integration checks

- [x] 5.1 Run `bun run check` and verify that it passes, including the 800-line limit
- [x] 5.2 In the full app, take screenshots of a windowed game, a borderless game, an exclusive fullscreen game, a game under Magpie, and a game with Launch in Japanese and the translator overlay on. Verify that each picture shows only the game and that the game keeps running
- [x] 5.3 With a game launched through Steam, verify that the shortcut does nothing in VNexus and that Steam's own key still works
- [x] 5.4 With OBS Game Capture attached to the game, verify that a screenshot is saved and the OBS picture keeps updating
- [x] 5.5 Ask the user to build an installer, then verify that installing over a running VNexus works while a captured game is still open

## 6. Phone button

- [x] 6.1 Add `screenshot.take` to the phone requests in `remote_play/companion.rs`, with its own error for a game launched through Steam. Verify with the request parser test
- [x] 6.2 Add a Screenshot button to the stream controls in VNexus Play that shows the result as a toast. Verify that `assembleDebug` and `testDebugUnitTest` pass
- [x] 6.3 On a phone, take a screenshot of a streamed game and of a game launched through Steam. Verify the saved picture and both messages
