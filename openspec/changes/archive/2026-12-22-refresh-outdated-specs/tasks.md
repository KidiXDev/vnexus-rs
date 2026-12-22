# Tasks

## 1. Phone input

- [x] 1.1 Add the controller layout with its defaults, storage and cursor speed. Verify with unit tests for the defaults, remapping while a button is held, one key on two buttons, a saved layout and bad saved values
- [x] 1.2 Add the on-screen PC keyboard. Verify on the emulator that keys, a long press, Ctrl and the Fn row send the right input
- [x] 1.3 Replace the keys menu with the input drawer. Verify on the emulator that its keys work, a remapped button works and the layout survives an app restart
- [x] 1.4 Describe the features in the VNexus Play README. Verify that `assembleDebug` and `testDebugUnitTest` pass
- [x] 1.5 On a phone with a real stream and controller, check the PC keyboard, LT and RT, a remapped button and the input drawer

## 2. Specs that fell behind

- [x] 2.1 Describe favorites, VNDB details, walkthrough translation, the Magpie switch and the exclusive fullscreen warning. Verify against `remote_play/companion.rs` and the Android client
- [x] 2.2 Describe how Steam games start and which cover they get. Verify against `session.rs`, `steam/client.rs` and `library/steam_covers.rs`
