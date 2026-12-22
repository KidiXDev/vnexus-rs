# Remote Play Companion

## ADDED Requirements

### Requirement: Take a screenshot from the phone
While a game is streamed, the phone SHALL offer a button that takes a screenshot on the PC under the same rules as the screenshot shortcut. It SHALL work when the shortcut is cleared. The picture is saved on the PC, and the phone SHALL show whether it was saved or why it failed.

#### Scenario: Saved
- **WHEN** the user taps Screenshot while a game that was not launched through Steam is streamed
- **THEN** the picture is saved on the PC and the phone says so

#### Scenario: Game launched through Steam
- **WHEN** the user taps Screenshot while only a game launched through Steam is running
- **THEN** nothing is captured and the phone says that Steam handles screenshots for this game
