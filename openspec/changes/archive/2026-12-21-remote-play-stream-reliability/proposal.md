# Proposal

## Why

Remote Play often shows a black screen on the phone. Sometimes Back and Resume brings the picture back, and sometimes only restarting the game helps. On some games a tap does nothing and the user has to slide a little to click. People who scale games with Magpie also want the phone to show the upscaled picture, with taps still landing in the right place.

Reading the code turned up three causes:
- On a static VN screen, Xenon re-encodes the last frame once per keyframe request. Hardware encoders, and many Android decoders, hold that single frame until the next one arrives, and on a static screen it never does.
- VNexus attaches the game window once. When a game recreates its window (fullscreen toggle, resolution change, splash or launcher to main window), capture fails silently: the phone is never told video stopped and nothing re-attaches.
- A tap arrives as Move, Down and Up within microseconds. Games that read mouse state once per frame never see the button down.

## What Changes

- On a static picture, Xenon keeps encoding the last frame for a short burst after every keyframe so encoder and decoder pipelines flush, and the phone shows the picture without needing the screen to change.
- When capture of the game window fails, Xenon tells the phone video stopped, and VNexus re-finds the game's main window and attaches it again while the game is still running. A different main window appearing during a session also triggers a re-attach.
- Xenon injects pointer input on its own thread per session and enforces click timing: the cursor moves first, the button goes down about one frame later, and it stays down for at least about 50 ms.
- When Magpie scales the streamed game, Xenon streams Magpie's upscaled image instead of the game window, cropped to the scaled picture, and switches between the two when Magpie starts or stops mid-stream. Taps are mapped back to the game through Magpie's published rectangles and cursor state, so they land where the user tapped on the phone.
- Exclusive fullscreen: games whose "fullscreen" recreates or resizes their window (most VN engines) are covered by the re-attach above. True exclusive fullscreen that bypasses desktop composition (needing DXGI Desktop Duplication) is out of scope and left for a follow-up once a game that needs it is identified.

## Capabilities

### New Capabilities

- `remote-play-magpie-scaling`: how a stream behaves while Magpie scales the streamed game: which picture the phone receives, how taps map back to the game, and what happens when Magpie starts or stops during a stream.

### Modified Capabilities

- `remote-play-host-lifecycle`: the picture appears on a static screen, the stream follows the game when its window is replaced, and lost capture is reported to the phone.
- `remote-play-input`: a tap registers as a click in games that read mouse state once per frame.
- `remote-play-stream-quality`: "Resolution never exceeds the source" now treats Magpie's upscaled image as the source while Magpie scales the game.

## Impact

- Xenon (separate repository, `G:\CODE-G\Rust\xenon`): `hub.rs` frame pump, `engine.rs` failure handling, a per-session input worker in `input.rs`/`server.rs`, a Magpie-following source in `win/window.rs`, `win/capture.rs` and `win/inject.rs`, and a new `followMagpie` attach option documented in Xenon's docs. Rebuilt binaries under `src-tauri/xenon/`.
- VNexus backend: `remote_play.rs` and `remote_play/host.rs` re-attach on capture failure or window change and pass `followMagpie`.
- Android: no change. The phone already handles video stopping, size changes and keyframe requests.
- No protocol change and no new settings. Older phones keep working.
- Depends on pixelift (Magpie.Core) keeping Magpie's scaling-window properties and not excluding the scaling window from screen capture. This is verified first, before the Magpie work.
