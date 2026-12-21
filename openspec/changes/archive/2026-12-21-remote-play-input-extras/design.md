# Design

## Context

The phone maps Android `KeyEvent`s to Windows virtual-key codes (`stream/VirtualKeys.kt`) and sends `Key` and `KeyCombo` messages. Xenon checks every key against an allow-list and injects it through `SendInput` or `PostMessage` (`win/inject.rs`), clamping pointer input to the target. Composed IME text never reaches `onKeyDown` as keys, so it is lost. `StreamSession` sends a `Ping` every 2 s and ignores the `Pong`. The RTT and jitter measurement is added by `remote-play-stream-settings`, and this change reuses it. Xenon work happens in the Xenon repository.

## Goals / Non-Goals

**Goals:**
- Unicode text input that can't be used to send shortcuts.
- Controller play that needs no setup for typical VN engines.
- Stats computed on the phone from data it already receives.

**Non-Goals:**
- Remapping controller buttons. The defaults ship first, and a remapping screen can follow if engines differ enough to need it.
- XInput controller emulation on the PC (a virtual gamepad driver). VNs rarely need it, and it would need a driver install.
- Engine-side stats such as the encoder name or encode time.

## Decisions

### Text message (feature bit `TEXT_INPUT = 8`)

`0x0E Text`: `str text`. The engine drops it unless `allowKeyboard` is on, removes characters below U+0020 and U+007F, and truncates to 256 characters. Injection:

- SendInput mode: for each UTF-16 unit, a down and up `INPUT` with `KEYEVENTF_UNICODE` and `wScan` set to the unit, sent in one `SendInput` call. Windows delivers these as `VK_PACKET`, which can't combine with held modifiers into shortcuts.
- PostMessage mode: one `WM_CHAR` per UTF-16 unit to the target window.

Mapping kana to virtual keys was rejected: it depends on the PC's keyboard layout and IME state.

### Phone keyboard path

`StreamSurfaceView.onCreateInputConnection` returns a `BaseInputConnection` whose `commitText` sends `Text` when the feature was negotiated. Composing text stays on the phone until it is committed. Key events for Enter, Backspace, Tab and arrows keep going through `VirtualKeys`. Without the feature, `commitText` falls back to today's per-key path for characters that map to virtual keys.

### Controller mapping

Handled in the stream screen through `onGenericMotionEvent` (sticks and triggers) and `onKeyDown`/`onKeyUp` (buttons), for `InputDevice.SOURCE_GAMEPAD` and `SOURCE_JOYSTICK` devices.

| Control | Sends |
|---|---|
| Left stick | moves the cursor (dead zone 0.15, speed scales with deflection, about 1 picture width per second at full tilt) |
| A | left down and up at the cursor |
| B | right down and up at the cursor |
| X | Space |
| Y | Enter |
| RB (hold) | Ctrl down, Ctrl up on release |
| LB | Scroll up 120 at the cursor |
| D-pad | arrow keys |
| Start | Escape |

The cursor lives in normalized picture coordinates (0 to 1), clamped, and is sent as `Pointer(Move)` at most every 16 ms while it moves. It is drawn as a Compose overlay inside the letterboxed picture rect and fades after 3 s without movement. On controller disconnect (`InputManager.InputDeviceListener`), every held key and button is released.

A-to-Enter was rejected as the default because many VN menus need a click at a position, while a click anywhere also advances text.

### Stats

A `StreamStats` counter in `stream/` records decoded frames (from `VideoDecoder` output callbacks), received video bytes, keyframe requests and RTT samples. A once-per-second tick publishes a snapshot through a `StateFlow`. The overlay is a small monospace panel in a corner. The on/off state is stored in SharedPreferences.

## Risks / Trade-offs

- [Some engines ignore `VK_PACKET` or `WM_CHAR` in name fields] → Per-key input remains available through the keyboard's hardware keys. Test on KiriKiri, Ren'Py, NScripter and Unity VNs.
- [Default controller map doesn't fit every engine] → Remapping is the follow-up. The defaults cover the common click, menu, skip and backlog.
- [Elevated games block injected input] → Same as existing input. Xenon's docs already describe it.

## Implementation notes

- Text injection with postMessage is verified by an ignored unit test that posts Japanese text and an emoji (a surrogate pair) into a hidden Win32 edit window. SendInput mode types into the foreground window, so it still needs the manual check in task 1.2.
- A held A button maps to left down on press and left up on release (rather than a click on press) so the stick can drag. Controllers that report the D-pad as hat axes are turned into D-pad presses.
- The stats setting lives in its own `stream_ui` preferences file next to the per-PC `stream_prefs`.
