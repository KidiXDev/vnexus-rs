## MODIFIED Requirements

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
