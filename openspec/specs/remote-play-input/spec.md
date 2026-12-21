# remote-play-input Specification

## Purpose

Defines how text typed on the phone and input from a game controller connected to the phone reach the streamed game, and which limits the PC enforces on that input.

## Requirements

### Requirement: Typed text arrives as characters
When the PC supports text input, text committed by the phone's keyboard, including IME compositions, SHALL reach the game as the same Unicode characters. Enter, Backspace and arrow keys SHALL keep working as keys.

#### Scenario: Japanese name entry
- **WHEN** the user composes a name with a Japanese IME on the phone and confirms it
- **THEN** the game's name field receives the same kana and kanji

#### Scenario: Older PC
- **WHEN** the PC does not support text input
- **THEN** the phone sends keys one by one as before

### Requirement: Text input follows keyboard policy
The PC SHALL drop text input when keyboard input is not allowed, SHALL drop control characters inside text, and SHALL accept at most 256 characters per message.

#### Scenario: Keyboard disabled
- **WHEN** keyboard input is not allowed and the phone sends text
- **THEN** the game receives nothing

#### Scenario: Control characters
- **WHEN** a text message contains a tab or an escape character
- **THEN** those characters are dropped and the rest is typed

### Requirement: Controller plays the game
With a game controller connected to the phone, the phone SHALL map it to game input: the left stick moves an on-screen cursor, A clicks, B right-clicks, holding RB holds Ctrl, LB scrolls up, the D-pad sends arrow keys, Start sends Escape, X sends Space and Y sends Enter.

#### Scenario: Advance text
- **WHEN** the user presses A during dialogue
- **THEN** the game receives a left click at the cursor

#### Scenario: Skip
- **WHEN** the user holds RB
- **THEN** Ctrl stays held on the PC until RB is released

#### Scenario: Controller disconnects
- **WHEN** the controller disconnects while RB is held
- **THEN** the phone releases Ctrl on the PC

### Requirement: Controller cursor stays visible and bounded
The phone SHALL draw the controller cursor over the video, SHALL keep it inside the streamed picture, and SHALL hide it after a few seconds without stick movement.

#### Scenario: Stick pushed to the edge
- **WHEN** the user holds the stick toward the picture's edge
- **THEN** the cursor stops at the edge of the picture

### Requirement: A tap registers as a click
A tap on the phone SHALL reach the game as a click that games reading mouse state once per frame also detect: the cursor SHALL reach the tapped point before the button goes down, and the button SHALL stay down long enough to span at least two frames of a 60 fps game. Other input from the phone SHALL keep its order.

#### Scenario: Engine that polls the mouse
- **WHEN** the user taps a button in a game that checks the mouse button once per frame
- **THEN** the button activates on the first tap, without sliding

#### Scenario: Hover-driven button
- **WHEN** the user taps a menu item that only reacts after the cursor hovers over it
- **THEN** the menu item activates on the first tap

#### Scenario: Taps in quick succession
- **WHEN** the user taps twice quickly to skip two lines
- **THEN** the game receives two clicks in order

#### Scenario: Video while tapping
- **WHEN** the user taps during a stream
- **THEN** video keeps flowing without a pause caused by the click timing
