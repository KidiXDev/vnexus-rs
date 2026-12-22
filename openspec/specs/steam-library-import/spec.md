# steam-library-import Specification

## Purpose

Lets users add the visual novels they have installed through Steam to the VNexus library in one pass, already linked to VNDB, without browsing to each exe or searching VNDB by hand.

## Requirements

### Requirement: Locate the Steam install
The system SHALL find the Steam install folder from the current user's Steam registry entry and read every library folder Steam lists for it, including libraries on other drives.

#### Scenario: Steam with several libraries
- **WHEN** Steam is installed and lists libraries on drives C:, D: and F:
- **THEN** the scan reads installed apps from all three libraries

#### Scenario: Steam not installed
- **WHEN** the user starts a Steam scan and no Steam install is found
- **THEN** the system reports that Steam was not found and adds nothing

#### Scenario: Library folder unreadable
- **WHEN** one listed library folder is missing or cannot be read
- **THEN** the scan skips that library and still returns results from the others

### Requirement: Only fully installed apps are scanned
The system SHALL treat a Steam app as installed only when its app manifest marks it fully installed and its install folder exists. Owned but uninstalled apps SHALL NOT appear.

#### Scenario: App still downloading
- **WHEN** an app manifest shows the app is not fully installed
- **THEN** the app does not appear in the scan results

#### Scenario: Install folder removed by hand
- **WHEN** an app manifest exists but its install folder is gone
- **THEN** the app does not appear in the scan results

### Requirement: Keep only verified visual novels
The system SHALL keep a Steam app only when VNDB has a release that links to that Steam app id. Apps with no such release SHALL be dropped from the results. Only Steam app ids SHALL be sent to VNDB.

#### Scenario: Visual novel on VNDB
- **WHEN** an installed app id matches a VNDB release
- **THEN** the app appears in the results with the visual novel that release belongs to

#### Scenario: Non-VN software
- **WHEN** an installed app id matches no VNDB release
- **THEN** the app does not appear in the results

#### Scenario: VNDB unreachable
- **WHEN** VNDB cannot be reached or rejects the lookup
- **THEN** the scan fails with a network error and no games are added

### Requirement: Release covering several visual novels
When the matched releases of one Steam app belong to more than one visual novel, the system SHALL list every candidate and let the user pick the one to link.

#### Scenario: Bundle release
- **WHEN** a Steam app's VNDB release covers two visual novels
- **THEN** the review row offers both and links the game to the one the user picks

### Requirement: Detect the game executable
The system SHALL propose an executable inside the install folder for each result and SHALL flag the proposal as uncertain when no candidate clearly matches the game. The user SHALL be able to choose another executable before adding.

#### Scenario: Clear match
- **WHEN** the install folder holds one game exe whose name matches the install folder name
- **THEN** that exe is proposed and not flagged

#### Scenario: Several candidates
- **WHEN** the install folder holds several exes and none matches the install folder name
- **THEN** the best candidate is proposed and the row is flagged so the user can check it

#### Scenario: Helper programs ignored
- **WHEN** the install folder holds uninstallers, redistributable installers or crash handlers
- **THEN** none of them is proposed

### Requirement: Review before adding
The system SHALL show the scan results as a list the user picks from, and SHALL add only the picked games.

#### Scenario: User picks a subset
- **WHEN** the scan returns five visual novels and the user picks two
- **THEN** only those two games are added to the library

### Requirement: Games already in the library
The system SHALL mark a result as already in the library when a game with the same Steam app id or the same VNDB visual novel exists, and SHALL NOT let the user add it again. Existing games SHALL NOT be changed by the import.

#### Scenario: Rescan after import
- **WHEN** a Steam game was imported earlier and the user scans again
- **THEN** the game is marked as already in the library and cannot be picked

#### Scenario: Same VN from another store
- **WHEN** the library already holds the same visual novel added by hand from a non-Steam copy
- **THEN** the Steam result is marked as already in the library and the existing game is left unchanged

### Requirement: Added games match a manual add
Each picked game SHALL be added through the same flow as a manual add linked to VNDB, so it gets the VNDB title, developer, description, release date and tags, and an automatic cover. The game SHALL also store its Steam app id and proposed or chosen executable.

#### Scenario: Import a picked game
- **WHEN** the user adds a picked Steam visual novel
- **THEN** the new library entry is linked to its VNDB entry, has a cover, and records the Steam app id and the chosen executable

#### Scenario: One game fails to add
- **WHEN** one of three picked games fails to add
- **THEN** the other two are added and the failed one is reported with its error

### Requirement: Steam app id survives library packages
A game's Steam app id SHALL be kept when the library is exported to a package and imported again. Packages made before this change SHALL still import.

#### Scenario: Export and import
- **WHEN** a library with an imported Steam game is exported and imported into an empty library
- **THEN** the imported game still has its Steam app id

#### Scenario: Older package
- **WHEN** a package created before this change is imported
- **THEN** the import succeeds and its games have no Steam app id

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
