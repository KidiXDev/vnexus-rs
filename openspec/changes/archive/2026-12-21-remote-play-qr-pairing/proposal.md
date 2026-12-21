# Proposal

## Why

Pairing VNexus Play today means reading a 6-digit PIN off the PC, and on networks that block UDP broadcast it also means typing the PC's IP address by hand. A QR code can carry the address, port, PC identity and PIN in one scan. It also lets the phone check that it reached the right PC before it uses up a PIN attempt.

## What Changes

- The Pair Device dialog in VNexus shows a QR code next to the PIN. The code encodes a `vnexusplay://pair` link with the PC's LAN address, port, engine certificate fingerprint, PIN and name.
- `remote_play_start_pairing` returns the engine fingerprint, server name and port along with the PIN, so the frontend can build the link.
- VNexus Play gets a Scan QR Code action on the PCs screen, and it opens `vnexusplay://pair` links scanned by the phone's own camera app.
- When pairing from a QR code, the phone compares the PC's certificate fingerprint with the one in the code before it sends the PIN. On a mismatch it stops and shows an error, and no PIN attempt is used.
- PIN entry by hand and Add by Address stay as they are.
- No change to Xenon or its wire protocol.

## Capabilities

### New Capabilities

- `remote-play-pairing`: how a phone becomes a trusted device for a PC, by PIN or by QR code, and how the phone verifies the PC's identity while pairing.

### Modified Capabilities

None.

## Impact

- Backend: `src-tauri/src/remote_play.rs` (`start_pairing` reads `fingerprint`, `serverName` and `port` from the engine's `info`), `models/remote_play.rs` (`PairingCode`), mirrored in `src/types/models.ts`.
- Frontend: `RemotePlayPairingDialog.tsx` renders the QR code. New dependency: the `qrcode` npm package (SVG data URL, allowed by the existing `data:` image CSP).
- Android: `EnginesScreen`, `StreamSession` / `XenonClient` (expected fingerprint and preset PIN), `AndroidManifest.xml` (link intent filter), new dependency `com.google.android.gms:play-services-code-scanner`.
- Docs: `mobile/vnexus-play/README.md`.
