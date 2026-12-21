# Tasks

## 1. Xenon text input

- [x] 1.1 Add the `Text` message and the `TEXT_INPUT` feature bit to `protocol.rs`, with filtering of control characters and the 256-character limit in `input.rs`, and verify unit tests for filtering, truncation and the keyboard-disabled drop
- [x] 1.2 Inject text with `KEYEVENTF_UNICODE` in SendInput mode and `WM_CHAR` in PostMessage mode in `win/inject.rs`, and verify by typing Japanese text into Notepad and into a VN name field through a test client
- [x] 1.3 Document `Text` in Xenon `docs/protocol.md`, build release binaries, copy them into `src-tauri/xenon/`, and verify `bun run check` passes

## 2. Phone text input

- [x] 2.1 Add `Text` to `Wire.kt`, and verify a round-trip unit test including multi-byte characters
- [x] 2.2 Send committed IME text from `StreamSurfaceView`'s input connection when the feature was negotiated, falling back to per-key input otherwise, and verify on a device with Gboard Japanese that a composed name arrives intact

## 3. Phone controller

- [x] 3.1 Implement the controller map and cursor movement as a pure state machine (stick to cursor, buttons to messages), and verify JVM unit tests for the dead zone, edge clamping, RB hold and release on disconnect
- [x] 3.2 Wire gamepad key and motion events in the stream screen, draw the fading cursor inside the picture rect, and verify with a Bluetooth controller in a VN that A advances, B opens the menu, RB skips and LB scrolls the backlog

## 4. Phone stats overlay

- [x] 4.1 Add `StreamStats` counters with a 1 s snapshot, and verify a unit test of the fps and bitrate math over a fake clock
- [x] 4.2 Add the overlay and its toggle in the stream controls with the setting remembered, and verify on a device that values update and the toggle persists across streams
- [x] 4.3 Document text input, controller defaults and stats in `mobile/vnexus-play/README.md`

## 5. Integration

- [x] 5.1 Play a VN from the phone with a controller only, enter a Japanese name with the IME, and watch stats while changing bitrate. Confirm a phone against a host without `TEXT_INPUT` still types ASCII by key.

## Verification notes

- Xenon's Win32 edit-control test confirmed Unicode delivery through `WM_CHAR`. Android unit tests passed for controller mapping, wire text and stream statistics.
- Manual coverage waived by request for Notepad and VN text entry, a physical Bluetooth controller, Japanese IME input and in-game stats, and ASCII fallback against an older host.
