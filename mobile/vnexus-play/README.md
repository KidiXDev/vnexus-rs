# VNexus Play

Android client for VNexus Remote Play. It finds PCs running VNexus on the local network, pairs with a PIN and streams the running game with touch and keyboard input, using the [Xenon](https://github.com/KidiXDev/xenon) wire protocol (version 2).

Kotlin, Jetpack Compose with Material 3, minSdk 29.

## Install

Download `VNexus-Play-<version>.apk` from the [VNexus releases](https://github.com/KidiXDev/vnexus-rs/releases) and open it on your Android device. The APK is published alongside the Windows installer.

VNexus Play checks GitHub for a newer release on launch (switch it off in the ⋮ menu), downloads the APK with progress and hands it to Android's installer through `PackageInstaller` (`data/AppUpdater.kt`). Updates only install over an APK signed with the same key.

## Build

```powershell
.\gradlew assembleDebug
.\gradlew testDebugUnitTest
```

`LiveEngineTest` runs only against a live `xenon-host`. With `XENON_PIN` set it pairs by PIN (`XENON_HOST`, default `127.0.0.1`, and `XENON_PORT`, default `48010`) and checks that a keyframe arrives. With `XENON_INVITE` set to a `vnexusplay://pair` link it pairs from that link, after checking that a wrong fingerprint is refused.

## Layout

```
app/src/main/kotlin/com/kidixdev/vnexusplay/
  xenon/       wire protocol, TLS client, SPAKE2 pairing (plain JVM, no Android APIs)
  data/        discovery, paired PCs, device identity (Android Keystore)
  stream/      session, H.264 decoder, PCM audio, key mapping
  ui/          theme, navigation and one package per screen
```

## Protocol notes

- TLS 1.3 with a client certificate. The key lives in the Android Keystore, and the certificate's SHA-256 is the device fingerprint the PC stores.
- A PC that skips pairing is accepted only if its certificate fingerprint was saved after an earlier pairing.
- Pairing is SPAKE2 over Ed25519 (compatible with the Rust `spake2` 0.4 crate), bound to both certificate fingerprints. `PairingTest` checks it against vectors produced by the Rust crate.
- Discovery broadcasts `XENON-DISCOVER` to UDP port 48011. Networks that block broadcast need Add by Address or a QR code.

## QR pairing

VNexus's Pair Device dialog shows a QR code for this link:

```
vnexusplay://pair?h=<ip>&p=<port>&fp=<engine fingerprint, 64 hex>&pin=<digits>&n=<url-encoded PC name>
```

Scan QR Code on the PCs screen uses the Google code scanner (Google Play services, no camera permission). The system camera app can open the link too, through the `vnexusplay://pair` intent filter on `MainActivity`. The phone checks the PC's certificate fingerprint against `fp` right after the TLS handshake and closes the connection before sending anything when they differ, so a wrong PC never uses up a PIN attempt. The PIN from the link answers the pairing prompt.

## Stream settings

The phone speaks Xenon protocol 3 and falls back to protocol 2 for PCs that reject it, remembered until the app restarts. Settings and the connection test appear only when the PC negotiates them.

Stream Settings (the tune button in the stream controls or on a paired PC card) holds resolution, frame rate, bitrate and adaptive bitrate per PC, keyed by the PC's certificate fingerprint. Fit Screen sends the phone's own screen size as the size limit, Native sends none, and a zero frame rate or bitrate keeps the PC's setting. Changes apply to the running stream without reconnecting.

The connection test in that sheet sends ten pings, then asks the PC for 6 MiB of filler with `Probe`. Throughput is counted from the first `ProbeData` chunk to `ProbeDone`, latency and jitter come from `Pong`, and the Wi-Fi band and link speed from `WifiInfo`. The recommendation (`recommend` in `stream/ConnectionTest.kt`) uses half the throughput as the bitrate (3 to 40 Mbps), lowers frame rate to 30 before lowering resolution, and keeps adaptive bitrate on.

`LiveEngineTest.pairsFromQrInvite` also checks against a live host that 720p settings arrive as a 1280x720 stream and that a probe returns the requested bytes.

## Couch mode

With a PC whose VNexus negotiates Xenon's app channel (feature bit 4), the phone stays connected with no game running and shows the PC's library instead of Waiting for a Game. `stream/AppClient.kt` sends JSON requests (`library.list`, `game.get`, `game.cover`, `session.current`, `session.launch`, `session.stop`, `walkthrough.find`, `walkthrough.page`, `walkthrough.translate`, `translator.history`, `translator.action`, `magpie.toggle`, `screenshot.take`), reassembles chunked replies and turns `{"error":…}` into `AppCallException`. Events (`game-session`, `translator-line`, `translator-result`, `exclusive-fullscreen`) arrive as a flow.

- The connection lives in `StreamViewModel`, so the library, game page and stream share it. `StreamScreen` shows the library (`ui/companion/`) until video is wanted: after Play, Resume, or a `game-session` start, and only while the PC reports `StreamActive(1)`. `StreamActive(0)` returns to the library on the same connection. Back from the stream goes to the library and leaves the game running.
- `session.current` also reports `exclusiveFullscreen`, and the `exclusive-fullscreen` event tells the phone to ask again. The stream shows a warning (`ui/stream/FullscreenWarning.kt`) when it is set and no frame has been decoded for about 3 seconds, because Xenon can't capture a game in exclusive fullscreen.
- Covers are fetched once per content key into `cacheDir/covers/` (`data/CoverCache.kt`).
- The stream's panel button opens a drawer beside the video with Walkthrough, Translation and Controls. The video keeps its aspect ratio in the remaining space, and touch maps to the picture as before.
- The camera button in the stream controls asks the PC to take a screenshot. The picture is saved on the PC and the result is shown as a toast. For a game launched through Steam, Steam takes the screenshot and keeps it in its own library.
- Walkthroughs render natively from VNexus's parsed page (`WalkthroughModel.kt`). Choice ticks are numbered across the page like the desktop reader and stored per page URL in SharedPreferences.
- `LiveEngineTest.companionOverAppChannel` checks the app channel against a listening `xenon-host` that a script answers: a request round trip, `StreamActive` and a keyframe on attach, a 300 KB reply in chunks, `StreamActive(0)` on detach without disconnecting, and an unsupported request.

## Text, controller and stats

- **Touch**: a tap clicks, one finger drags, a two-finger tap right-clicks and two fingers scroll, one wheel event per notch (`stream/TouchGesture.kt`, a pure state machine). A drag starts at least 100 ms after the finger lands, so a late second finger scrolls instead of clicking. A touch that Android takes over never clicks. A faint ring follows a held finger, and each click leaves one small water ripple where it was sent (`ui/stream/TouchFeedback.kt`).
- **Text**: with a PC that supports text input (feature bit 8), the keyboard runs as a text editor and committed text, including IME compositions, goes out as `Text` (`0x0E`, at most 256 characters per message, longer pastes are split). Enter, Backspace and arrows stay keys. Older PCs keep the per-key path, so only characters with a virtual key arrive.
- **Input drawer**: the controller button in the stream controls opens a drawer beside the video (`ui/stream/InputDrawer.kt`) with Hold Ctrl, common keys, Magpie Upscale and the controller layout. Only one of the input drawer, the walkthrough drawer and the PC keyboard is open at a time, and Back closes it.
- **PC keyboard**: PC Keyboard in the input drawer opens a full keyboard under the video (`ui/stream/VirtualKeyboard.kt`), which shrinks so nothing is covered. Keys stay down while touched, Ctrl and Shift switch on and off with a tap, and Fn swaps the number row for F1 to F12. Hiding it or losing the connection releases Ctrl and Shift. It has no Alt or Windows key because the PC refuses system keys by default.
- **Controller**: gamepad and joystick events go to `stream/Gamepad.kt`, a pure state machine. The left stick moves a cursor in picture coordinates (dead zone 0.15, one picture width per second at full tilt, sent at most every 16 ms). By default A clicks, B right-clicks, X is Space, Y is Enter, RB holds Ctrl, LB scrolls up, the D-pad (keys or hat axes) sends arrows and Start sends Escape. The Controller tab of the input drawer changes the cursor speed and what each button does, including LT, RT, the stick presses and Select: a key, a mouse button, scrolling, a screenshot or nothing (`stream/GamepadPrefs.kt`). The layout applies to every PC and is kept in the `stream_ui` preferences. The cursor fades after 3 s, and a disconnected controller releases everything it held.
- **Stats**: the stats button in the stream controls shows resolution, decoded fps, received video bitrate, round-trip time, jitter and keyframe requests, refreshed every second (`stream/StreamStats.kt`). The choice is kept in the `stream_ui` preferences.
