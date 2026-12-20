# ADR-0027 — A Wireshark dissector for Spurwerk Link, generated from the protocol crate

> **Doc type:** Decision record — Accepted. Last reviewed: 2026-12-20.

- **Status:** Accepted on 2026-12-11 by @greluc; the sentence of rule 4 on the test ID superseded
  by [ADR-0042](0042-usb-identifiers-of-spurwerk-link-devices.md) rule 7 on 2026-12-20 (O-84)
- **Date:** 2026-12-11
- **Deciders:** @greluc
- **Related:** R-HW-20, R-HW-22 · O-12, O-84, O-85 · ADR-0004 · ADR-0016 · ADR-0019 · ADR-0025 ·
  ADR-0026

## Context

A Spurwerk Link frame (ADR-0026) is a header of our own, a CBOR body with integer keys and a
CRC-32C. Captured on USB (USBPcap on Windows, usbmon on Linux; Wireshark wiki, "CaptureSetup/USB",
checked 2026-12-11) or on a node chain, it shows in Wireshark as raw bytes. Wireshark's own CBOR
dissector (field name `cbor`, Wireshark 2.0.0 to 5.0.0) decodes a body, but shows the keys as
numbers.

Wireshark 5.0.0, the stable release on 2026-12-11, runs dissectors written in Lua 5.3 or 5.4 from
its plugin folders (Developer's Guide, chapter 12). Such a dissector can register in the dissector
tables `ethertype`, `usb.product`, `usb.bulk` and `usb.interrupt`, which Wireshark's Ethernet and
USB dissectors define. Most parts of Wireshark are GPL-2.0-or-later.

The protocol monitor (R-HW-20) shows what Spurwerk sends and receives. It does not show a USB
capture or the traffic between the nodes of a chain. Our own code is Rust only, and the user
guide's theme was its one exception (ADR-0019). Tools of development are not third-party programs
in the sense of ADR-0025 (rule 3). On 2026-12-11 @greluc chose a dissector that is generated in
this repository.

## Decision

We will generate a Wireshark dissector for Spurwerk Link from the protocol crate:

1. **Generated, never hand-written.** `cargo xtask` generates one Lua file per version of the
   specification from the message definitions in `spwk-link`, together with the CDDL (ADR-0026
   rule 14). It decodes the header (version, lane, sequence number, acknowledgement, destination
   node, length), checks the CRC-32C, and shows every message and field by name. It shows an
   unknown message or key as unknown and passes the body to Wireshark's CBOR dissector.
2. **Place and licence.** The file is checked in with the specification in `docs/spec/link/`,
   under `MIT OR Apache-2.0` with the marking of ADR-0004 rule 12, so that anyone who builds a
   Spurwerk Link device can use it.
3. **Format guard.** CI regenerates the file and compares it with the checked-in one, as for the
   CDDL. As a generated file it is outside the code-comment rules and is never edited by hand.
4. **Where it attaches.** It registers for the EtherType of the node chain (ADR-0026 rule 7, O-85)
   and for the USB vendor and product IDs of Spurwerk Link devices (O-84). It decodes the test ID
   1209:0001 only through one of its preferences, which is off by default, because other test
   devices share that ID.
5. **Encrypted traffic stays encrypted.** The dissector does not decrypt the Noise sessions over
   IP, and Spurwerk never writes session keys to a file. Traffic over IP is read in the protocol
   monitor (R-HW-20).
6. **Second exception to "our own code is Rust only".** The generated dissector is the second
   exception, next to the user guide's theme (ADR-0019); its generator is Rust in `xtask`. No
   Wireshark code is copied: the generator follows Wireshark's public documentation of its Lua
   interface.
7. **No new CI tool.** Wireshark is a development tool (ADR-0025 rule 3) and does not join the
   CI tool set (O-12). CI checks the generated file; @greluc checks once per specification version
   that recorded traffic decodes in Wireshark.

## Consequences

- `AGENTS.md` names the second exception to "our own code is Rust only". ADR-0019's statement
  that the theme is the one exception is superseded by this ADR.
- ADR-0026 rule 14 generates the dissector with the CDDL. M4 builds it, and the acceptance of M5
  adds the check of recorded traffic in Wireshark ([05](../plan/05-roadmap.md)).
- `docs/README.md` names the dissector in the `spec/` folder.
- Every change to the message definitions changes the dissector in the same commit, through the
  generator.
- A capture on a node chain needs an adapter for 10BASE-T1L at the computer and a point where the
  frames pass. That belongs to the device side, outside this repository.

## Alternatives considered

- **A hand-written Lua dissector** — it would drift from the specification with every change.
- **A compiled Wireshark plugin in C or Rust** — native code against Wireshark's C interface, built
  for each Wireshark version and platform.
- **No dissector, the protocol monitor only** — USB captures and chain traffic would stay raw
  bytes.
- **Exporting the Noise session keys for Wireshark** — a key on disk lets anyone who reads it drive
  the layout.
- **Running Wireshark (`tshark`) in CI** — a tool outside the minimal tool set of O-12.
- **Under `GPL-3.0-or-later` like the code** — device makers could not use it under the licence of
  the specification.
