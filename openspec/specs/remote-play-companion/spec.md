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

### Requirement: Phone requests do not stall the stream
A large reply such as a walkthrough page SHALL NOT pause video or audio noticeably, and the PC SHALL refuse further requests from a phone that already has 16 requests in flight.

#### Scenario: Walkthrough loads mid-game
- **WHEN** a large walkthrough page loads while a game streams
- **THEN** video keeps playing while the page arrives

#### Scenario: Request flood
- **WHEN** a phone has 16 unanswered requests and sends another
- **THEN** that request is answered with a busy error

### Requirement: Take a screenshot from the phone
While a game is streamed, the phone SHALL offer a button that takes a screenshot on the PC under the same rules as the screenshot shortcut. It SHALL work when the shortcut is cleared. The picture is saved on the PC, and the phone SHALL show whether it was saved or why it failed.

#### Scenario: Saved
- **WHEN** the user taps Screenshot while a game that was not launched through Steam is streamed
- **THEN** the picture is saved on the PC and the phone says so

#### Scenario: Game launched through Steam
- **WHEN** the user taps Screenshot while only a game launched through Steam is running
- **THEN** nothing is captured and the phone says that Steam handles screenshots for this game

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
