# remote-play-stream-quality Specification

## Purpose

Defines how the resolution, frame rate and bitrate of a Remote Play stream are chosen on the phone, applied by the PC during the stream, measured against the network and adapted when the link congests.

## Requirements

### Requirement: Phone chooses stream settings per PC
VNexus Play SHALL let the user choose resolution, frame rate and bitrate for each paired PC and SHALL remember the choice for that PC. The PC SHALL apply new settings to a running stream without the phone reconnecting.

#### Scenario: Change bitrate mid-stream
- **WHEN** the user lowers the bitrate while a game is streaming
- **THEN** the stream continues on the same connection at the new bitrate

#### Scenario: Settings are per PC
- **WHEN** the user sets 720p for one PC and connects to another PC
- **THEN** the other PC streams with its own saved settings

### Requirement: Resolution never exceeds the source
The streamed picture SHALL keep the source's aspect ratio and SHALL never be larger than the source being captured: the game window or monitor, or Magpie's upscaled picture while Magpie scales the streamed game. Fit Screen SHALL pick the largest size that fits the phone's screen.

#### Scenario: Smaller target
- **WHEN** a 2560x1440 game window streams with 720p selected
- **THEN** the phone receives 1280x720 video

#### Scenario: Larger target
- **WHEN** a 1280x720 game window streams with 1080p selected
- **THEN** the phone receives 1280x720 video

#### Scenario: Window resized
- **WHEN** the game window changes size during a stream
- **THEN** the stream size is recomputed from the new size and the same setting

#### Scenario: Magpie upscale
- **WHEN** Magpie scales an 800x600 game to a 1920x1440 picture on a 2560x1440 monitor and the phone selects 1080p
- **THEN** the phone receives 1440x1080 video of the upscaled picture

### Requirement: Defaults when the phone sends no settings
When a phone sends no stream settings, the PC SHALL stream at native resolution, at 60 fps and at the bitrate of the Remote Play Quality setting in VNexus.

#### Scenario: Older phone app
- **WHEN** a protocol 2 phone connects
- **THEN** the stream uses the VNexus Quality bitrate at native resolution

### Requirement: Connection test recommends a preset
VNexus Play SHALL offer a connection test against a paired PC that reports throughput, round-trip latency and jitter, and SHALL recommend resolution, frame rate and bitrate from the result. The user SHALL be able to apply the recommendation with one action.

#### Scenario: Fast link
- **WHEN** the test measures enough throughput for the maximum preset with low jitter
- **THEN** the recommendation is Fit Screen at 60 fps with a bitrate below the measured throughput

#### Scenario: Slow link
- **WHEN** the test measures low throughput
- **THEN** the recommendation lowers bitrate first and then resolution, and keeps the bitrate at about half of the measured throughput or less

### Requirement: Connection test is bounded
A single test SHALL transfer at most 32 MiB, and the PC SHALL ignore a test request that arrives less than 10 seconds after the previous one. While a test runs during a stream, video SHALL pause and SHALL resume with a keyframe when it ends.

#### Scenario: Repeated test
- **WHEN** the phone requests a second test 3 seconds after the first
- **THEN** the PC does not send test data for the second request

### Requirement: Adaptive bitrate
With adaptive bitrate on, the PC SHALL lower the stream bitrate when video backs up on the way to the phone, and SHALL raise it again step by step, never above the chosen bitrate, once the link has been clear for a while. Adaptive bitrate SHALL be on by default and the phone SHALL be able to turn it off.

#### Scenario: Congestion
- **WHEN** the video queue to the phone fills
- **THEN** the bitrate drops below the chosen value and the stream continues from a keyframe

#### Scenario: Recovery
- **WHEN** no congestion occurs for several seconds after a drop
- **THEN** the bitrate rises again until it reaches the chosen value

#### Scenario: Turned off
- **WHEN** adaptive bitrate is off and the queue fills
- **THEN** the bitrate stays at the chosen value

### Requirement: Phone and PC versions interoperate
The PC SHALL accept protocol 2 and protocol 3 phones. A protocol 3 phone connecting to a PC that only speaks protocol 2 SHALL reconnect with protocol 2, stream as before, and hide the settings that PC cannot apply.

#### Scenario: New phone, old PC
- **WHEN** the PC rejects the phone's protocol 3 hello as an unsupported version
- **THEN** the phone connects again with protocol 2 and streams without stream settings or the connection test

#### Scenario: Old phone, new PC
- **WHEN** a protocol 2 phone connects to an updated PC
- **THEN** it streams exactly as before
