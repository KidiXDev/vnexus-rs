# Spec Delta

## MODIFIED Requirements

### Requirement: Steam games launch with their Steam app context
When a game has a Steam app id, the system SHALL launch it through Steam, so Steam's overlay and screenshots work, and SHALL track the game process that Steam starts from the app's install folder. When Launch in Japanese is on, the system SHALL instead start the game's executable directly and tell it which Steam app it belongs to, so the game does not hand its launch back to Steam.

#### Scenario: Steam-integrated game
- **WHEN** the user launches a Steam game with Launch in Japanese off
- **THEN** Steam starts the game with its overlay and VNexus tracks the game's process

#### Scenario: Launch in Japanese
- **WHEN** the user launches a Steam game with Launch in Japanese on
- **THEN** the game keeps running as the process VNexus started instead of exiting and restarting through Steam, without the Steam overlay

#### Scenario: Redistributable installer runs first
- **WHEN** Steam runs an installer from the game's redistributables folder before the game
- **THEN** VNexus ignores the installer and tracks the game

#### Scenario: Game never appears
- **WHEN** no game process appears within two minutes of launching through Steam
- **THEN** the launch fails with an error

#### Scenario: Game without a Steam app id
- **WHEN** the user launches a game that has no Steam app id
- **THEN** its executable is started directly and Steam is not involved
