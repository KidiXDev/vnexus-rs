# Spec Delta

## ADDED Requirements

### Requirement: Favorite a game from the phone
The phone SHALL be able to mark a library game as a favorite or remove the mark, and the change SHALL apply to the PC's library.

#### Scenario: Mark a favorite
- **WHEN** the user marks a game as a favorite on the phone
- **THEN** the game is a favorite in VNexus on the PC

### Requirement: VNDB details on the phone
For a game linked to VNDB, the phone's game screen SHALL show the game's VNDB overview, screenshots and characters, fetched through the PC.

#### Scenario: Linked game
- **WHEN** the user opens a VNDB-linked game on the phone
- **THEN** its VNDB overview, screenshots and characters are available there

### Requirement: Walkthrough translation on the phone
The phone SHALL let the user read a walkthrough in another language, translated by the PC, and SHALL remember the chosen language. It SHALL keep translated pages so they are not translated again. The original page SHALL stay readable while a translation loads or when it fails.

#### Scenario: Pick a language
- **WHEN** the user picks a language for a walkthrough
- **THEN** the original page stays visible until the translated page replaces it

#### Scenario: Translation fails
- **WHEN** the PC cannot translate the page
- **THEN** the phone keeps the original page and shows the error

### Requirement: Warning for games that cannot be streamed
When the streamed game runs in exclusive fullscreen and no picture has arrived for about 3 seconds, the phone SHALL say that exclusive fullscreen cannot be streamed and how to fix it. The user SHALL be able to dismiss the warning.

#### Scenario: Exclusive fullscreen
- **WHEN** a game switches to exclusive fullscreen and its picture stops
- **THEN** the phone tells the user to switch the game to windowed or borderless

#### Scenario: Picture still arrives
- **WHEN** Windows reports exclusive fullscreen but frames keep arriving
- **THEN** no warning is shown

### Requirement: Panels beside the stream
The phone SHALL show keys, controller settings, walkthroughs, translations and translator controls in panels beside the video, with the whole picture still visible. Only one panel or the PC keyboard SHALL be open at a time, and Back SHALL close it before leaving the stream.

#### Scenario: Switch panels
- **WHEN** the walkthrough panel is open and the user opens the input panel
- **THEN** the input panel replaces it and the game keeps streaming

#### Scenario: Back
- **WHEN** a panel is open and the user goes back
- **THEN** the panel closes and the stream stays open

## MODIFIED Requirements

### Requirement: In-game controls from the phone
The phone SHALL be able to turn the translator on and off, pause it, retranslate the current line, show or hide the translator overlay on the PC, and turn Magpie scaling on and off for the running game. No other translator action SHALL be reachable from the phone.

#### Scenario: Hide the desktop overlay
- **WHEN** the user turns the overlay off from the phone
- **THEN** the overlay on the PC hides and translations keep arriving on the phone

#### Scenario: Turn on Magpie
- **WHEN** the user taps Magpie Upscale while a game is streamed
- **THEN** Magpie scales the game on the PC and the phone says it is on

### Requirement: Phone access is limited to an allow-list
The PC SHALL answer only the requests this capability defines. It SHALL NOT expose settings, file paths, executables or API keys, and apart from the favorite mark it SHALL NOT let a phone edit or delete games. Any paired phone SHALL have the same access.

#### Scenario: Unknown request
- **WHEN** a phone sends a request the PC does not define
- **THEN** the PC answers with an error and changes nothing
