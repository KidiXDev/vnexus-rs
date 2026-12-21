# remote-play-companion Specification

## Purpose

Defines what a paired phone can do with VNexus beyond video and input: browse the library, launch and stop games, read walkthroughs, follow translated text and use in-game controls, all over the existing paired Remote Play connection.

## Requirements

### Requirement: Browse the library from the phone
A connected phone SHALL be able to list the library with search and the same sort options as the desktop library, load further pages as the user scrolls, and show each game's cover, title and running state.

#### Scenario: Search
- **WHEN** the user types part of a title in the phone's library search
- **THEN** the phone shows the matching games from the PC's library

#### Scenario: Long library
- **WHEN** the user scrolls past the first page
- **THEN** the next page loads without repeating or skipping games

### Requirement: Covers are cached on the phone
The phone SHALL cache cover images by a content key from the PC and SHALL NOT download a cover again while its key is unchanged.

#### Scenario: Second visit
- **WHEN** the user opens the library again after covers were loaded
- **THEN** covers show without being requested from the PC again

### Requirement: Launch a game from the phone
The phone SHALL be able to launch a library game through the same launch path as the desktop, including the game's own launch options. It SHALL show that the game is starting, switch to the stream when video arrives, and show the error message if the launch fails.

#### Scenario: Successful launch
- **WHEN** the user taps Play on a game on the phone
- **THEN** the game starts on the PC and the phone switches to the stream once the game window is captured

#### Scenario: Missing executable
- **WHEN** the user taps Play on a game whose executable is missing
- **THEN** the phone shows the launch error and stays on the game screen

#### Scenario: Game already running
- **WHEN** a game is already running when the phone connects
- **THEN** the phone offers to resume that game's stream

### Requirement: Stop a game from the phone
The phone SHALL be able to stop the running game after the user confirms. Playtime SHALL be saved the same way as stopping it from the desktop.

#### Scenario: Stop confirmed
- **WHEN** the user confirms Stop Game on the phone
- **THEN** the game stops on the PC, playtime is saved, and the phone returns to the library

### Requirement: Return to the library when the game ends
When the streamed game ends for any reason, the phone SHALL leave the stream screen and show the library, keeping the connection.

#### Scenario: Game closed on the PC
- **WHEN** the user quits the game from its own menu
- **THEN** the phone shows the library within a few seconds

### Requirement: Walkthrough on the phone
The phone SHALL show the walkthrough VNexus finds for a game, or the game's own walkthrough URL when one is set, from the game screen and from a panel beside the stream. The walkthrough SHALL keep the page's structure, choices and colors, and ticked choices SHALL be remembered on the phone per page.

#### Scenario: During play
- **WHEN** the user opens the Walkthrough tab while streaming
- **THEN** the walkthrough for the running game appears beside the video and the game keeps streaming

#### Scenario: No walkthrough
- **WHEN** VNexus finds no walkthrough for the game
- **THEN** the Walkthrough tab says none was found

#### Scenario: Ticked choice
- **WHEN** the user ticks a choice and later reopens the same page
- **THEN** the choice is still ticked

### Requirement: Translated text on the phone
While the translator is attached to the streamed game, the phone SHALL show each new hooked line and its translations as they arrive, and SHALL show recent history when the Translation tab opens.

#### Scenario: New line
- **WHEN** the game shows a new line of text that the translator hooks
- **THEN** the phone shows the original line and then each translation as providers answer

#### Scenario: Translator not running
- **WHEN** the translator is not attached
- **THEN** the Translation tab says the translator is off

### Requirement: In-game controls from the phone
The phone SHALL be able to turn the translator on and off, pause it, retranslate the current line, and show or hide the translator overlay on the PC. No other translator or app action SHALL be reachable from the phone.

#### Scenario: Hide the desktop overlay
- **WHEN** the user turns the overlay off from the phone
- **THEN** the overlay on the PC hides and translations keep arriving on the phone

### Requirement: Phone access is limited to an allow-list
The PC SHALL answer only the requests this capability defines. It SHALL NOT expose settings, file paths, executables, API keys or the ability to edit or delete games. Any paired phone SHALL have the same access.

#### Scenario: Unknown request
- **WHEN** a phone sends a request the PC does not define
- **THEN** the PC answers with an error and changes nothing

### Requirement: Phone requests do not stall the stream
A large reply such as a walkthrough page SHALL NOT pause video or audio noticeably, and the PC SHALL refuse further requests from a phone that already has 16 requests in flight.

#### Scenario: Walkthrough loads mid-game
- **WHEN** a large walkthrough page loads while a game streams
- **THEN** video keeps playing while the page arrives

#### Scenario: Request flood
- **WHEN** a phone has 16 unanswered requests and sends another
- **THEN** that request is answered with a busy error
