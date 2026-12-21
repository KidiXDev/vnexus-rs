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
