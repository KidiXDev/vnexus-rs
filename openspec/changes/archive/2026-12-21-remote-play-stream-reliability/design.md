# Design

## Context

See proposal.md for the symptoms and their causes. The relevant current state:

- Xenon (`G:\CODE-G\Rust\xenon`) captures one window with Windows.Graphics.Capture (WGC) in `win/capture.rs`. Each frame is cropped to the window's client area via `geometry::client_crop(bounds, area, ..)`, where `Source::bounds()` and `Source::area()` come from `win/window.rs`. The cropped frame is scaled on the GPU to the phone's size, then pushed into a `FrameSlot`.
- `FramePump` in `hub.rs` re-encodes the last frame once when a keyframe is requested and the screen is static. The async hardware encoder path in `win/encoder.rs` waits at most 20 ms for output after each input.
- When WGC reports the item closed, the pipeline records a failure (`win/mod.rs`) and the engine reports `failed`. `hub.streaming` stays true, so the phone is never sent `StreamActive(false)`.
- `server.rs` runs one thread per phone session. That thread does TLS writes for video and reads input, and calls `SessionInput::inject` inline. `inject.rs` sends Move and button events with `SendInput`, using absolute virtual-desktop coordinates of the game's client area.
- VNexus attaches once per session: `RemotePlay::on_session_started` → `magpie::wait_for_window` → `attach`. `host.rs` receives `{"event":"state"}` lines from the sidecar, including `state: "failed"`, but only forwards them to the UI.
- pixelift is built on Magpie.Core. Magpie's scaling window has class `Window_Magpie_967EB565-6F73-4E94-AE53-00CC42592A22` and carries the window properties `Magpie.SrcHWND`, `Magpie.SrcLeft/Top/Right/Bottom` and `Magpie.DestLeft/Top/Right/Bottom`. Upstream Magpie refreshes these on every window move so other programs can poll them.
- Magpie's cursor logic (upstream `CursorManager.cpp`) polls `GetCursorPos` once per rendered frame:
  - When the cursor is over the scaled image and not captured, Magpie maps it to the source (`ScalingToSrc`), moves the real cursor there, and starts capture. It also sets `WS_EX_TRANSPARENT` on the scaling window.
  - While captured, Magpie reads the real cursor position as a source coordinate.

## Goals / Non-Goals

**Goals:**
- Fix each cause at the layer that owns it. Static-picture flush and click timing go in Xenon, because they apply to every client. Re-finding the game window goes in VNexus, because only VNexus knows the game's processes.
- Treat Magpie as a capture and input source inside Xenon, driven only by Magpie's public window properties, with no change to pixelift's C API.

**Non-Goals:**
- DXGI Desktop Duplication for true exclusive fullscreen (see proposal).
- Hiding Magpie's drawn cursor from the stream.
- A setting to turn Magpie following off. It is always on, and the attach option exists so VNexus controls it.
- Any Android change.

## Decisions

### 1. Flush the pipelines with a short repeat burst after each keyframe

After `FramePump` emits a keyframe, it keeps returning the latest frame on a static screen for a few more ticks: about 4 frames at the stream's frame interval, as P-frames. Each extra input pushes the held IDR out of the encoder, and each extra frame does the same for a phone decoder that holds one frame back. Static P-frames are nearly empty, so the cost is negligible.

Alternatives considered:
- Drain the encoder with `MFT_MESSAGE_COMMAND_DRAIN` after a keyframe. This only fixes the encoder side, it is awkward on async MFTs, and it doesn't help the phone decoder.
- Raise the 20 ms output wait. That adds latency to every frame and still doesn't help the decoder.
- A permanent idle refresh (for example 2 fps). This wastes bandwidth all the time for a problem that only exists right after a keyframe.

### 2. Report lost capture in Xenon, recover in VNexus

**Xenon:** when the pipeline fails, the engine detaches the stream itself. It clears the input target, stops the pipeline and calls `hub.set_streaming(false)`, which sends `StreamActive(false)`. The state becomes `listening` again with `failure` kept in `lastError`. The phone then shows Waiting for a Game, and a later `attach` sends `StreamActive(true)`, the format and a keyframe, as it does today.

**VNexus:** while a game is hosted, a watcher thread (one per hosted game, ended on session stop) checks every ~1 s:
- If `main_window_for(session pids)` returned the same window on two ticks in a row and it differs from the attached HWND, re-attach.
- If Xenon's `info` has no `target` (a failed capture was reaped), re-attach to the settled main window as soon as there is one.

Because Xenon reaps a failed capture itself, `info` already says whether video still runs, so `host.rs` needs no change.

Alternative considered: have Xenon look for a new window by process ID. Xenon would need to learn the game's process tree (launcher children), which VNexus already tracks.

### 3. Inject input on a per-session worker thread with click timing

`SessionInput` sends input events over a channel to a dedicated input thread, which owns the `TrackedInput` and `InputSink`. The session thread never blocks, so video is unaffected. The worker enforces two delays:
- Before a button-down, if the last event wasn't a move to that point at least ~16 ms ago, it moves there and waits ~16 ms.
- A button-up waits until the button has been down at least ~50 ms.

Events stay in order because the worker processes the channel sequentially. The worker also checks the target generation, so held buttons and keys are still released when the target changes.

Alternative considered: delay Down and Up on the phone. TCP and TLS can bunch messages back together, the session loop would still inject them back to back, and other clients would keep the bug.

### 4. A Magpie-following source in Xenon

The attach config gains `followMagpie: bool`, default false. VNexus sends true. `Source` gains a variant for "game window, scaled by Magpie" that is resolved on demand:
- **Finding the scaling window:** `FindWindowExW` by Magpie's class name, accepting the one whose `Magpie.SrcHWND` equals the game HWND. Read the eight rectangle properties with `GetPropW`.
- **Capture:** WGC `CreateForWindow(scaling window)`. `bounds()` is the scaling window's frame bounds and `area()` is the Dest rect. The existing `client_crop` and the GPU scaler then produce the cropped, downscaled picture with no new image code. "Resolution never exceeds the source" follows from `fit_size` against the Dest size.
- **Switching:** the capture thread's existing 500 ms source check also compares "is the game currently scaled by Magpie" with the active source. On a change it restarts capture with the other source in the same pipeline. Format change, `VideoFormat` and keyframe go through the existing path, so the phone stays connected. WGC `Closed` on the scaling window means Magpie stopped: fall back to the game window instead of failing.
- **Capture fallback:** if WGC on the scaling window fails to start or delivers no frame within ~1 s, stay on the game window for the rest of that Magpie session and log it once.

### 5. Map taps through Magpie's cursor state

The phone's normalized point `(x, y)` refers to the streamed picture. When streaming the scaled image, that picture is Dest, which shows exactly the Src region. When the game window is streamed while Magpie scales it (the fallback), the picture is the game's client area. In both cases the target game point is `S = Src.origin + (x, y) * Src.size`, and the matching scaled point is `D = Dest.origin + (x, y) * Dest.size`.

Before each pointer event while Magpie scales the game, the input worker reads Magpie's state:
- **Captured** (scaling window has `WS_EX_TRANSPARENT` and the real cursor lies inside Src): move to `S`. Magpie reads it as a source coordinate.
- **Not captured:** move to `D`, then wait up to ~50 ms, polling every frame, until the cursor sits at `S`, which happens once Magpie has captured it. If the wait times out, move to `S` directly.

Button down and up then follow decision 3. Without Magpie, behavior is today's client-area mapping.

Alternatives considered:
- Always move to `S`. This is wrong on the first tap after the cursor left the picture, because Magpie reads `S` as a scaled point and remaps it.
- Always move to `D`. While captured, Magpie reads `D` as a source point, which misplaces the tap or drops capture.
- PostMessage input. Games that read `GetCursorPos` or use hover break.
- Running the effect in Xenon. That would reimplement Magpie.

## Risks / Trade-offs

- [pixelift excludes the scaling window from capture (`SetWindowDisplayAffinity` is imported by the DLL)] → Task 1 tests this first. If it is excluded, add an option to pixelift that keeps the window capturable (pixelift is the project owner's), or ship with the game-window fallback only.
- [The Magpie property rectangles may not be in the coordinate space Xenon expects] → Xenon is per-monitor DPI aware v2, like VNexus. Verify on a monitor at 150% scaling, and convert with `PhysicalToLogicalPointForPerMonitorDPI` if needed.
- [Magpie draws its own cursor into the upscaled image] → The phone sees a cursor at the last tap. Accepted. Revisit only if users object.
- [The capture-state heuristic could misjudge while the PC user also moves the mouse] → Simultaneous local and phone input is not supported today either. The worker re-reads the state for every event.
- [Taps on the very edge of Src may be treated by Magpie as resize-border hits and drop capture] → Clamp `S` one pixel inside Src.
- [The repeat burst adds a few frames per keyframe] → About 4 small P-frames per keyframe request, which is negligible.
- [Re-attach loops on a game that keeps recreating windows] → The stability window (`WINDOW_STABLE`) and the 1 s tick bound the rate. Each attach is cheap.
- [`StreamConfig` uses `deny_unknown_fields`, so a new VNexus sending `followMagpie` to an old `xenon-host.exe` fails] → The binaries ship together under `src-tauri/xenon/`. Update both in the same change.

## Migration Plan

Ship the Xenon binaries and VNexus together. No config migration and no protocol change. Rollback means restoring the previous `src-tauri/xenon/` binaries and VNexus build together.
