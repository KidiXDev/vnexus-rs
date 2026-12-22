# Spec Delta

## ADDED Requirements

### Requirement: Steam artwork for Steam games
A game with a Steam app id SHALL use Steam's portrait library artwork as its automatic cover, and SHALL use the VNDB cover when Steam has none. This SHALL apply when the game is imported, linked to VNDB or refreshed from VNDB. At startup the system SHALL also switch Steam games that still have an automatic VNDB cover. A cover the user chose SHALL NOT be replaced.

#### Scenario: Older Steam game
- **WHEN** VNexus starts and a Steam game still has its automatic VNDB cover
- **THEN** the cover is replaced with Steam's artwork and the library shows it

#### Scenario: Steam has no artwork
- **WHEN** Steam has no portrait artwork for the game
- **THEN** the game keeps or gets the VNDB cover

#### Scenario: Custom cover
- **WHEN** the user chose their own cover for a Steam game
- **THEN** it is kept

## MODIFIED Requirements

### Requirement: Added games match a manual add
Each picked game SHALL be added through the same flow as a manual add linked to VNDB, so it gets the VNDB title, developer, description, release date and tags, and an automatic cover. The game SHALL also store its Steam app id and proposed or chosen executable.

#### Scenario: Import a picked game
- **WHEN** the user adds a picked Steam visual novel
- **THEN** the new library entry is linked to its VNDB entry, has a cover, and records the Steam app id and the chosen executable

#### Scenario: One game fails to add
- **WHEN** one of three picked games fails to add
- **THEN** the other two are added and the failed one is reported with its error
