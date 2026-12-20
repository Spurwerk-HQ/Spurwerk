# ADR-0026 — Spurwerk Link, the protocol of the devices built for Spurwerk

> **Doc type:** Decision record — Accepted. Last reviewed: 2026-12-20.

- **Status:** Accepted on 2026-12-11 by @greluc; the last sentence of rule 1 superseded by
  [ADR-0031](0031-z21-and-jmri-backends-before-1-0.md) on 2026-12-18; the bullets of rule 16 on
  the DEB and RPM packages, the Flatpak's USB portal and O-84 superseded by
  [ADR-0042](0042-usb-identifiers-of-spurwerk-link-devices.md) on 2026-12-20 (O-84)
- **Date:** 2026-12-11
- **Deciders:** @greluc
- **Related:** R-HW-1, R-HW-2, R-HW-12 to R-HW-15, R-HW-20, R-HW-22, R-DEC-7, R-NF-13, R-SAFE-3,
  R-SAFE-8 to R-SAFE-11, R-SEC-2, R-SEC-4 · A5 · O-45, O-50, O-84, O-85 · ADR-0003, ADR-0004,
  ADR-0011, ADR-0016, ADR-0018, ADR-0025, ADR-0027

## Context

Before 1.0 Spurwerk drives real layouts only through devices built for it (ADR-0025): command
stations with DCC and RailCom, boosters, occupancy and RailCom detectors, accessory nodes and stop
inputs. A command station reaches its nodes over a chain of 10BASE-T1L links (IEEE 802.3cg), each
node with a switch that forwards Ethernet frames without its firmware; the computer reaches the
command station over USB or the LAN. The protocol between them must:

- carry everything the hardware abstraction offers (R-HW-1): track power and boosters per district,
  locomotives, accessories with commanded and reported state, occupancy, RailCom addresses per
  detector, DCC-A registration (R-DEC-7), programming, configuration, diagnostics and firmware
  updates;
- give the emergency stop a lane of its own that nothing delays (ADR-0011), and a heartbeat whose
  loss stops the layout (O-45: every 200 ms, a stop after 1 s without one);
- stay extensible without breaking older devices, and be implementable by others from a published
  specification (ADR-0016 rule 2, ADR-0004 rule 12);
- run in the firmware of a microcontroller without an allocator, and in the app under the
  workspace rules: no wire frames across crate boundaries (04 §3.1), no panics, fuzzed parsers
  (R-SEC-2, ADR-0018).

No open protocol covers RailCom detectors, DCC-A, booster state and a separate stop lane together:
LCC/OpenLCB has no standard for RailCom detectors, booster diagnostics or DCC-A in its list of
adopted standards, MQTT needs a broker, CANopen is bound to CAN, and the terms of BiDiB, LocoNet,
the Z21 and the ECoS protocols restrict reproduction or use (ADR-0021).

## Decision

We will drive the devices built for Spurwerk through **Spurwerk Link**, a protocol of our own:

1. **Scope.** Spurwerk Link connects Spurwerk to command stations, boosters, detectors, accessory
   nodes and stop inputs. One protocol reaches every node: a command station forwards messages to
   the nodes on its chain and enforces the safety rules there, for example that only it releases a
   stop. Before 1.0 it is the only hardware protocol (ADR-0025).
2. **Specification.** `docs/spec/link/` (ADR-0016 rule 2) under `MIT OR Apache-2.0` (ADR-0004
   rule 12): the text, a CDDL schema per version (RFC 8610, updated by RFC 9682), examples and test
   vectors. Version 0.1 is written in M4, before the crate's first release.
3. **Encoding.** CBOR (RFC 8949, STD 94); every message is a map with integer keys; test vectors
   use the deterministic encoding of RFC 8949 §4.2.1. Unknown keys are skipped, an unknown message
   kind is answered with "not supported", and a malformed frame is counted and dropped. The codec is
   our own code with fixed limits for length, count and nesting depth; no CBOR library.
4. **Versions and features.** The protocol version is major.minor. A minor version only adds
   optional keys, or messages behind a feature; a major version may break. A device lists its
   features, each with a version, and each feature maps to a capability descriptor of `hal`
   (R-HW-1). The frame header, the greeting, the device information and the firmware update stay
   the same in every major version, so that every Spurwerk version can identify and update every
   device. The protocol version is independent of the crate version; before 1.0 a version may
   change in place, from the release tag `v1.0.0` it is frozen (ADR-0016 rule 3).
5. **Frames.** A frame carries a header (protocol version, lane, sequence number, acknowledgement,
   destination node, length), a CBOR body and a CRC-32C, and is at most 640 bytes long. Up to that
   length CRC-32C detects every error of up to five bits (Hamming distance 6 for data words up to
   5243 bits, Koopman's CRC Zoo, checked 2026-12-11). A frame fits one USB bulk transfer, one
   Ethernet frame and one Noise transport message, so no transport splits it; longer content
   (address lists, firmware, logs) goes as several messages.
6. **Flow.** Commands set absolute states (speed, position, track power), carry a request ID and
   get an answer, so that a repeated command does no harm. The device announces how many
   unacknowledged commands it accepts on the main lane; the stop lane never counts against it.
   Telemetry is "last value wins" and may be dropped; state changes are not, and after a gap
   Spurwerk asks for a full image of the device's state. Every event carries the device's
   monotonic time, which Spurwerk maps to its own clock by an exchange of four timestamps.
7. **Lanes and transports.** Every transport has a main lane and a stop lane.
   - **USB:** one vendor-specific interface whose Microsoft OS descriptors report WINUSB, so that
     Windows loads its own driver without an INF file (Microsoft Learn, "WinUSB Device", page of
     2025-10-28, checked 2026-12-11); bulk endpoints for the main lane, interrupt endpoints for the
     stop lane; one frame per transfer.
   - **IP (Ethernet, later WLAN):** two TCP connections per session, one per lane, each a Noise
     session (rule 9) whose messages carry a 16-bit length prefix; one frame per Noise message.
     Discovery by mDNS with the service type `_spwk-link._tcp`, only while the connection dialog is
     open (D5, O-50).
   - **Node chain:** Ethernet frames without IP under the Local Experimental EtherType 88-B6 of
     IEEE Std 802 (IANA, "IEEE 802 Numbers", 2024-11-03, checked 2026-12-11); the stop lane in
     the switch's high-priority queue. The IETF calls 88-B6 a "playpen" value for development
     and experimentation (RFC 9542, Appendix B.1, checked 2026-12-11). It serves the closed
     chains of @greluc's own layouts; a registered identifier is chosen before devices are given
     to others (O-85, decided by @greluc on 2026-12-11).
8. **Emergency stop** (ADR-0011). The stop lane carries the stop, its acknowledgement with the state
   of every output, the release and the heartbeat. The latch thread sends the heartbeat every
   200 ms; a device stops after 1 s without one and stays latched (O-45). Spurwerk repeats a stop
   until it is acknowledged or the connection counts as lost. After a stop a device drops queued
   drive and track-power commands and refuses new ones until the release; the release is an
   explicit message after a user action, and track power returns only by a further command. A
   stop on the device itself (its stop loop, a button, a short circuit) is reported with its cause.
9. **Security.**
   - USB and node chains carry no cryptography: both need physical access to the layout.
   - Every IP connection runs `Noise_KK_25519_ChaChaPoly_SHA256` of the Noise Protocol Framework
     (revision 34, 2018-07-11, public domain, checked 2026-12-11): both sides know each other's
     static key from a pairing over USB. The computer keeps its private key in `store-secrets`.
   - The handshake and the transport are our own code in the protocol crate, built on the X25519,
     ChaCha20-Poly1305 and SHA-256 crates of the dalek and RustCrypto projects (candidates in 04
     §10, verified at source in M4). Tests check them against an independent Noise implementation
     used only as a development dependency, and the agent part of their security review runs in a
     session without the context in which they were written (05 §2).
   - A device accepts drive and track-power commands and the stop lane over IP only inside a
     session; without one its watchdog stops the layout (rule 8). A5 no longer covers these
     devices.
10. **Commands, not packets.** Spurwerk Link carries only commands the device knows: locomotives
    and functions, accessories, track power, programming on the programming track and on the main,
    DCC-A, configuration, diagnostics and firmware updates. It carries no raw DCC packets; a new
    DCC command needs a new firmware.
11. **DCC-A.** Spurwerk keeps the vehicle data and decides the addresses (R-DEC-7). A device reports
    every new decoder with its identity and waits; a known decoder gets its address at once from a
    table that Spurwerk stores in the device.
12. **Firmware update.** Spurwerk sends a firmware image that the user chose, in pieces, to the
    device's free partition, only while the stop is latched and track power is off. The device
    checks the image's signature before it activates it, starts it on trial and falls back to the
    old image when the new one does not confirm itself. Spurwerk holds no signing key and fetches
    no firmware on its own.
13. **Crates.**
    - **`link` (`spwk-link`), kind `protocol`, layer 0:** `#![no_std]`, no allocator, no I/O, no
      dependency on another crate of the workspace, `unsafe_code = forbid` and the workspace lints.
      It holds the message types, the codec and the frame codec with their limits, the version and
      feature types, the Noise handshake, and the state machines of the session, the stop lane and
      the firmware update. CI builds it for `wasm32-unknown-unknown` and for
      `thumbv8m.main-none-eabihf`.
    - **`backend-link`, kind `backend`, layer 3:** translates between Spurwerk Link and `hal` and
      nothing else, with the protocol monitor (R-HW-20); its priority lane writes the stop lane.
    - **`link-device-sim`, kind `connection`, layer 3:** a Spurwerk Link device in memory. It
      serves the protocol over an in-memory connection and drives whatever `hal` implementation
      `app` gives it by constructor, in M4 the virtual layout. `backend-link` and the conformance
      suite run against it unchanged.
    - **`link-conformance`, kind `support`, layer 3:** the conformance suite (greeting, versions
      and features, stop, heartbeat and watchdog, reconnect, firmware update, limits). It runs in
      CI against `link-device-sim` and, from M5, against a device through `SPWK_HARDWARE_TEST` with
      @greluc's yes per run.
    - Fuzz targets for the frame decoder, the message decoder and the session state machine
      (ADR-0018). Devices that use the same crate are covered by the same fuzzing.
    - Types of a `protocol` crate cross crate boundaries only into `backend-link`,
      `link-device-sim`, `link-conformance` and the fuzz targets: the one exception to "no wire
      frames cross a crate boundary" (04 §3.1). The architecture test checks it (07 §2.2).
    - There is no separate Link tool: from M5 the app with `backend-link` and its protocol monitor
      is the counterpart of a device.
14. **Format guard.** `cargo xtask` generates the CDDL of a version from the message definitions in
    `spwk-link` and compares it with the checked-in CDDL (ADR-0016 rule 3, applied to CBOR); every
    test vector is decoded and re-encoded byte for byte. The Wireshark dissector is generated and
    checked the same way (ADR-0027).
15. **Publication.** `spwk-link` is published on crates.io under `GPL-3.0-or-later` (ADR-0016
    rule 8), so that device firmware can depend on it; before 1.0 as `0.x`, each version through a
    tag @greluc creates. It depends on no other crate of the workspace and is published alone. The
    name was free on crates.io on 2026-12-11.
16. **USB on the computer.** `transport` reaches Spurwerk Link devices through `nusb` (candidate,
    04 §10): on Windows as a WinUSB device, on macOS without any setup, on Linux through a udev
    rule.
    - The DEB and RPM packages install one udev rule that gives the logged-in user access to the
      USB IDs of Spurwerk Link devices, and nothing else (R-NF-13); removing the package removes it.
    - The Flatpak lists those IDs as its only enumerable devices for the USB portal of
      xdg-desktop-portal (Flatpak 1.15.11 or later, docs.flatpak.org, checked 2026-12-11). The
      portal asks the user once per device and hands it over as a file descriptor, which `nusb`
      0.2.9 opens with `Device::from_fd`. The portal opens the device file with the user's rights,
      so the rule is needed here too.
    - For the Flatpak and the AppImage the app and the user guide show the rule and the command
      that installs it.
    - The USB IDs of devices that leave the developer's bench are O-84; in-house prototypes use
      the test ID 1209:0001 of pid.codes, which the packages do not list.

## Consequences

- One specification, one parser with its fuzz targets, one monitor and one conformance suite for
  every device from the command station to the last node. Updates of the nodes take the same path.
- The project writes and maintains its own codec and its own Noise handshake. Both need tests at
  every limit and an independent review; the crypto primitives stay external and widely used.
- Device firmware changes the protocol only through published versions of `spwk-link`, and each
  release of the crate is permanent on crates.io.
- M4 builds the specification 0.1, `spwk-link`, `link-device-sim` and `link-conformance`; M5 builds
  `backend-link`, USB and TCP with Noise in `transport`, the pairing over USB, the udev rule and
  the Flatpak's USB portal ([05](../plan/05-roadmap.md)).
- The data-flow inventory gains data categories for D1 (04 §9.3), all chosen by @greluc with the
  protocol: the computer's public key at pairing, device configuration, the DCC-A table of decoder
  identities and addresses, and firmware images the user chose.
- New requirement R-HW-22; R-HW-15, R-SEC-4, R-NF-13 and A5 change; 04 §3, §5, §9, §10 and §11
  and 07 §2.2 and §3.1 name the new crates and the `protocol` kind.
- The device side of the protocol (firmware, boards, signature of images) is outside this
  repository; what Spurwerk needs from a device is in the specification.

## Alternatives considered

- **LCC/OpenLCB, MQTT or CANopen as the base** — none covers RailCom detectors, DCC-A, booster state
  and a stop lane; MQTT needs a broker, CANopen needs CAN. Kept as sources of ideas: the
  three-valued state of a report, self-describing configuration.
- **postcard** — smaller, but not self-describing, and compatibility between schema versions is
  left to the user. **Protocol Buffers** — a code generator at build time.
- **A CBOR library** (`minicbor` under BlueOak-1.0.0, `cbor4ii`) — @greluc chose our own codec,
  with its limits in our code and no licence question.
- **USB as a serial port (CDC-ACM)** — one byte stream, so a stop waits behind buffered data.
- **TLS over IP** — the device would be the server, and no TLS server without an allocator could be
  confirmed for the microcontroller. **Noise through `snow`** — needs an allocator without `std`.
  **Noise through `clatter`** — no formal audit by its own account.
- **IP without encryption, or encryption that can be switched off** — anyone on the LAN could
  drive; one wrong setting opens the layout.
- **Raw DCC packets** — would bypass the state the device keeps per locomotive and its locks after
  a stop.
- **The virtual layout speaking Spurwerk Link itself** — wire frames in layer 2 and a simulation
  bound to the protocol.
- **A separate Link tool before M5** — @greluc chose none; protocol errors of a device show from M5.
- **Publishing every change automatically from CI** — a permanent release without @greluc's yes.
