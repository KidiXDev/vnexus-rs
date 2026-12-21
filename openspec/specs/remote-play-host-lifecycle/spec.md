# remote-play-host-lifecycle Specification

## Purpose

Defines when a VNexus PC accepts Remote Play phones, how a phone connection survives games starting and ending, how pairing works without a stream, and which peers may connect.

## Requirements

### Requirement: PC accepts phones whenever Remote Play is enabled
While Remote Play is enabled and VNexus is running, including when its window is hidden in the tray, the PC SHALL answer discovery and SHALL accept connections from paired phones, whether or not a game is running.

#### Scenario: No game running
- **WHEN** a paired phone connects while no game is running
- **THEN** the connection succeeds and the phone can use the app channel without video

#### Scenario: Remote Play turned off
- **WHEN** the user turns Remote Play off
- **THEN** any connected phone is disconnected and the PC stops answering discovery

### Requirement: Connection survives game start and end
When a game starts while a phone is connected, video and audio SHALL start on that connection. When the game ends, the PC SHALL tell the phone that video stopped and SHALL keep the connection open.

#### Scenario: Game launched on the PC
- **WHEN** a game is launched while a phone is connected without video
- **THEN** the phone receives the video format and a keyframe on the same connection

#### Scenario: Game exits
- **WHEN** the streamed game exits
- **THEN** the phone is told video stopped and stays connected

### Requirement: Input needs a streamed game
The PC SHALL ignore pointer, scroll and key input from a phone while no game is being streamed.

#### Scenario: Tap with no game
- **WHEN** the phone sends a tap while no game is streaming
- **THEN** nothing on the PC receives input

### Requirement: Pairing does not stream a monitor
Opening the pairing window SHALL NOT start capturing a monitor. A phone SHALL be able to pair while no game is running.

#### Scenario: Pair with no game
- **WHEN** the user opens Pair Device with no game running and pairs a phone
- **THEN** pairing succeeds and no monitor is captured at any point

### Requirement: Local authenticated connections on all Windows profiles
While enabled, Remote Play SHALL accept eligible connections on Windows Public, Private and Domain network profiles, subject to the Windows firewall. Xenon SHALL filter peer addresses for discovery and TCP connections, require a paired device certificate for Remote Play, and accept new devices only during a time-limited PIN pairing window explicitly started on the PC.

#### Scenario: Paired phone on a Public network
- **WHEN** Remote Play is enabled and a paired phone reaches the host from an allowed local address on a Public network
- **THEN** the phone connects and the PC shows the normal connection status

#### Scenario: Unauthorized phone
- **WHEN** a device from a disallowed address connects, or an unpaired phone attempts to connect without an active pairing window
- **THEN** Xenon refuses the connection

### Requirement: Older phones keep working
A phone that does not negotiate the app channel SHALL only be kept connected while a game is being streamed. With no game, the PC SHALL end its connection with a stream-ended message so the phone keeps showing Waiting for a Game and retrying, as it does today.

#### Scenario: Protocol 2 phone with no game
- **WHEN** a phone without the app channel connects while no game is running
- **THEN** the PC ends the connection with a stream-ended message and the phone shows Waiting for a Game

#### Scenario: Protocol 2 phone when the game ends
- **WHEN** a game streamed to a phone without the app channel exits
- **THEN** the PC ends that connection, as before this change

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
