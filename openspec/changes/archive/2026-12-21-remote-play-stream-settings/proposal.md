# Proposal

## Why

Remote Play streams at the game window's native size with one of three fixed bitrates picked on the PC, and nothing is chosen for the phone or the network it is on. A 1440p game sent to a 1080p phone over 2.4 GHz Wi-Fi wastes bandwidth and stutters. When the link congests, Xenon drops frames and asks for a keyframe, which is the largest frame there is, so congestion feeds itself.

## What Changes

- VNexus Play gets per-PC stream settings: resolution (Native, Fit Screen, 1080p, 720p, 540p), frame rate (30, 60, or up to the phone's refresh rate) and bitrate. The phone sends them to the PC, which applies them during the stream without reconnecting.
- Xenon scales and converts frames to NV12 on the GPU, before they are copied off the GPU. Resolution can then go down without costing CPU time, and lower resolutions copy less data.
- A Test Connection action on the phone measures throughput, latency and jitter to the PC, reads the Wi-Fi link speed and band, and recommends a preset the user can apply with one tap.
- Adaptive bitrate: when the send queue to the phone fills, Xenon lowers the bitrate instead of only skipping to a keyframe, then raises it again once the link recovers. On by default, can be turned off on the phone.
- Xenon wire protocol 3 with a feature bitmask in `Hello` and `Welcome`. The engine still accepts protocol 2 clients. The phone falls back to protocol 2 against an older PC and hides the settings that PC cannot apply.
- The Remote Play Quality setting in VNexus remains as the default for phones that send no settings.

## Capabilities

### New Capabilities

- `remote-play-stream-quality`: how the stream's resolution, frame rate and bitrate are chosen, applied and adapted to the network, including the connection test and protocol compatibility between phone and PC versions.

### Modified Capabilities

None.

## Impact

- Xenon (separate repository): protocol 3 messages and negotiation, GPU scaling in capture, live encoder reconfiguration, probe handling and adaptive bitrate in the hub. Rebuilt `xenon-host.exe` and `libxe54.dll` under `src-tauri/xenon/`.
- VNexus backend: none beyond the updated binaries. Existing `start` config keeps working.
- Android: protocol 3 messages in `xenon/Wire.kt`, settings storage per PC, a settings sheet and a connection test screen, fallback to protocol 2.
- Later changes `remote-play-couch-mode` and `remote-play-input-extras` build on the feature bitmask introduced here.
