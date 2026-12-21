# remote-play-stream-stats Specification

## Purpose

Defines the live statistics VNexus Play shows during a stream so the user can see why playback stutters and judge whether stream settings suit the network.

## Requirements

### Requirement: Stats overlay
The phone SHALL offer a stats overlay on the stream screen, off by default, that shows the stream resolution, decoded frames per second, received video bitrate, round-trip latency, jitter and the number of keyframe requests, refreshed about once per second.

#### Scenario: Turn on stats
- **WHEN** the user turns on stats from the stream controls
- **THEN** the overlay appears over the video and its values update about every second

#### Scenario: Still screen
- **WHEN** the game shows a still screen and the PC sends no frames
- **THEN** the overlay shows 0 fps and 0 bitrate while latency keeps updating

### Requirement: Stats setting is remembered
The phone SHALL remember whether the stats overlay was on and SHALL restore it on the next stream.

#### Scenario: Next session
- **WHEN** the user left stats on and starts a new stream
- **THEN** the overlay is shown
