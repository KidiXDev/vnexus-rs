# game-launch Specification

## Purpose

Defines how VNexus starts a library game and keeps tracking it while it runs, including games that came from Steam, so playtime and per-game launch options behave the same for every game.

## Requirements

### Requirement: Steam games launch with their Steam app context
When a game has a Steam app id, the system SHALL start its executable directly and tell it which Steam app it belongs to, so the game does not hand its launch back to Steam.

#### Scenario: Steam-integrated game
- **WHEN** the user launches a Steam game whose executable uses the Steam API
- **THEN** the game keeps running as the process VNexus started instead of exiting and restarting through Steam

#### Scenario: Game without a Steam app id
- **WHEN** the user launches a game that has no Steam app id
- **THEN** it starts exactly as it did before this change

### Requirement: Steam is running before a Steam game starts
When a game has a Steam app id and the Steam client is not running, the system SHALL start Steam in the background and wait for it before starting the game. When Steam does not come up in time, the launch SHALL fail with an error that says Steam could not be started.

#### Scenario: Steam closed
- **WHEN** the user launches a Steam game while the Steam client is closed
- **THEN** Steam starts without showing its main window and the game starts after it

#### Scenario: Steam fails to start
- **WHEN** Steam does not start within the wait limit
- **THEN** the launch fails with a Steam error and no play session is recorded

#### Scenario: Steam uninstalled
- **WHEN** the user launches a Steam game and no Steam install is found
- **THEN** the launch fails with a Steam error

### Requirement: Steam games are tracked like any other game
A Steam game SHALL get the same playtime tracking, idle exclusion, session events, Locale Emulator launch, translator attach and Magpie auto scale as a game added by hand.

#### Scenario: Playtime
- **WHEN** a Steam game runs for 30 minutes with input and is then closed
- **THEN** about 30 minutes are added to its playtime and a play session is recorded

#### Scenario: Launch in Japanese
- **WHEN** a Steam game has Launch in Japanese turned on
- **THEN** it starts through Locale Emulator, still with its Steam app context, and its playtime is tracked

#### Scenario: Stop from VNexus
- **WHEN** the user stops a running Steam game from VNexus
- **THEN** the game's processes end and the session is saved

### Requirement: Uninstalled Steam games
When a Steam game's executable no longer exists, the system SHALL show it as missing and SHALL refuse to launch it, the same as any other game with a missing executable.

#### Scenario: Game uninstalled in Steam
- **WHEN** the user uninstalls a Steam game in Steam and then tries to launch it in VNexus
- **THEN** the launch is refused and the game is shown with a missing executable
