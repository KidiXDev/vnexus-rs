# remote-play-pairing Specification

## Purpose

Defines how a phone running VNexus Play becomes a trusted device for a VNexus PC, by typing a PIN or by scanning a QR code, and how the phone verifies the PC's identity while it pairs.

## Requirements

### Requirement: Pairing dialog shows a QR code
While a pairing window is open, the VNexus Pair Device dialog SHALL show a QR code next to the PIN. The QR code SHALL encode a `vnexusplay://pair` link that carries the PC's LAN address, stream port, engine certificate fingerprint, the current PIN and the PC's name.

#### Scenario: Pairing window opens
- **WHEN** the user chooses Pair Device in Remote Play settings
- **THEN** the dialog shows the PIN, the countdown and a QR code whose link contains the same PIN and the engine's 64-character fingerprint

#### Scenario: Address unknown
- **WHEN** the PC's LAN address cannot be determined
- **THEN** the dialog shows the PIN without a QR code

### Requirement: Phone scans a pairing QR code
VNexus Play SHALL offer a Scan QR Code action on the PCs screen, and SHALL also handle a `vnexusplay://pair` link opened from another app such as the system camera. A valid link SHALL start a connection to the address and port it names, using the PIN it carries, with no PIN prompt.

#### Scenario: Scan from the app
- **WHEN** the user taps Scan QR Code and scans the code shown by VNexus
- **THEN** the phone connects to that PC and pairs without asking for the PIN

#### Scenario: Link opened from the camera app
- **WHEN** the user scans the code with the system camera and opens the link
- **THEN** VNexus Play opens and pairs with that PC

#### Scenario: Not a pairing code
- **WHEN** the scanned code is not a valid `vnexusplay://pair` link
- **THEN** the phone shows an error and does not connect

### Requirement: Phone verifies the PC before sending the PIN
When pairing from a QR code, the phone SHALL compare the certificate fingerprint the PC presents during the TLS handshake with the fingerprint in the code before it sends any pairing message. On a mismatch it SHALL close the connection and report that the PC could not prove its identity.

#### Scenario: Fingerprint matches
- **WHEN** the PC's certificate fingerprint equals the fingerprint in the QR code
- **THEN** pairing proceeds and the PC is saved as trusted after pairing succeeds

#### Scenario: Fingerprint differs
- **WHEN** the PC presents a certificate whose fingerprint differs from the QR code
- **THEN** the phone closes the connection without sending the PIN, and the PC's remaining PIN attempts are unchanged

### Requirement: PIN pairing remains available
Pairing by typing the PIN SHALL keep working for PCs found by discovery or added by address, with the same security rules as before.

#### Scenario: Pair without a camera
- **WHEN** the user connects to an unpaired PC from the PCs list
- **THEN** the phone asks for the PIN as before
