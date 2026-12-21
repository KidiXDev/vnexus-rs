# Proposal

## Why

Phone input today is touch plus a soft keyboard mapped key by key to Windows virtual-key codes. Japanese IME text and most non-ASCII characters can't be typed, so a VN that asks for the hero's name can't be finished from the phone. Many people play VNs on a controller, and the phone ignores controllers. When a stream stutters there are no numbers to see why: the phone receives `Pong` replies but never uses them.

## What Changes

- Text input: a new Xenon message carries composed Unicode text. The PC types it into the game as characters, so IME output (kana and kanji) and accented letters work. Keyboard policy still applies.
- Controller support on the phone with VN-friendly defaults: a cursor on the left stick, A to click, B to right-click, RB held to skip with Ctrl, LB for backlog scroll, the D-pad for arrows, Start for Escape, X for Space and Y for Enter.
- A stats overlay on the stream: resolution, decoded fps, received bitrate, round-trip latency, jitter and keyframe requests. It is toggled from the stream controls.
- Feature bit `TEXT_INPUT` in protocol 3. The phone falls back to per-key input on PCs without it.

## Capabilities

### New Capabilities

- `remote-play-input`: how text and controller input from the phone reach the game, and the limits that apply.
- `remote-play-stream-stats`: the live connection and stream statistics the phone shows during play.

### Modified Capabilities

None.

## Impact

- Xenon (separate repository): `Text` message, `TEXT_INPUT` feature bit, Unicode injection for SendInput and PostMessage modes. Rebuilt binaries under `src-tauri/xenon/`.
- VNexus backend: none beyond the updated binaries.
- Android: an IME commit path in `StreamSurfaceView`, controller handling and a cursor overlay in `ui/stream/`, and a stats overlay with counters in `stream/`.
- Depends on the protocol 3 negotiation from `remote-play-stream-settings`, and reuses its RTT and jitter measurement.
