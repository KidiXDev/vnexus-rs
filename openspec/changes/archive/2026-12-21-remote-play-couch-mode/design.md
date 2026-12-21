# Design

## Context

Xenon's `Engine::start` creates the capture pipeline, the TLS server and discovery together, and `stop` tears all three down (`engine.rs`). The phone can only talk to Xenon: video, audio, input and pings. `remote_play.rs` spawns `xenon-host` lazily. It starts a stream on each `game-session` start, and to pair with no game running it streams monitor 0 (`Hosting::Pairing`). `Host::request` holds the `Inner` mutex while it waits up to 15 s for the reply, and the reply is delivered by the stdout reader thread.

On the VNexus side, every capability the phone needs already sits behind a service: `Library::list` / `get` (keyset cursors), `SessionManager::launch` / `stop`, `WalkthroughFinder::find` / `page`, translator `history`, `run_action`, and the `translator-line` / `translator-result` / `game-session` events. Covers are stored as `covers/<game id>/<digest>-320.webp`, so the digest is already a content key.

This change depends on the protocol 3 feature negotiation from `remote-play-stream-settings`. Xenon work happens in the Xenon repository and reaches VNexus as rebuilt binaries.

## Goals / Non-Goals

**Goals:**
- One long-lived connection per phone that video attaches to and detaches from.
- Xenon remains a generic engine: it relays app JSON and never interprets it.
- Reuse VNexus services. No business logic duplicated on the phone.

**Non-Goals:**
- Syncing walkthrough ticks between desktop and phone. Desktop ticks live in localStorage, and moving them to the backend is a separate decision.
- Editing games, settings or translator configuration from the phone.
- Wake-on-LAN. VNexus must be running (tray autostart covers this).
- Per-device permissions. Any paired phone is fully trusted within the allow-list.

## Decisions

### Xenon lifecycle: listen, attach, detach

```
 (none) --listen--> LISTENING --attach{hwnd|monitor}--> STREAMING
   ^                   |  ^                                |
   +------stop---------+  +-------------detach-------------+
```

- `listen {config}` starts the server and discovery with the `Hub` but no pipeline.
- `attach {hwnd|monitor}` starts a pipeline on the existing `Hub` and swaps in the input target. `detach` stops the pipeline and clears the input target.
- `start` stays as `listen` + `attach`, and `stop` as `detach` + server shutdown, so other controllers keep working.
- `StreamConfig` splits into listen-time fields (bind, port, discovery, server name, keyboard policy) and attach-time fields (fps, bitrate, audio, input mode, hardware encoder).

The server's input path reads the target from a shared slot, and input with no target is dropped. When the stream stops while a connection is open, the engine sends `StreamActive(0)`, and when video starts it sends `StreamActive(1)` followed by `VideoFormat` and a keyframe.

A v2 client, or a v3 client without `APP_CHANNEL`, receives `Bye("waiting for a game")` right after `Welcome` while nothing is attached, and `Bye` on detach. That reproduces today's behavior, where the phone shows Waiting for a Game and retries every 3 s.

Restarting the server on every game was rejected: the phone would have to reconnect, and the library screen would disappear mid-session.

### App channel messages (feature bit `APP_CHANNEL = 4`)

| Type | Dir | Payload |
|---|---|---|
| `0x0D` AppRequest | C→E | `u32 id`, rest = UTF-8 JSON (fits the 4 KiB client cap) |
| `0x8E` AppReply | E→C | `u32 id`, `u8 flags` (bit 0 = more chunks follow), rest = chunk of UTF-8 JSON |
| `0x8F` AppEvent | E→C | rest = UTF-8 JSON |
| `0x90` StreamActive | E→C | `u8 active` |

The stdio side:
- `{"event":"app","request":7,"client":"<fp>","body":{...}}` from the engine
- `{"cmd":"appReply","request":7,"body":{...}}` and `{"cmd":"appEvent","body":{...}}` from VNexus

The field is `request`, not `id`, because the sidecar already uses `id` to match each command to its response.

Xenon caps relayed requests at 16 in flight per connection, and answers the 17th itself with `{"error":"busy"}`. It drops replies whose id is not in flight (late, or for a phone that left).

### Media-first writing

The server's writer loop serves the hub's media channel first. App replies are split into 64 KiB chunks in a separate queue, and the writer sends one chunk only when no media frame is waiting. Video never waits behind more than one chunk (about 5 ms at 100 Mbps). Sending a reply in one piece was rejected: a 500 KB walkthrough page would stall frames.

### VNexus: always listening

`RemotePlay` sends `listen` when Remote Play is enabled at startup, and when the setting turns on. It sends `attach` on each `game-session` start (after `wait_for_window`, as today) and `detach` on stop. `Hosting::Pairing` and `PAIRING_MONITOR` go away, because `startPairing` works while only listening.

The listener runs on Windows Public, Private and Domain profiles while Remote Play is enabled. Windows Firewall controls inbound reachability. Xenon applies its local-address policy to discovery and TCP, and permits Remote Play only after device authentication. New devices need a time-limited pairing window opened on the PC.

### VNexus: avoiding the deadlock

App events arrive on the stdout reader thread. They are handed to `tauri::async_runtime::spawn` immediately and never handled inline. Replies and events go out through a separate `Arc<Mutex<ChildStdin>>` writer that does not take `Inner` and does not wait for an acknowledgment (`appReply` and `appEvent` are fire-and-forget). `Host::request` keeps using `Inner` for lifecycle commands only. Without this split, a phone's `session.launch` that ends in `host_game` would wait on `Inner` while `Inner`'s holder waits for the reader thread.

### VNexus: dispatcher

New module `src-tauri/src/remote_play/companion.rs`. It holds a typed `enum Request` (serde, `tag = "method"`), so an unknown method fails to deserialize and becomes an error reply. That makes the allow-list the type itself.

| Method | Service | Reply |
|---|---|---|
| `library.list {search, sort, direction, cursor}` | `Library::list` | slim items: id, title, coverKey, running, playtimeSecs, lastPlayedAt, nextCursor |
| `game.get {id}` | `Library::get` | title, developer, description, playtime, missing, steam, walkthroughUrl |
| `game.cover {id}` | `AssetStore` 320 variant | `{key, webpBase64}` |
| `session.current` | `SessionManager::list` | running game ids |
| `session.launch {id}` / `session.stop {id}` | `SessionManager` | ok or `AppError` |
| `walkthrough.find {gameId}` | game `walkthrough_url` or `WalkthroughFinder::find` | `Walkthrough` or null |
| `walkthrough.page {url}` | `WalkthroughFinder::page` (validates the host) | `WalkthroughPage` |
| `translator.history` | translator history | lines |
| `translator.action {action}` | `run_action` for `ToggleTranslator`, `TogglePause`, `Retranslate`, `ToggleOverlay` only | ok |

Errors are sent as `{"error":{"code","message"}}` from `AppError`, so the phone shows the same messages the desktop does. `coverKey` is the digest from the cover file name.

Forwarded events, sent as `appEvent`: `game-session` (started, stopped, error, with the game id), `translator-line`, `translator-result`. VNexus subscribes with `app.listen` in `RemotePlay::new` and forwards only while a phone is connected (`status.client` present).

### Phone: one connection, several screens

`StreamSession` moves out of `StreamViewModel` into a `PcConnection` owned by `AppContainer` and keyed by engine fingerprint. It holds the socket, the decoder and audio, an `AppClient` (id allocation, chunk reassembly, `suspend fun call(method, params)`) and a `SharedFlow` of app events. Screens observe it:

```
 PCs --connect--> Library <--> Game --Play--> (Launching) --StreamActive(1)--> Stream
                     ^                                                        |
                     +-------------------StreamActive(0)----------------------+
```

The stream screen's drawer has three tabs. Walkthrough renders `WalkthroughPage` spans with Compose `Text` and `AnnotatedString`, and ticks are stored in DataStore keyed by page URL. Translation shows the history, then live lines. Controls holds the translator actions and Stop Game. In landscape the drawer sits beside the video, and the video letterboxes into the remaining space. Pointer coordinates already go through the letterbox mapping, so input stays correct.

Covers are cached on disk under `cacheDir/covers/<coverKey>.webp`.

## Risks / Trade-offs

- [The port is open whenever VNexus runs, not only during play] → Local peer addresses, paired certificates, time-limited pairing and bounded handshakes.
- [Base64 covers inflate replies by a third] → Only the 320 px variant (tens of KB) is sent, and only once per key, with no video flowing in the library.
- [A launch takes up to 120 s for Steam games] → The phone shows Launching until `StreamActive(1)` or a `game-session` error. The request itself returns as soon as the launch call returns.
- [`library.list` reply size for big pages] → The phone asks for 48 items per page, and the slim item shape keeps each reply small.
- [Splitting `StreamConfig` changes Xenon's command API] → `start` keeps its old shape, and the split only adds `listen` and `attach`.

## Migration Plan

1. Ship Xenon with `listen` / `attach` / `detach` and the app channel. `start` / `stop` stay compatible.
2. Ship VNexus using `listen` / `attach`. Old phones see Waiting for a Game as today.
3. Ship the phone update. Against an older VNexus it negotiates no `APP_CHANNEL` and keeps the stream-only flow.

Rollback: an older VNexus build uses `start` / `stop` and keeps working with the new Xenon.

## Implementation notes

- `StreamConfig` stays one type. `attach` lays its `config` over the listen config and rejects listen-time fields, which gives the same split without a second struct.
- A phone that connects while a game already streams gets `StreamActive(1)` right after `Welcome`.
- Input follows the target every session loop iteration, so held keys and buttons are released as soon as the game ends, not on the next input.
- Phone requests carry their parameters next to `method` (`{"method":"game.get","id":"…"}`). Replies are `{"result":…}` or `{"error":{"code","message"}}`.
- The phone keeps the connection in `StreamViewModel` (scoped to the PC route) rather than an `AppContainer`-owned `PcConnection`. Library, game page and stream are states of one route, so the connection already outlives each of them without global state.
- Ticks are stored in SharedPreferences rather than DataStore, which the app doesn't otherwise use.
- Xenon had a crash that predates this change: the pipeline's threads were the last members of COM's multithreaded apartment, so stopping capture tore it down under WGC's workers and the host died about a second later. VNexus hid it by respawning the host on the next game. Since the host now outlives games, the engine pins the apartment with `CoIncrementMTAUsage`.
