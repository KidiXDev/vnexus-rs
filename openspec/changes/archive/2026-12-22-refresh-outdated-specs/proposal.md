# Proposal

## Why

Several specs describe behavior the app no longer has. Steam games now start through Steam and use Steam's artwork, and VNexus Play gained features after its specs were last synced. The phone also has a new PC keyboard, a remappable controller and an input drawer that no spec mentions.

## What Changes

- Phone input: an on-screen PC keyboard, a controller layout and cursor speed the user can change, and an input drawer beside the video in place of the long keys menu.
- Specs for phone features that already exist: marking favorites, VNDB details, walkthrough translation, the Magpie switch and the exclusive fullscreen warning.
- Specs for how Steam games start now: through Steam, or directly with Launch in Japanese.
- Specs for Steam artwork as the preferred cover of Steam games.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `remote-play-input`: PC keyboard, controller remapping and key taps that games notice.
- `remote-play-companion`: favorites, VNDB details, walkthrough translation, Magpie, the exclusive fullscreen warning and the panels beside the stream.
- `game-launch`: Steam games start through Steam unless Launch in Japanese is on.
- `steam-library-import`: covers come from Steam first and VNDB second.

## Impact

- Android: `stream/Gamepad.kt`, `stream/GamepadPrefs.kt`, `stream/VirtualKeys.kt` and `ui/stream/` (`InputDrawer.kt`, `VirtualKeyboard.kt`, `StreamControls.kt`, `StreamScreen.kt`, `StreamSurfaceView.kt`).
- PC and Xenon: no code changes. The other specs catch up with code that has already shipped.
