## ADDED Requirements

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
