# Proposal

## Why

VNexus Play is a screen mirror that only works while a game is already running on the PC: the PC is unreachable otherwise, and the phone can only show video and send input. To play from the couch you still have to walk to the PC to pick and start a game. Translator users can't read translations on the phone, because the translator overlay is a separate window that window capture leaves out. Opening the walkthrough means going back to the desktop too.

## What Changes

- With Remote Play enabled, the PC accepts paired phones whenever VNexus is running, not only during a game. A connected phone stays connected when a game starts or ends. Video starts and stops on the same connection.
- Pairing no longer streams monitor 0 just to bring the server up.
- The PC accepts authenticated local phones on all Windows network profiles, subject to firewall policy.
- Xenon gets a generic app channel (request, chunked reply, event) that tunnels JSON between the phone and the controlling app over the existing paired TLS connection. Xenon itself stays app-agnostic.
- VNexus answers an allow-listed set of phone requests: browse and search the library with covers, open a game, launch and stop games, find and read a game's walkthrough, read translator history, and run a few translator actions.
- VNexus forwards game session events and translator lines and results to the phone.
- VNexus Play gets a Library screen, a Game screen, and a drawer on the stream screen with Walkthrough, Translation and Controls tabs. It returns to the library when the game ends.
- A phone or PC without the app channel keeps today's behavior.

## Capabilities

### New Capabilities

- `remote-play-host-lifecycle`: when the PC accepts phones, how a connection survives games starting and ending, pairing without a stream, and the local connection rules.
- `remote-play-companion`: what a paired phone can do beyond video and input: library browsing, launching and stopping games, walkthroughs, translated text and in-game controls.

### Modified Capabilities

None. Launching from the phone goes through the same launch path that `game-launch` already specifies.

## Impact

- Xenon (separate repository): `listen` / `attach` / `detach` commands, a server that outlives the capture pipeline, the `APP_CHANNEL` feature bit, `AppRequest` / `AppReply` / `AppEvent` / `StreamActive` messages, a bounded relay of app requests over stdio, and media-first write scheduling. Rebuilt binaries under `src-tauri/xenon/`.
- VNexus backend: `remote_play.rs` lifecycle rewrite (always listening, no pairing monitor), new `remote_play/companion.rs` dispatcher and event forwarding. Uses the existing `Library`, `SessionManager`, `WalkthroughFinder`, translator and `AssetStore` services.
- Frontend: Remote Play status shows the listening or connected state and LAN address.
- Android: a connection that outlives screens, new Library, Game and drawer UI, an app channel client in `xenon/`.
- Depends on the protocol 3 feature negotiation from `remote-play-stream-settings`.
