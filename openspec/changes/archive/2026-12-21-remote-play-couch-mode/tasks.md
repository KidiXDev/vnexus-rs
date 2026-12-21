# Tasks

## 1. Xenon listen, attach, detach

- [x] 1.1 Split `StreamConfig` into listen-time and attach-time fields, keeping `start` JSON compatible, and verify `config.rs` tests for both shapes
- [x] 1.2 Add `listen`, `attach` and `detach` to `Engine` and the stdio API, keeping the server and discovery alive across detach, and verify `end_to_end.rs` tests with the simulated backend: connect while listening, attach, detach and attach again on one connection
- [x] 1.3 Move the input target into a shared slot that `attach` sets and `detach` clears, drop input with no target, and verify a test that a pointer sent while detached reaches no input sink
- [x] 1.4 Send `StreamActive` on attach and detach to `APP_CHANNEL` clients, and `Bye` to other clients when nothing is attached, and verify tests for a v2 client while idle and on detach

## 2. Xenon app channel

- [x] 2.1 Add `AppRequest`, `AppReply`, `AppEvent` and `StreamActive` with the `APP_CHANNEL` feature bit to `protocol.rs`, and verify encode and decode tests
- [x] 2.2 Relay `AppRequest` to stdout as `{"event":"app"}` with the client fingerprint, cap in-flight requests at 16 with a busy reply, and accept `appReply` and `appEvent` commands, and verify `end_to_end.rs` plus `xenon-host/tests/sidecar.rs` cover a round trip, the busy reply and a late reply being dropped
- [x] 2.3 Chunk app replies at 64 KiB in a queue the writer serves only when no media frame is waiting, and verify a test that a 1 MiB reply interleaves with video frames
- [x] 2.4 Document lifecycle commands and the app channel in Xenon `docs/protocol.md` and `docs/integration.md`, build release binaries, copy them into `src-tauri/xenon/`, and verify `bun run check` passes

## 3. VNexus host lifecycle

- [x] 3.1 Rework `RemotePlay` to `listen` on startup and on enable, `attach` on session start and `detach` on stop, and remove `Hosting::Pairing` and `PAIRING_MONITOR`, and verify the existing `remote_play.rs` tests are updated and pass
- [x] 3.2 Split the stdin writer into its own lock for fire-and-forget `appReply` and `appEvent`, and dispatch app events from the reader thread onto the async runtime, and verify a unit test that a request handler calling `host_game` completes while the reader thread is running
- [x] 3.3 Allow listening on every Windows network profile while Remote Play is enabled, retaining Xenon's peer address, authentication and pairing checks
- [x] 3.4 Show the listening status and address on all supported profiles, and verify the ready state in `SettingsPage.test.tsx`

## 4. VNexus companion dispatcher

- [x] 4.1 Create `remote_play/companion.rs` with the typed `Request` enum and error replies, and verify a unit test that an unknown method yields an error without side effects
- [x] 4.2 Implement `library.list`, `game.get`, `game.cover` and `session.current` with the slim reply shapes and `coverKey`, and verify unit tests against a temporary database and asset store
- [x] 4.3 Implement `session.launch` and `session.stop` through `SessionManager`, and verify a launch from the dispatcher emits the same `game-session` events as the desktop command
- [x] 4.4 Implement `walkthrough.find` (honoring the game's `walkthrough_url`) and `walkthrough.page`, and verify unit tests for the override and for a rejected non-Seiya Saiga URL
- [x] 4.5 Implement `translator.history` and the four allowed `translator.action` values, and verify a test that any other action is rejected
- [x] 4.6 Forward `game-session`, `translator-line` and `translator-result` as `appEvent` while a phone is connected, and verify with a unit test of the forwarding filter
- [x] 4.7 Update the Remote Play section in `CLAUDE.md` to describe listen, attach, detach, the app channel and the dispatcher

## 5. Phone connection and app client

- [x] 5.1 Add the app channel messages to `Wire.kt` and an `AppClient` with ids, chunk reassembly and timeouts, and verify JVM unit tests for multi-chunk replies and the busy error
- [x] 5.2 Move the session into an `AppContainer`-owned `PcConnection` that outlives screens and exposes stream state and app events, and verify the existing streaming flow still works against a v2 host

## 6. Phone library and game screens

- [x] 6.1 Add the Library screen with search, sort, paging and the disk cover cache, and verify on a device with a large library that scrolling loads pages without duplicates and covers are not refetched on revisit
- [x] 6.2 Add the Game screen with Play, Stop Game (with confirmation), the launch progress state and launch errors, and verify launching a normal and a Steam game from the phone
- [x] 6.3 Navigate to the stream on `StreamActive(1)`, back to the library on `StreamActive(0)`, and offer Resume when a game is already running, and verify by quitting a game from its own menu

## 7. Phone drawer

- [x] 7.1 Add the stream drawer layout beside the video in landscape, keeping input mapped to the letterboxed picture, and verify taps land correctly with the drawer open
- [x] 7.2 Render `WalkthroughPage` natively with choice ticks stored per page URL, and verify against a real Seiya Saiga page that structure, colors and ticks survive reopening
- [x] 7.3 Add the Translation tab (history, then live lines and results) and the Controls tab, and verify with the translator attached to a game that lines appear on the phone and the overlay toggle works
- [x] 7.4 Document couch mode in `mobile/vnexus-play/README.md`

## 8. Integration

- [x] 8.1 From the couch: connect with no game running, launch a game, open the walkthrough and translation mid-game, stop the game, and launch another, all on one connection. Confirm an old phone build still sees Waiting for a Game and streams.

## Verification notes

- Emulator smoke test confirmed that a paired phone opens the companion library while the bundled Xenon host is idle, using fixture replies for `library.list` and `session.current`. Xenon workspace tests covered the host attach/detach lifecycle and legacy protocol behavior.
- Manual coverage waived by request for normal and Steam game launches, game-menu exit and Resume, reopening a real Seiya Saiga walkthrough, live translator and overlay controls, and the full couch session with an older Android build.
