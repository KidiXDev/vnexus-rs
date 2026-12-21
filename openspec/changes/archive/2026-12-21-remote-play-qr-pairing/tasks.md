# Tasks

## 1. Backend pairing info

- [x] 1.1 Add `fingerprint`, `server_name` and `port` to `PairingCode` in `models/remote_play.rs` and mirror them in `src/types/models.ts`, and verify `bun run typecheck` and `cargo test` pass
- [x] 1.2 In `RemotePlay::start_pairing`, read those fields from an `info` request after `startPairing`, and verify with a unit test that a sample `info` reply maps into `PairingCode`

## 2. Desktop QR code

- [x] 2.1 Add the `qrcode` package and a `pairingLink(code, address)` helper that URL-encodes the name, and verify a vitest case for the exact link string
- [x] 2.2 Render the QR image in `RemotePlayPairingDialog` next to the PIN, hidden when the address is unknown, and verify in `SettingsPage.test.tsx` that the image appears with an address and is absent without one

## 3. Phone scanning and links

- [x] 3.1 Add `PairingInvite.parse(uri)` in `data/` that rejects missing fields, a non-numeric port and a fingerprint that is not 64 hex characters, and verify a JVM unit test covers valid and invalid links
- [x] 3.2 Add the `vnexusplay://pair` intent filter to `MainActivity` and route an incoming link to the stream screen, and verify that `adb shell am start -d "vnexusplay://pair?..."` opens pairing
- [x] 3.3 Add `play-services-code-scanner` and a Scan QR Code action on `EnginesScreen` (QR format only), with an error message when the scanner is unavailable, and verify on a device that scanning the VNexus dialog starts pairing

## 4. Verify before PIN

- [x] 4.1 Add `expectedFingerprint` to `ConnectRequest` and check it in `XenonClient.connect` before sending `Hello`, and verify a unit test with a fake handshake fingerprint throws `EngineNotAuthenticated` without writing a frame
- [x] 4.2 Make `StreamSession` answer the pairing prompt with the invite's PIN, and verify `LiveEngineTest` pairs from an invite when `XENON_PIN` is set
- [x] 4.3 Document QR pairing and the link format in `mobile/vnexus-play/README.md`

## 5. Integration

- [x] 5.1 Run `bun run check` and `.\gradlew testDebugUnitTest`, then pair a phone by QR end to end and confirm the PC appears under Paired Devices

## Verification notes

- `bun run check` and Android `testDebugUnitTest` passed. The emulator exposed the Scan QR Code action, paired with the bundled Xenon host through a `vnexusplay://pair` deep link and displayed the host under Paired PCs.
- Physical QR scanning was waived by request.
