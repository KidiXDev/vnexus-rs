# Proposal

## Why

Visual novels bought on Steam have to be added one by one today, by browsing to each exe and searching VNDB by hand. Steam already records every installed game on disk, and VNDB lists Steam app ids on its release entries, so VNexus can find installed Steam VNs on its own and add them already linked to VNDB.

## What Changes

- Find the Steam install folder and all Steam library folders on their own, with no setup.
- List installed Steam apps and keep only the ones VNDB confirms as visual novels (a VNDB release links to the Steam app id). Other games and software are dropped.
- Show a review list where the user picks which VNs to add. Each row shows the matched VNDB entry and the exe VNexus will launch. Rows the library already holds are marked and cannot be picked again.
- Add the picked games through the normal create flow, so they get the VNDB overview, cover, tags and walkthrough lookup the same way a manual add does.
- Remember each game's Steam app id. Rescans skip games already imported, and launch uses the id.
- Launch Steam games so playtime tracking, idle detection, Locale Emulator, the translator and Magpie scaling keep working as they do for any other game. Steam is started first when it is not running.
- Out of scope: owned but uninstalled games, importing Steam's own playtime, launching through `steam://` URLs, and non-Steam stores.

## Capabilities

### New Capabilities

- `steam-library-import`: finding the Steam install, reading installed apps, verifying them as visual novels through VNDB, the review list and adding picked games to the library.
- `game-launch`: how VNexus starts a game and keeps tracking it. This change adds the behavior for games that came from Steam.

### Modified Capabilities

(none)

## Impact

- Backend: new `steam` module (registry lookup, VDF/ACF parsing, exe detection), a batched release lookup in `vndb.rs`, a new `scan_steam_library` command, and Steam environment handling in `session.rs`.
- Data: new nullable `steam_app_id` column (schema version 7) mirrored in `GameInput`, `GameDetail`, `src/types/models.ts` and `src/lib/games.ts`. `.vnxpkg` packages carry it as an optional field, so version 2 and 3 packages still import.
- Frontend: an Import from Steam entry on the Add Game page and a review dialog that calls the existing `create_game` for each picked game.
- Network: only Steam app ids are sent to VNDB, through the existing rate limiter.
- No new dependencies.
