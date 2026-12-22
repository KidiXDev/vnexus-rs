# game-screenshots Specification

## Purpose

Defines how a user takes a picture of only the running game with a shortcut, which games it applies to, what the picture contains, where it is saved and how success or failure is reported.

## Requirements

### Requirement: Screenshot shortcut for games not launched through Steam
While at least one game that was not launched through Steam is running, the system SHALL take a screenshot when the user presses the screenshot shortcut, whichever window has focus. At all other times the system SHALL leave that key combination to other programs.

#### Scenario: Game added by hand
- **WHEN** a game without a Steam app id is running and the user presses the shortcut
- **THEN** a screenshot of that game is saved

#### Scenario: Game launched through Steam
- **WHEN** the only running game was launched through Steam and the user presses the shortcut
- **THEN** VNexus takes no screenshot and the key press reaches the game

#### Scenario: Steam game with Launch in Japanese
- **WHEN** a Steam game is running with Launch in Japanese on, so it was not launched through Steam, and the user presses the shortcut
- **THEN** a screenshot of that game is saved

#### Scenario: No game running
- **WHEN** no game is running and the user presses the shortcut
- **THEN** VNexus takes no screenshot and the key press reaches the focused program

### Requirement: Choosing between several running games
When several games that were not launched through Steam are running, the system SHALL capture the one whose window has focus. When none of them has focus, it SHALL capture the one started last.

#### Scenario: One game focused
- **WHEN** two such games are running and the user presses the shortcut while the first has focus
- **THEN** the first game is captured

#### Scenario: Neither game focused
- **WHEN** two such games are running and the user presses the shortcut while another program has focus
- **THEN** the game started last is captured

### Requirement: Picture contains only the game
A screenshot SHALL contain only the picture the game draws. It SHALL NOT contain the title bar, window borders, the mouse pointer drawn by Windows, or any other window, including the translator overlay.

#### Scenario: Translator overlay on top
- **WHEN** the translator overlay covers part of the game and the user takes a screenshot
- **THEN** the saved picture shows the game without the overlay

#### Scenario: Windowed game partly covered
- **WHEN** a windowed game is partly covered by another program and the user takes a screenshot
- **THEN** the saved picture shows the whole game without the other program, title bar or borders

#### Scenario: Magpie scaling
- **WHEN** Magpie is scaling the game and the user takes a screenshot
- **THEN** the saved picture shows the game before scaling

### Requirement: Fallback when the game's frame cannot be read
When the game's own frame cannot be read, the system SHALL capture the game window instead, under the same rules for what the picture contains. It SHALL skip completely black frames, and SHALL report a failure instead of saving a picture when it gets no other frame.

#### Scenario: Unsupported renderer
- **WHEN** the user takes a screenshot of a game that draws with DirectDraw or GDI
- **THEN** a screenshot of the game window is saved

#### Scenario: Window capture flickers black
- **WHEN** window capture of a game returns some black frames and some good ones
- **THEN** a good frame is saved

#### Scenario: Only black frames
- **WHEN** window capture returns only black frames
- **THEN** no file is saved and a failure is reported

#### Scenario: Another capture program is already attached
- **WHEN** OBS Studio is already capturing the same game with Game Capture and the user takes a screenshot
- **THEN** a screenshot is saved and the OBS capture keeps working

### Requirement: Games are modified only on demand
The system SHALL NOT load anything into a game's process before the user takes a screenshot of that game. After a screenshot, it SHALL stop copying frames until the next one.

#### Scenario: Game never captured
- **WHEN** a game is played and closed without a screenshot
- **THEN** VNexus's screenshot feature loaded nothing into it

#### Scenario: After a screenshot
- **WHEN** a screenshot was taken and the game keeps running
- **THEN** no more frames are copied until the shortcut is pressed again

### Requirement: Updates are not blocked by a captured game
A game that was captured and is still running SHALL NOT prevent VNexus from being updated or uninstalled.

#### Scenario: Update while a captured game runs
- **WHEN** a screenshot was taken in a game that is still running and the user installs a VNexus update
- **THEN** the update installs without a file-in-use error

### Requirement: Saved files
The system SHALL save each screenshot as a PNG at the captured size in `VNexus\<game title>` inside the user's Pictures folder, named with the local date and time. Characters Windows does not allow in folder names SHALL be replaced. An existing file SHALL NOT be overwritten.

#### Scenario: First screenshot of a game
- **WHEN** the user takes the first screenshot of a game
- **THEN** the game's folder is created and the PNG is saved in it

#### Scenario: Title with characters Windows does not allow
- **WHEN** a game titled `Fate/stay night: Part 1?` is captured
- **THEN** the screenshot is saved in a folder with those characters replaced

#### Scenario: Two screenshots in the same second
- **WHEN** the user takes two screenshots within one second
- **THEN** both files are kept

#### Scenario: Disk write fails
- **WHEN** the picture cannot be written
- **THEN** no partial file is left behind and a failure is reported

### Requirement: Result is reported without covering the game
The system SHALL play a capture sound as soon as a screenshot is triggered, without waiting for the capture or the file, and an error sound if the screenshot fails, and SHALL NOT take focus from the game or draw over it. The reason for a failure SHALL be shown in the VNexus window.

#### Scenario: Saved
- **WHEN** the user presses the shortcut while the game is in full screen
- **THEN** the capture sound plays at once, the picture is saved and the game keeps focus

#### Scenario: Failed
- **WHEN** a screenshot fails
- **THEN** the error sound plays and the VNexus window shows the reason

#### Scenario: Game minimized
- **WHEN** the user presses the shortcut while the game is minimized
- **THEN** a failure is reported and nothing is saved

### Requirement: Shortcut setting
Settings SHALL let the user change or clear the screenshot shortcut. It SHALL default to `Shift+F11`, and clearing it SHALL turn screenshots off. A shortcut that is not valid or that the translator already uses SHALL be rejected with an error.

#### Scenario: Shortcut changed while a game runs
- **WHEN** the user changes the shortcut while a game not launched through Steam is running
- **THEN** the new shortcut takes a screenshot and the old one does nothing

#### Scenario: Shortcut cleared
- **WHEN** the user clears the shortcut
- **THEN** no key combination takes a screenshot

#### Scenario: Shortcut used by the translator
- **WHEN** the user picks a shortcut that is already assigned to a translator action
- **THEN** the change is rejected with an error and the previous shortcut stays

#### Scenario: Shortcut taken by another program
- **WHEN** a game starts and another program already owns the shortcut
- **THEN** the VNexus window says the screenshot shortcut could not be registered

#### Scenario: Translator shortcuts changed
- **WHEN** the user changes a translator shortcut while a game is running
- **THEN** the screenshot shortcut keeps working

### Requirement: Open the screenshots folder
Settings SHALL have an action that opens the folder where screenshots are saved, creating the folder when it does not exist yet.

#### Scenario: No screenshots yet
- **WHEN** the user opens the screenshots folder before taking any screenshot
- **THEN** an empty folder opens in Explorer
