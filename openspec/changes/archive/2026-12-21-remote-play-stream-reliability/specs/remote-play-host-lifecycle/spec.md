## ADDED Requirements

### Requirement: Picture appears on a static screen
Whenever the phone asks for a keyframe, including when it connects, resumes, or its decoder restarts, the phone SHALL show the current picture within about one second even when nothing on the game screen changes.

#### Scenario: Static dialogue screen
- **WHEN** a VN waits for a click with nothing animating and the phone opens the stream
- **THEN** the phone shows the current screen without the user touching anything

#### Scenario: Return from the background
- **WHEN** the user leaves VNexus Play and comes back while the game screen is static
- **THEN** the phone shows the current screen again

#### Scenario: Hardware encoder
- **WHEN** the PC encodes with a GPU encoder that holds frames back
- **THEN** the phone still shows the static picture without waiting for the screen to change

### Requirement: Stream follows the game when its window is replaced
While a streamed game is running, if its window closes or another window becomes its main window, the PC SHALL start streaming the new main window on the same connection within a few seconds, without the game being restarted.

#### Scenario: Fullscreen toggle recreates the window
- **WHEN** the user switches a VN to fullscreen and the engine destroys and recreates its window
- **THEN** the phone shows the game again on the same connection

#### Scenario: Launcher before the game
- **WHEN** a game first shows a launcher window and then opens its main window
- **THEN** the phone ends up showing the main window

#### Scenario: Resolution change
- **WHEN** the game changes the display resolution when entering fullscreen
- **THEN** the stream continues at the new size

### Requirement: Lost capture is reported to the phone
When the PC can no longer capture the streamed window and no replacement window is found, the PC SHALL tell the phone that video stopped, so the phone shows Waiting for a Game instead of a black picture, and SHALL keep the connection open.

#### Scenario: Window gone, game still running
- **WHEN** the streamed window closes and the game shows no other window
- **THEN** the phone shows Waiting for a Game and stays connected

#### Scenario: Window comes back
- **WHEN** the game opens a main window again after video stopped
- **THEN** video resumes on the same connection
