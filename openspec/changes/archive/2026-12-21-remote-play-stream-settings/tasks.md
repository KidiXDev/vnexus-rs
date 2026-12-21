# Tasks

## 1. Xenon protocol 3 negotiation

- [x] 1.1 Add `features` to `Hello` and `Welcome` v3 in `protocol.rs`, accept versions 2 and 3 in `server.rs`, and verify encode and decode unit tests for both versions
- [x] 1.2 Add an `end_to_end.rs` test that a v2 client still streams and a v3 client gets the negotiated features, and verify `cargo test` passes
- [x] 1.3 Document protocol 3 negotiation in Xenon `docs/protocol.md`

## 2. Xenon GPU scaling

- [x] 2.1 Add the target-size calculation (fit within max, keep aspect, even, never above source) as a pure function, and verify unit tests for smaller, larger, odd and zero (native) inputs
- [x] 2.2 Replace the BGRA staging copy in `win/capture.rs` with an `ID3D11VideoProcessor` crop, scale and NV12 blit plus NV12 readback, keeping the CPU path as a fallback, and verify a manual stream at native and at 720p shows correct colors and size
- [x] 2.3 Read max size from shared live settings in capture, and verify that resizing the game window mid-stream produces a new `VideoFormat`

## 3. Xenon live settings and adaptive bitrate

- [x] 3.1 Add the `StreamSettings` message, clamp values, and store them in shared live settings, and verify an `end_to_end.rs` test with the simulated backend sees the new values
- [x] 3.2 Apply bitrate through `ICodecAPI` with reopen fallback and apply fps through `FramePump` in `encode_loop`, and verify by logging the effective values during a manual stream on each available GPU vendor
- [x] 3.3 Signal congestion from `Hub::publish_video` on `Full`, then implement the down 75% and up 10% per 5 s controller with a floor as a pure state machine, and verify unit tests for drop, recovery, cap and adaptive off
- [x] 3.4 Report the effective `bitrateKbps` in `info`, and verify the field in an `info` test

## 4. Xenon probe

- [x] 4.1 Add `Probe`, `ProbeData` and `ProbeDone`, the 32 MiB cap, the 10 s limit and the video pause with a keyframe afterward, and verify an `end_to_end.rs` test that checks bytes received, the ignored second request and the keyframe after
- [x] 4.2 Document `StreamSettings` and `Probe` in Xenon `docs/protocol.md`, build release binaries, copy `xenon-host.exe` and `libxe54.dll` into `src-tauri/xenon/`, and verify `bun run check` still passes

## 5. Phone protocol and settings

- [x] 5.1 Add protocol 3 `Hello`/`Welcome`, `StreamSettings`, `Probe`, `ProbeData` and `ProbeDone` to `Wire.kt`, and verify round-trip unit tests
- [x] 5.2 Add the v2 fallback on `UnsupportedVersion` in `StreamSession`, and verify `LiveEngineTest` against an updated host uses v3 and a unit test of the fallback decision
- [x] 5.3 Add `StreamPrefs` keyed by engine fingerprint and send settings after `Welcome` and on change, and verify a unit test for load and save
- [x] 5.4 Add a stream settings sheet (resolution, frame rate, bitrate, adaptive) reachable from the stream controls and the PC card, hidden when the feature is not negotiated, and verify on a device that changes apply without reconnecting

## 6. Phone connection test

- [x] 6.1 Read `Pong` to measure RTT and jitter, and verify a unit test of the jitter calculation
- [x] 6.2 Implement the recommendation rules as a pure function, and verify unit tests for fast, medium and slow links
- [x] 6.3 Add the Test Connection section (in the stream settings sheet) with throughput, latency, jitter, Wi-Fi band, the recommendation and Apply, and verify on a device on 2.4 GHz and 5 GHz that it recommends different presets
- [x] 6.4 Document stream settings and the connection test in `mobile/vnexus-play/README.md`

## 7. Integration

- [x] 7.1 Stream a game while switching through resolutions and bitrates, throttle the Wi-Fi (or move away from the router) to confirm adaptive bitrate drops and recovers, and confirm an old phone build still streams against the new host

## Verification notes

- The emulator opened Stream Settings from the paired PC card. The Android JVM live-host test verified a 720p/30 fps format change, a 6 MiB probe and video resumption on one connection. JVM recommendation tests passed for multiple link speeds.
- Manual coverage waived by request for in-game settings changes from the stream controls, comparing physical 2.4 GHz and 5 GHz networks, adaptive bitrate under Wi-Fi throttling, and streaming with an older Android build.
