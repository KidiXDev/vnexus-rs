# Design

## Context

Xenon's capture callback (`win/capture.rs`) copies the cropped client area into a staging texture at full size, maps it and converts BGRA to NV12 on the CPU (`color::bgra_to_nv12`). `encode_loop` (`win/mod.rs`) reopens the H.264 MFT whenever the frame size changes and sets bitrate, GOP and low latency once through `ICodecAPI`. `FramePump` caps the frame rate. `Hub::publish_video` uses a bounded channel per subscriber: when `try_send` returns `Full`, it marks the stream as waiting for a keyframe and requests one. The server rejects any `Hello` whose version is not exactly 2. The phone already sends its screen size in `Hello`, and the engine stores it in `ClientInfo`. Pings flow every 2 s, but the phone ignores `Pong`.

All Xenon work happens in the Xenon repository and reaches VNexus as rebuilt binaries under `src-tauri/xenon/`.

## Goals / Non-Goals

**Goals:**
- Apply settings live on the existing connection.
- Keep protocol 2 phones and PCs working.
- Fix the congestion spiral at its source in the hub.

**Non-Goals:**
- HEVC, AV1 or compressed audio.
- Host-side caps on what the phone may request. VNexus is single-user and the phone knows its own network.
- Multiple viewers.

## Decisions

### Protocol 3 negotiation

`Hello` v3 = v2 fields + `u32 features`. `Welcome` v3 = v2 fields + `u32 features` (the intersection). The engine accepts versions 2 and 3 and treats v2 as `features = 0`. The phone sends v3 first. On `Reject(UnsupportedVersion)` it opens a new connection with v2 and remembers that for the PC for this app run. Feature bits defined here: `STREAM_SETTINGS = 1`, `PROBE = 2`. Later changes add their own bits.

A strict version bump was rejected because the phone and VNexus update separately.

### New messages

| Type | Dir | Payload |
|---|---|---|
| `0x0B` StreamSettings | C→E | `u16 maxWidth`, `u16 maxHeight` (0 = native), `u8 fps` (0 = default), `u32 bitrateKbps` (0 = default), `u8 flags` (bit 0 adaptive) |
| `0x0C` Probe | C→E | `u32 bytes` |
| `0x8C` ProbeData | E→C | filler bytes, 64 KiB per message |
| `0x8D` ProbeDone | E→C | `u32 bytesSent`, `u64 engineMicros` |

Values are clamped to the existing `StreamConfig` validation bounds. Zero means "use the host's `start` config", which is how the VNexus Quality setting stays the default.

### GPU scaling and NV12 conversion

Replace the BGRA staging copy with an `ID3D11VideoProcessor` blit: source rect = client-area crop, destination = an NV12 texture at the target size, then copy that to an NV12 staging texture and read both planes. This removes `bgra_to_nv12` from the hot path and cuts the readback size at any resolution below native. The target size is computed per frame as the largest size within `maxWidth x maxHeight` that keeps the crop's aspect ratio, rounded down to even numbers, and never above the crop. Since `encode_loop` already reopens on size change and announces `VideoFormat`, resolution changes need no new encoder logic.

Keep `bgra_to_nv12` as a fallback for adapters where creating the video processor fails, at native size only, and log which path is active.

Scaling in the CPU conversion was rejected because it keeps the full-size readback, which is the main cost at 1440p and above.

### Live bitrate and fps

Settings live in one `Arc<Mutex<LiveSettings>>` shared by server, capture and encoder. `encode_loop` checks it before each frame. It applies a bitrate change with `ICodecAPI::SetValue(CODECAPI_AVEncCommonMeanBitRate)` and, if that call fails, reopens the encoder and forces a keyframe. It applies an fps change through `FramePump` and the MFT frame rate (reopen).

### Adaptive bitrate in the hub

On `TrySendError::Full`, the hub also signals congestion. The encoder lowers the effective bitrate to 75% (floor 1500 kbps). After 5 s with no congestion it raises it by 10% each 5 s, up to the chosen bitrate. With the adaptive flag off, only the existing keyframe skip happens. The engine logs the effective bitrate in `info` as `bitrateKbps` for later stats.

### Probe

Probe is allowed only when the `PROBE` feature was negotiated. The server clamps `bytes` to 32 MiB, keeps the time of the last probe, and ignores requests within 10 s. During a probe the hub stops publishing video to this subscriber. Afterward it requests a keyframe. Data is zero-filled (TLS 1.3 has no compression, so zeros measure the link fairly).

### Recommendation on the phone

Inputs: goodput G (Mbps, from first to last ProbeData), RTT and jitter from 10 pings (now read from `Pong`), Wi-Fi link speed and band from `WifiManager`. The rules live in one pure function so a unit test can pin them:

- bitrate = clamp(0.5 x G, 3, 40) Mbps
- fps = 60 when bitrate >= 10 and jitter < 10 ms, else 30
- resolution = Fit Screen, 720p when bitrate < 6, 540p when bitrate < 4

Visual novels are mostly still text, so the rules give up frame rate before resolution. The thresholds are starting values to tune on real devices.

### Phone settings storage

A `StreamPrefs` store keyed by engine fingerprint (SharedPreferences JSON, like `TrustStore`). It is sent right after `Welcome` and again on every change.

## Risks / Trade-offs

- [A vendor MFT rejects live bitrate changes] → Reopening the encoder with a keyframe always works. Test on NVENC, AMF and Quick Sync.
- [The video processor is missing or fails on some adapters (remote desktop, basic display driver)] → Fall back to the CPU path at native size.
- [The probe pauses video for a second or two] → The test is user-initiated and says so in the result.
- [Adaptive bitrate oscillates on a link that is marginal] → Asymmetric steps (fast down, slow up) and a floor. Tune with logs.

## Migration Plan

Ship the Xenon update first: protocol 2 phones keep working. Then ship the phone update, which falls back for PCs that were not updated. No VNexus config migration.

## Implementation notes

- The connection test is a section of the stream settings sheet rather than its own screen, since it only runs while streaming and its Apply writes the same settings.
- An encoder that refuses a live bitrate change through `ICodecAPI` is reopened at the new bitrate. NVENC applies it in place.
- The engine may announce two formats after a settings change (fps first, then the scaled size once capture catches up).
