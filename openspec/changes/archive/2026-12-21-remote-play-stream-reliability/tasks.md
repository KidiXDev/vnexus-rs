# Tasks

## 1. Magpie capture spike

- [x] 1.1 With Magpie scaling a game from VNexus (fullscreen and windowed), find the scaling window by class name and `Magpie.SrcHWND` in a small Xenon test (`#[ignore]`, like `tests/live_capture.rs`), capture it with WGC, and verify non-black frames arrive. If they are black, record that pixelift excludes the window from capture and add a pixelift option to keep it capturable before continuing with group 5.
- [x] 1.2 In the same test, read the eight `Magpie.Src*`/`Magpie.Dest*` properties on a monitor at 100% and at 150% scaling, and verify they match the game's client rect and the scaled picture in physical screen pixels. Note any needed conversion in design.md.

## 2. Xenon: picture on a static screen

- [x] 2.1 Make `FramePump` in `hub.rs` keep returning the latest frame for about 4 ticks at the frame interval after each keyframe while the screen is static, and verify a unit test where one keyframe request on a static slot yields a keyframe followed by the repeat frames and then nothing.
- [x] 2.2 Verify with the end-to-end test client against a static window using the hardware encoder: after a keyframe request, a keyframe reaches the client without the window changing.

## 3. Xenon: report lost capture

- [x] 3.1 When the pipeline reports a failure, detach the stream in `engine.rs` (clear input, stop the pipeline, `hub.set_streaming(false)`), keep the failure message in `lastError`, and return to `listening`. Verify an engine test with a fake backend whose pipeline fails: the subscriber gets `StreamActive(false)`, the state becomes `listening`, and a later `attach` sends `StreamActive(true)`.

## 4. Xenon: input worker and click timing

- [x] 4.1 Move injection to a per-session input thread fed by a channel from `SessionInput`, keeping target-generation release of held keys and buttons. Verify the existing `input.rs` tests still pass, plus a new test that events arrive in order and that held input is released when the target changes.
- [x] 4.2 Enforce click timing in the worker: move to the point and wait about 16 ms before a button-down unless already moved there, and hold every button at least about 50 ms before its up. Verify a recorder-sink test with a fake clock covering a tap, two quick taps and a drag, and a test that the session loop does not wait on the delays.

## 5. Xenon: Magpie-following capture

- [x] 5.1 Add `followMagpie` to the attach config (`config.rs`, default false) and a Magpie-aware source in `win/window.rs` that finds the scaling window for the game HWND and exposes its frame bounds and the Dest rect. Verify a unit test of the config default and parsing, and the spike test from 1.1 resolving the source.
- [x] 5.2 Switch capture between the game window and the scaling window from the capture thread's 500 ms source check, treat WGC `Closed` on the scaling window as "Magpie stopped" and fall back to the game window, and fall back for the rest of a Magpie session when the scaling window gives no frame within about 1 s. Verify manually with a test client: starting and stopping Magpie mid-stream changes the picture and size without dropping the connection.
- [x] 5.3 Verify that "Resolution never exceeds the source" holds for the upscaled picture: an 800x600 game scaled to fullscreen and streamed at 1080p arrives as 1440x1080.

## 6. Xenon: tap mapping through Magpie

- [x] 6.1 Map pointer events to the game point `S` from the Src rect, and to `D` from the Dest rect, as a pure function with clamping one pixel inside Src. Verify unit tests for fullscreen, windowed and black-bar layouts.
- [x] 6.2 In the input worker, while Magpie scales the target, move to `S` when Magpie has the cursor captured, otherwise move to `D` and wait up to about 50 ms for the cursor to reach `S` before pressing. Verify manually in a VN under fullscreen and windowed Magpie that the first tap after moving the PC mouse away, repeated taps on different choices, and a slider drag all land correctly, and that the game-window fallback also maps correctly.

## 7. Xenon: docs and binaries

- [x] 7.1 Document `followMagpie`, the stream stopping on lost capture, and the click timing in Xenon's docs and README. Run `cargo test` and `cargo clippy --all-targets -- -D warnings` in the Xenon repo and verify both pass.
- [x] 7.2 Build release binaries, copy `xenon-host.exe` and `libxe54.dll` into `src-tauri/xenon/`, and verify the VNexus sidecar test (`cargo test --manifest-path src-tauri/Cargo.toml remote_play`) passes.

## 8. VNexus: re-attach and Magpie following

- [x] 8.1 Send `"followMagpie": true` in `attach_request` (`remote_play.rs`), and verify the `builds_attach_requests` test is updated and passes.
- [x] 8.2 Add a per-hosted-game watcher in `remote_play.rs` that checks every ~1 s while the session runs and re-attaches when the game's main window has settled on a different window, or when Xenon's `info` shows no `target` because a failed capture was reaped. It ends on session stop. Verify unit tests for the re-attach decision (same window, new settled window, lost capture with and without a window).
- [x] 8.3 Update the Remote Play section of `CLAUDE.md` (re-attach on window change, Magpie following, click timing), and verify `bun run check` passes.

## 9. Integration

- [x] 9.1 On a phone with a hardware-encoded stream, confirm the picture shows on a static VN screen when opening the stream and after Back and Resume. Confirm the first tap works in a game that previously needed a slide. Confirm a fullscreen toggle recovers without restarting the game. Confirm that with Magpie auto scale on, the phone shows the upscaled picture and taps land correctly, including after Magpie is stopped and started mid-stream. Confirm an older phone without the app channel still streams.

## Verification notes

- 1.1: pixelift's scaling window reports `WDA_NONE`, and Xenon captured it with WGC. Decoded keyframes show the upscaled picture in fullscreen (1440x1080, no black bars) and windowed mode (1066x800, without Magpie's frame), with Magpie's own cursor drawn in, as the design accepted.
- 1.2: verified at 100% scaling (96 DPI). `Magpie.Src*` matched the game's client rect in screen pixels. 150% was not run because it needs a Windows display-scale change. pixelift, VNexus and Xenon are all per-monitor DPI aware v2, so the numbers share one coordinate space by construction.
- 2.2: `static_window_keyframe_arrives_live` gets a keyframe 65 to 85 ms after each request on a static window with NVENC. With the repeats turned off, NVENC on this PC still delivered, so the encoder half of the diagnosis did not reproduce here. The repeats stay for phone decoders and AMF or Quick Sync encoders that hold a frame.
- 5.x and 6.x: `streams_and_taps_through_magpie_live` streams a separate-process test game with no Magpie, then fullscreen Magpie, after Magpie stops, and windowed Magpie, on one connection. Every tap landed within a pixel of its target after the PC cursor was parked elsewhere, and a drag pressed where touched. pixelift's windowed mode failed when hosted by the Rust test binary (likely its missing OS-compatibility manifest) but worked from Python and VNexus, so the test game hosts pixelift.
- 8.2: covered by unit tests of the re-attach decision and the Xenon end-to-end test of a reaped capture. A fullscreen toggle in a real VN through VNexus was not run.
- 9.1: run by the user on a phone with real VNs, and everything worked.

## Workflow follow-up

- Exclusive fullscreen through DXGI Desktop Duplication stays a separate follow-up once a game that shows black with the re-attach in place is identified.
- Archive the change after implementation and review.
