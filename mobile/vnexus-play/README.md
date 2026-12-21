# VNexus Play

Android client for VNexus Remote Play. It finds PCs running VNexus on the local network, pairs with a PIN and streams the running game with touch and keyboard input, using the [Xenon](https://github.com/KidiXDev/xenon) wire protocol (version 2).

Kotlin, Jetpack Compose with Material 3, minSdk 29.

## Build

```powershell
.\gradlew assembleDebug
.\gradlew testDebugUnitTest
```

`LiveEngineTest` runs only when `XENON_PIN` is set. It pairs with a running `xenon-host` (`XENON_HOST`, default `127.0.0.1`, and `XENON_PORT`, default `48010`) and checks that a keyframe arrives.

## Layout

```
app/src/main/kotlin/com/kidixdev/vnexusplay/
  xenon/       wire protocol, TLS client, SPAKE2 pairing (plain JVM, no Android APIs)
  data/        discovery, paired PCs, device identity (Android Keystore)
  stream/      session, H.264 decoder, PCM audio, key mapping
  ui/          theme, navigation and one package per screen
```

## Protocol notes

- TLS 1.3 with a client certificate. The key lives in the Android Keystore, and the certificate's SHA-256 is the device fingerprint the PC stores.
- A PC that skips pairing is accepted only if its certificate fingerprint was saved after an earlier pairing.
- Pairing is SPAKE2 over Ed25519 (compatible with the Rust `spake2` 0.4 crate), bound to both certificate fingerprints. `PairingTest` checks it against vectors produced by the Rust crate.
- Discovery broadcasts `XENON-DISCOVER` to UDP port 48011. Networks that block broadcast need Add by Address.
