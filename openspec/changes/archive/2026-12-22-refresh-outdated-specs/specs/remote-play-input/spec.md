# Spec Delta

## ADDED Requirements

### Requirement: On-screen PC keyboard
The phone SHALL offer an on-screen keyboard with letters, digits, punctuation, Escape, Tab, Enter, Backspace, Delete, Home, End, Page Up, Page Down, arrows, F1 to F12, Ctrl and Shift. A key SHALL stay down on the PC while it is touched. Ctrl and Shift SHALL switch on and off with a tap. The keyboard SHALL NOT cover the streamed picture.

#### Scenario: Hold a key
- **WHEN** the user keeps a finger on Space
- **THEN** Space stays held on the PC until the finger lifts

#### Scenario: Key combination
- **WHEN** the user taps Ctrl, then S, then Ctrl again
- **THEN** the PC receives S while Ctrl is held, and Ctrl is then released

#### Scenario: Keyboard hidden with Ctrl on
- **WHEN** the user hides the keyboard, or the connection drops, while Ctrl or Shift is on
- **THEN** the key is no longer held on the PC and the phone shows it as off

### Requirement: Controller layout can be changed
The phone SHALL let the user choose what each controller button does: a key, a left, right or middle click, scrolling up or down, a screenshot, or nothing. This SHALL include the triggers, the stick presses and Select. The user SHALL also be able to change the cursor speed and to reset everything to the defaults. The phone SHALL remember the layout and use it for every PC.

#### Scenario: Remap a trigger
- **WHEN** the user assigns Page Down to RT and presses RT
- **THEN** the game receives Page Down

#### Scenario: Next session
- **WHEN** the user changes a button, closes the app and opens a stream again
- **THEN** the button still has its new action

#### Scenario: Remapped while held
- **WHEN** a button that holds Ctrl gets another action while it is pressed
- **THEN** Ctrl is released when the button is let go

#### Scenario: Two buttons with the same key
- **WHEN** two buttons are assigned to Ctrl and the user releases one while holding the other
- **THEN** Ctrl stays held until both are released

### Requirement: A key tap registers
A short key press from the phone SHALL stay down on the PC long enough for games that read the keyboard once per frame to notice it.

#### Scenario: Engine that polls the keyboard
- **WHEN** the user taps Enter in a game that checks the keyboard once per frame
- **THEN** the game reacts to the first tap

## MODIFIED Requirements

### Requirement: Controller plays the game
With a game controller connected to the phone, the phone SHALL map it to game input. The left stick moves an on-screen cursor. By default A clicks, B right-clicks, holding RB holds Ctrl, LB scrolls up, the D-pad sends arrow keys, Start sends Escape, X sends Space, Y sends Enter, and the triggers, stick presses and Select do nothing.

#### Scenario: Advance text
- **WHEN** the user presses A during dialogue
- **THEN** the game receives a left click at the cursor

#### Scenario: Skip
- **WHEN** the user holds RB
- **THEN** Ctrl stays held on the PC until RB is released

#### Scenario: Controller disconnects
- **WHEN** the controller disconnects while RB is held
- **THEN** the phone releases Ctrl on the PC
