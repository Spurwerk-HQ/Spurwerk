# ADR-0042 — USB identifiers of Spurwerk Link devices

> **Doc type:** Decision record — Accepted. Last reviewed: 2026-12-20.

- **Status:** Accepted on 2026-12-20 by @greluc (O-84). It supersedes the bullets of ADR-0026
  rule 16 on the DEB and RPM packages, the Flatpak's USB portal and O-84, the USB portal in
  ADR-0014 rule 3, and the sentence of ADR-0027 rule 4 on the test ID
- **Date:** 2026-12-20
- **Deciders:** @greluc
- **Related:** R-HW-20, R-HW-22, R-NF-13 · O-84, O-85 · ADR-0014 · ADR-0015 · ADR-0016 ·
  ADR-0026 · ADR-0027 · [04](../plan/04-architecture.md) §8, §10 ·
  [05](../plan/05-roadmap.md) M4, M5 ·
  [research](https://github.com/Spurwerk-HQ/Spurwerk/blob/research/usb-ids-spurwerk-link/docs/research/usb-ids-spurwerk-link.md)

## Context

ADR-0026 rule 16 reaches Spurwerk Link devices over USB through `nusb`: on Linux through one udev
rule in the DEB and RPM packages, and in the Flatpak through the USB portal of
xdg-desktop-portal, listing the devices' USB IDs. It left those IDs to O-84; prototypes on the
developer's bench use the test ID 1209:0001 of pid.codes, which the packages do not list. Today
only the command station has a USB port to the computer; nodes are reached over its node chain.

The research of O-84 (branch `research/usb-ids-spurwerk-link`, never merged, every source read on
2026-12-20, nothing tested on a machine) found:

- **pid.codes** (vendor ID 0x1209) gives a product ID free of charge, by pull request, also to an
  individual. A device with a board and firmware must publish both, the board under an
  open-source hardware licence and the firmware under an open-source licence; a request for
  several product IDs may need a justification. Recent requests were merged 17 to 41 days after
  they were opened. Its test IDs 1209:0001 to 1209:0010 are for testing in-house only, never on a
  device that is redistributed, sold or manufactured, and code and configuration that name them
  should warn that they are not unique.
- **Raspberry Pi** assigns product IDs under its vendor ID 0x2E8A through a form that asks for a
  legal company name and mentions conditions it does not list. Its list names the RP2040 as the
  silicon USB-IF's permission covers; its documentation names the RP2040 and the RP2350. A device
  using standard class drivers may share one of its product IDs and be told apart by its strings.
- **USB-IF** sells a vendor ID for US$6,000, or with membership at US$5,000 a year, to a company.
- **udev** matches a device by vendor and product ID or by its strings. **The Flatpak USB portal**
  filters by vendor ID, by vendor and product ID or by device class, never by a string; its first
  stable releases are Flatpak 1.16.0 (ADR-0026 names the development release 1.15.11) and
  xdg-desktop-portal 1.20.0, and it needs a desktop backend with the USB interface. Its
  documentation states that `--device=all` and `--device=usb` do not influence it: the list
  limits what the portal enumerates, not what an app with `--device=all` can open. The portal
  opens the device with the user's rights, so the udev rule is needed in either case.

The Flatpak keeps `--device=all` for stop devices, game controllers and serial ports (ADR-0014
rule 3). Whether the hardware built for Spurwerk is published is not decided yet.

## Decision

We will:

1. **Give a Spurwerk Link device that leaves the developer's bench a product ID of pid.codes**
   under its vendor ID 0x1209, one per device kind. A device leaves the bench only once the board
   and firmware of its kind are published under an open-source hardware licence and an
   open-source licence, as pid.codes requires; @greluc then requests the product ID. No route
   through Raspberry Pi, USB-IF or a shared product ID is taken.
2. **Keep devices on the developer's bench on the test IDs of pid.codes,** one per device kind,
   the command station on 1209:0001. Firmware and configuration that name a test ID say beside it
   that the ID is not unique.
3. **Send nothing to a USB device before its descriptors identify it.** `transport` first reads
   the device's descriptors with standard requests; only a device whose interface matches the
   Spurwerk Link interface that the specification describes gets the greeting of ADR-0026 rule 4.
   Version 0.1 of the specification fixes these descriptors (M4).
4. **Reach the test IDs only through a setting,** among the connection settings and off by
   default: it admits the whole range 1209:0001 to 1209:0010, says when switched on that these IDs
   are not unique and shows the udev rule for them. Without it the app reaches only the product IDs
   of rule 1.
5. **Install the udev rule from the first release after a product ID of rule 1 exists.** The DEB
   and RPM packages then install one rule that gives the logged-in user access to exactly those
   product IDs (`uaccess`), under a file name that udev reads before `73-seat-late.rules`, which
   applies the tag (checked in M5); it never names a test ID. Until then they install no udev
   rule, and the app and the user guide show the rule, as they do for the Flatpak and the
   AppImage.
6. **Open devices in the Flatpak directly,** through `--device=all` as in the other Linux formats,
   without the USB portal and without a `--usb` list. If a later decision narrows the Flatpak's
   device permissions, the USB portal returns with the product IDs of rule 1 as its list. M5
   checks that `nusb` enumerates the devices and notices them being plugged in and out inside the
   sandbox.
7. **Let the Wireshark dissector of ADR-0027 register for the product IDs of rule 1,** and decode
   the test IDs 1209:0001 to 1209:0010 only through its preference, which is off by default.

## Consequences

- No product ID exists before the hardware is published, so a release before then ships no udev
  rule and reaches only devices on the test IDs behind the setting of rule 4. Spurwerk Link
  devices that others build with IDs of their own are reached after 1.0, with a decision then on
  how the user adds an ID.
- pid.codes allows its test IDs while testing in-house; devices that stay with the developer and
  run the developer's own layouts use them beyond testing, which its text does not name, but they
  are never passed on, sold or manufactured for others. The descriptor check of rule 3 and the
  handshake of ADR-0026 keep another device with the same test ID out.
- A frame never reaches a device that merely shares a vendor and product ID with a Spurwerk Link
  device.
- Each device kind is told apart by its product ID before any message, and each needs its own
  request to pid.codes.
- The Flatpak's USB access depends on no host portal or desktop backend, and the Linux formats
  share one code path; the udev rule is still needed in the Flatpak, as in the AppImage.
- The registered EtherType for devices given to others stays with O-85.
- R-NF-13 and M5 change accordingly; 04 §8 and §10 drop the USB portal.

## Alternatives considered

- **A product ID from Raspberry Pi under 0x2E8A** — not chosen by @greluc: its form asks for a
  company, its conditions are not published, and its list and documentation differ on the RP2350.
- **A shared Raspberry Pi product ID told apart by strings** — rejected: it is meant for standard
  class drivers, a Spurwerk Link device has a vendor-specific interface, and a rule that matches a
  string matches every device that reports it.
- **A vendor ID of our own from USB-IF** — not chosen by @greluc: US$6,000, or US$5,000 a year,
  and assigned to a company.
- **One product ID for every device kind** — not chosen by @greluc, who wants the kind visible in
  the ID.
- **All bench devices on 1209:0001** — not chosen by @greluc: the bench uses the scheme of rule 1.
- **Sending the greeting to every device with a known ID** — rejected: test IDs are shared, and a
  frame to another device may set something off there.
- **A udev rule with the test IDs in the packages** — rejected: it would give every logged-in user
  access to every device on those IDs.
- **User-added IDs before 1.0, or the test IDs through an environment variable** — not chosen by
  @greluc: devices of others after 1.0, and the test IDs through a setting that also serves the
  developer's own layouts with the installed app.
- **The USB portal in the Flatpak, alone or with a direct fallback** — not chosen by @greluc: with
  `--device=all` its list narrows nothing, it needs xdg-desktop-portal 1.20.0 or later with a USB
  backend on the host, which the minimum platforms were not checked for, and a fallback is a second
  path to test.
