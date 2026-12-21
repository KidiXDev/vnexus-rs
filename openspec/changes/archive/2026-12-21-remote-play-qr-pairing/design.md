# Design

## Context

`RemotePlay::start_pairing` asks `xenon-host` for a PIN (`startPairing`) and returns only `{pin, secondsLeft}`. The engine's `info` reply already carries `fingerprint`, `serverName`, `port` and `address`, and VNexus falls back to `lan_address()` when `address` is missing. On the phone, `StreamSession` asks for the PIN through a `PairingHandler`, and `XenonClient.connect` learns the engine fingerprint from the TLS handshake before it sends `Hello`. Paired PCs are stored by fingerprint in `TrustStore`.

## Goals / Non-Goals

**Goals:**
- Build the QR payload from data VNexus already has, with no Xenon change.
- Check the engine identity before any PIN is sent.

**Non-Goals:**
- Pairing without a PIN. The engine still runs SPAKE2, so the PIN stays the shared secret.
- A camera screen of our own.

## Decisions

### Link format

`vnexusplay://pair?h=<ip>&p=<port>&fp=<64 hex>&pin=<digits>&n=<url-encoded name>`

A custom scheme means the system camera app can open VNexus Play directly. Short parameter names keep the QR code at a low version, which makes it easier to scan from a monitor. JSON in the QR code was rejected because the camera app could not open it.

### Desktop rendering

The frontend builds the link, renders it with the `qrcode` npm package's `toString` as SVG, and shows it in an `<img>` as a `data:image/svg+xml` URL. The CSP already allows `data:` images, nothing is injected as raw HTML, and unlike `toDataURL` it needs no canvas, so it renders under jsdom in tests. `PairingCode` gains `fingerprint`, `serverName` and `port`, read from one `info` request right after `startPairing`. The address keeps coming from `RemotePlayStatus.address`, the source the dialog already uses.

### Phone scanning

Use the Google code scanner (`play-services-code-scanner`). It needs no camera permission and no camera UI of our own, and Google Play services delivers the scanner module the first time it is used. ZXing with CameraX was rejected as more code and an added permission. On a device without Play services, the action shows an error and PIN entry still works.

`MainActivity` gets an intent filter for `vnexusplay://pair`. Both entry points parse the link into one `PairingInvite(host, port, fingerprint, pin, name)` and navigate to the stream route with it.

### Verifying before the PIN

`ConnectRequest` gains an optional `expectedFingerprint`. `XenonClient.connect` checks it right after the TLS handshake and throws `EngineNotAuthenticated` before sending `Hello` when it differs. SPAKE2 would fail on a mismatch anyway, because both fingerprints are bound into the transcript, but only after the engine has counted a wrong attempt. Checking first saves the attempt and gives a clearer error. The `PairingHandler` returns the invite's PIN directly instead of showing `PinDialog`.

## Risks / Trade-offs

- [The QR code contains the PIN] → It carries the same secret the dialog already shows on the same screen. It is single-use, expires after 120 s and allows 5 attempts.
- [The LAN address guess picks the wrong adapter (VPN, virtual switch)] → The link's address is only where the phone tries first. The fingerprint check prevents connecting to the wrong PC, and the user can still type an address by hand.
- [No Google Play services] → The scan action fails with a message, and PIN pairing still works.
