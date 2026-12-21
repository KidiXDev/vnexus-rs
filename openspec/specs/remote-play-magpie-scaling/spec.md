# remote-play-magpie-scaling Specification

## Purpose

Defines how a Remote Play stream behaves while Magpie scales the streamed game: which picture the phone receives, how taps map back to the game, and what happens when Magpie starts or stops during a stream.

## Requirements

### Requirement: Phone receives the upscaled picture
While Magpie scales the streamed game, the phone SHALL receive Magpie's upscaled image, cropped to the scaled picture without black bars or other windows, instead of the game window. This SHALL work in both fullscreen and windowed Magpie modes and needs no setting.

#### Scenario: Fullscreen Magpie on a low-resolution VN
- **WHEN** an 800x600 game is scaled by Magpie to fill a 2560x1440 monitor and a phone streams it
- **THEN** the phone shows the upscaled picture with the Magpie effect applied, not the 800x600 window

#### Scenario: Windowed Magpie
- **WHEN** Magpie scales the game in windowed mode
- **THEN** the phone shows only the scaled picture, without the Magpie window frame or the desktop around it

### Requirement: Taps land on the tapped spot of the upscaled picture
While the phone shows Magpie's upscaled picture, a tap or drag SHALL reach the game at the game point that corresponds to the spot the user touched, whether or not the PC cursor was over the scaled picture before the tap.

#### Scenario: First tap after the cursor was elsewhere
- **WHEN** the PC cursor rests outside the scaled picture and the user taps a menu button on the phone
- **THEN** the game receives the click on that menu button

#### Scenario: Repeated taps
- **WHEN** the user taps two different choices one after another
- **THEN** each click reaches the choice that was tapped

#### Scenario: Drag
- **WHEN** the user drags a slider in the game's settings from the phone
- **THEN** the slider follows the finger

### Requirement: Stream follows Magpie starting and stopping
When Magpie starts scaling the streamed game during a stream, the phone SHALL switch to the upscaled picture. When Magpie stops, the phone SHALL switch back to the game window. The phone SHALL stay connected through both changes.

#### Scenario: Magpie started mid-stream
- **WHEN** a game is streaming and the user starts Magpie on it
- **THEN** within about a second the phone shows the upscaled picture on the same connection

#### Scenario: Magpie stopped mid-stream
- **WHEN** Magpie stops scaling while the game keeps running
- **THEN** the phone shows the game window again on the same connection and taps keep working

### Requirement: Fallback when the upscaled picture cannot be captured
If Magpie's upscaled image cannot be captured, the stream SHALL use the game window instead, and taps SHALL still reach the tapped spot.

#### Scenario: Capture refused
- **WHEN** Magpie scales the game but its scaled image cannot be captured
- **THEN** the phone shows the game window at its own resolution and taps still land correctly
