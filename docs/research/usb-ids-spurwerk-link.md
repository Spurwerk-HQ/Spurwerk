# USB vendor and product IDs for Spurwerk Link devices (O-84)

> **Doc type:** Historical record — research findings for the ticket https://github.com/Spurwerk-HQ/Spurwerk/issues/172; kept on a research branch, never merged. Last reviewed: 2026-12-20.

## Question

Under which current terms do pid.codes (vendor ID 0x1209) and Raspberry Pi (product IDs under its vendor ID 0x2E8A) assign a USB product ID to an open-source project? Which silicon does the Raspberry Pi permission cover today: the RP2040 only, or the RP2350 family too? What does each route require of the device, its firmware and its descriptors, and what do the pid.codes test IDs allow? What does a vendor ID of one's own from USB-IF cost and require, and may a product ID be used without one? Can a udev rule and the Flatpak's USB portal match each kind of ID, by vendor and product ID or by the product or manufacturer string, and which versions of xdg-desktop-portal and Flatpak carry the portal?

Starting point: O-84, ADR-0026 rule 16 and ADR-0014 rule 3 as on `main` on 2026-12-20. Every source below was read on 2026-12-20. Nothing was tested on a machine.

## Answer (short)

- **pid.codes (0x1209).** Free, by a pull request to its GitHub repository; individuals may apply. The project needs a public repository with a LICENSE file. A device with both a board and firmware must publish both, the board under a recognised open-source hardware licence and the firmware under a recognised open-source licence; a project with only one of them may be asked to justify its own PID. There is no rule on the descriptor strings. Recent requests were merged 17 to 41 days after they were opened, and 155 requests are open.
- **pid.codes test IDs 0x0001 to 0x0010.** For in-house testing only, never on a device that is passed on, sold or manufactured. Code and configuration that name them should warn that they are not unique.
- **Raspberry Pi (0x2E8A).** A web form, then the entry in a public list. No fee and no open-source condition are stated, and nothing on descriptors.
  - The form asks for a legal company name and address, the expected annual use of RP2040 devices and a production start date. It mentions "certain conditions" without naming them.
  - Silicon: the list's own text, unchanged since 2021, names the RP2040 only. Raspberry Pi's documentation names the RP2040 and the RP2350, and the list holds at least 28 products named after RP2350 boards.
  - A device that uses standard class drivers can share a Raspberry Pi product ID and be told apart by its manufacturer, product and serial strings.
- **USB-IF.**
  - A vendor ID costs US$6,000, or comes with membership at US$5,000 a year.
  - The logo licence (US$3,500 per two-year term for non-members) needs a vendor ID, compliance testing and a listing on the Integrators List.
  - Vendor and product IDs are for the assignee's sole use. Anyone else needs USB-IF's prior written approval, given through the ID holder. USB-IF offers no product ID on its own.
- **udev** can match every route by vendor and product ID and also by the product or manufacturer string, with glob patterns.
- **The Flatpak USB portal** filters only by vendor ID, by vendor and product ID, by device class or by "all"; it cannot match a string.
  - The app receives the strings of the devices it may see, so it can choose among them, but the permission cannot be narrowed by a string.
  - Flatpak's `--usb` came in 1.15.11 (a development release); the first stable release is 1.16.0, the current one 1.18.6.
  - xdg-desktop-portal's USB portal came in 1.19.1 (a development release); the first stable release is 1.20.0, the current one 1.22.2. It needs a desktop backend with the USB interface; the GNOME and KDE backends have one.

**Trade-offs, for the later grilling (no recommendation):**

| Route | For | Against |
|---|---|---|
| pid.codes product ID | No fee; a unique ID; udev and the portal match it by `vnd`+`dev` | Board and firmware must be published under open licences; a queue of weeks; not endorsed by USB-IF, which pid.codes says lists its vendor ID as obsolete |
| Raspberry Pi product ID | No fee stated; no open-source condition; a unique ID matched like the one above | Tied to Raspberry Pi silicon; the form asks for a legal company name; the list's text and the documentation differ on the RP2350; the "certain conditions" are not published |
| Raspberry Pi shared product ID plus strings | No application | udev must match strings, which the firmware sets and nobody registers; the portal can only enumerate the shared ID, that is every device that uses it |
| Own vendor ID from USB-IF | One's own ID space for every product, with no third party | US$6,000, or US$5,000 a year; assigned to a company |

## Findings

### 1. The routes side by side

| | pid.codes PID under 0x1209 | pid.codes test PIDs 1209:0001 to 1209:0010 | Raspberry Pi PID under 0x2E8A | Raspberry Pi shared PID plus strings | Own vendor ID from USB-IF |
|---|---|---|---|---|---|
| **Conditions** | Public source repository with a LICENSE file. Board design (schematics and layout) and firmware under recognised open-source hardware and open-source licences if the device has both; a project with only one of them may be asked for a justification ([howto](https://pid.codes/howto/), changed 2026-02-12) | In-house tests only; never on a device that is redistributed, sold or manufactured; code and configuration naming them should warn that they are not unique ([1209/0001](https://pid.codes/1209/0001/), identical pages up to 0010) | None published. The form speaks of "certain conditions" without listing them ([form](https://docs.google.com/forms/d/e/1FAIpQLSeaAkcxVD5xSgf-vFdZe7URqDeUhAo9Vx-17YZgtpXpeTHpVQ/viewform)) | None; Raspberry Pi suggests this route when standard class drivers (CDC, HID) are used ([usb-pid README](https://github.com/raspberrypi/usb-pid/blob/main/Readme.md), main at `a9d68e64ff7f`, 2026-12-15) | Membership or a vendor-ID purchase; the logo needs compliance testing and the Integrators List ([getting a vendor ID](https://www.usb.org/getting-vendor-id), [logo licence](https://www.usb.org/logo-license)) |
| **Who applies, and how** | Anyone; an individual may name themselves as the organisation. Fork the repository, add the organisation page and `1209/<PID>/index.md` with `title`, `owner`, `license`, `site`, `source`, open a pull request ([howto](https://pid.codes/howto/)) | Nobody; free to use within the limits | A company: the form requires a legal company name, company address and contact. Reserve before launch, then add the entry by pull request, or lose the allocation ([README](https://github.com/raspberrypi/usb-pid/blob/main/Readme.md)) | Nobody | A company ([members](https://www.usb.org/members), [VID policy](https://www.usb.org/usb-if-policy-regarding-vendor-id-numbers-vids)) |
| **Cost** | None; pid.codes takes no income from users ([FAQ](https://pid.codes/faq/)) | None | None stated in the README or the form | None | US$6,000 for the vendor ID; or membership at US$5,000 a year with a vendor ID if none was assigned; logo licence US$3,500 per two-year term for non-members ([getting a vendor ID](https://www.usb.org/getting-vendor-id)) |
| **Silicon** | Any | Any | The README names the RP2040; the documentation names the RP2040 and the RP2350 (section 3) | Raspberry Pi's permission rests on its own silicon (section 3); nothing read covers its IDs on other chips | Any |
| **Descriptor strings** | No rule. The directory `title` should be a name one would want to see in Device Manager or dmesg, but that is the listing, not a descriptor rule | No rule | No rule; the form asks for a short product name and description for the public table | The device is told apart by iManufacturer, iProduct and iSerial | No rule found on the pages read |
| **Others building the device** | Not stated. The test-PID text forbids manufactured devices only for the test IDs | Forbidden | Not stated | Not applicable | Others may use the IDs only with USB-IF's prior written approval ([VID policy](https://www.usb.org/usb-if-policy-regarding-vendor-id-numbers-vids)) |
| **Turnaround** | 8 most recent merges: 17 to 41 days from opening; 155 requests open, the oldest from 2026-07-07 ([pull requests](https://github.com/pidcodes/pidcodes.github.com/pulls)) | Immediate | Not stated; the list was last extended on 2026-12-15 | Immediate | Not stated |
| **udev rule matches** | `idVendor` and `idProduct` (section 5) | The same, but only in-house | `idVendor` and `idProduct` | `idVendor`, `idProduct` and `product` or `manufacturer`, with glob patterns | `idVendor` and `idProduct` |
| **Flatpak USB portal matches** | `vnd:1209+dev:<PID>` (section 6) | The same, but only in-house | `vnd:2e8a+dev:<PID>` | Only `vnd:2e8a+dev:<shared PID>`, which admits every device using that ID; the app then sees the strings and can choose | `vnd:<VID>` or `vnd:<VID>+dev:<PID>` |

### 2. pid.codes

Sources: the site and its repository [pidcodes/pidcodes.github.com](https://github.com/pidcodes/pidcodes.github.com), branch `master`, last pushed 2026-12-17; the site is built from it.

- **Prerequisites** ([howto](https://pid.codes/howto/), file last changed 2026-02-12 in commit `64ee9226bd1e`, "Clarify source files and licensing requirements"):
  - The repository must be public and hold modifiable board design files and/or source code of a USB device.
  - Both must be under a recognised open-source or open-source hardware licence, with a LICENSE file in the repository. The page points to OSHWA's Open Source Hardware Definition.
  - A project with both hardware and software must license both: the hardware under an OSHW licence and the software under an OSS licence. A project with only one of them may be asked why it needs a PID rather than leaving it to end users to request their own.
  - The `source` field must lead to the source of the device, which includes both PCB designs and firmware; it need not be on GitHub.
  - A request that does not meet the prerequisites will be rejected; requests for several PIDs may need a justification.
- **Process:** an organisation page under `org/` (an individual may use their own name), then `1209/<PID>/index.md` with `title`, `owner`, `license` (a valid open-source licence), `site` and `source`. The PID is chosen freely from unused numbers; 0x0000 to 0x0FFF are reserved for common tasks such as testing and generic CDC devices, and 0x1000 to 0x1FFF for the vendor ID's original owner ([VID 1209](https://pid.codes/1209/)). PIDs go to the earliest pull request ([FAQ](https://pid.codes/faq/)).
- **Validation:** a CI job checks the file layout, the owner page and the keys `title` and `license`, and refuses new IDs in the reserved ranges ([validate_pids.py](https://github.com/pidcodes/pidcodes.github.com/blob/master/test/validate_pids.py)). The licence itself is checked by the reviewer.
- **FAQ** ([faq](https://pid.codes/faq/), changed 2021-01-20):
  - An unreleased project can get a PID once a repository with its work exists; pid.codes may point it to a test PID instead.
  - A project that later stops being open keeps its PID but gets no further ones.
  - pid.codes is not supported or endorsed by USB-IF. It says its vendor ID was obtained from USB-IF by a company that has since ceased trading, before USB-IF's terms forbade sublicensing or transfer.
  - For closed projects it points to the PID programmes of microcontroller vendors.
- **About** ([about](https://pid.codes/about/), changed 2023-01-10): pid.codes states that USB-IF lists its vendor ID as obsolete and invalid on USB-IF's developer page. The same page quotes US$5,000 for a vendor ID; USB-IF's current price is US$6,000 (section 4).
- **Test PIDs.** 1209:0001 to 1209:0010 (sixteen IDs) carry identical pages, licence "any" ([1209/0001](https://pid.codes/1209/0001/)):
  - anyone may use them while testing in-house;
  - they "MUST NOT be used on any device that will be redistributed, sold, or manufactured";
  - source code and configuration that name them should warn that they are not unique and not for use outside test environments.
- **Product and manufacturer strings:** no rule.
- **Use by others who build the design:** no statement on whether third parties may build and sell an open design under its assigned PID.

### 3. Raspberry Pi

- **The list** ([raspberrypi/usb-pid README](https://github.com/raspberrypi/usb-pid/blob/main/Readme.md), `main` at `a9d68e64ff7f`, 2026-12-15):
  - **Allocation:** USB-IF has allowed Raspberry Pi to sub-license product IDs under 0x2E8A, because they are used on a common silicon component inside a customer's product, named there as "the RP2040 silicon". Raspberry Pi applies to USB-IF to agree each allocation. This paragraph is unchanged since 2021-05-24 (git blame).
  - **Use:** applicants should first ask whether they need a PID of their own. The usual reason is that Windows picks a vendor-specific driver by product ID. Devices using standard class drivers (CDC, HID) can share a standard PID that Raspberry Pi creates for that combination of interfaces, and are told apart by iManufacturer, iProduct and iSerial. The README shows a udev rule that matches the product string.
  - **Assignment:** by the application form; a PID can be reserved before launch, and the entry must then be added by pull request when the product goes public, or the allocation is lost.
  - **Ranges:** internal IDs 0x0003 to 0x0030 (among them 0x0003 RP2040 boot, 0x000F RP2350 boot, 0x0009 Pico SDK CDC UART, 0x000A Pico SDK CDC UART for RP2040); commercial allocations from 0x1000, 351 rows today.
  - **RP2350 in practice:** at least 28 commercial rows name an RP2350 or "Pico 2" board in the product name. Some rows name a person rather than a company.
- **The form** ([application form](https://docs.google.com/forms/d/e/1FAIpQLSeaAkcxVD5xSgf-vFdZe7URqDeUhAo9Vx-17YZgtpXpeTHpVQ/viewform), read 2026-12-20, no date shown):
  - It is titled as an application to use Raspberry Pi's USB vendor ID, and offers the vendor ID and a product ID "Subject to certain conditions", which it does not list.
  - Required fields: e-mail, legal company name, company address, contact name, product description, estimated annual usage of RP2040 devices, estimated production start date. Optional: short product name, short purpose, product link.
  - Company name, product description and product link are published in the list.
  - No fee, licence or descriptor question.
- **The documentation** ([Microcontroller chips, "USB identifiers"](https://www.raspberrypi.com/documentation/microcontrollers/microcontroller-chips.html), page dated only "© 2012-2026"; source [microcontroller-chips.adoc](https://github.com/raspberrypi/documentation/blob/master/documentation/asciidoc/microcontrollers/microcontroller-chips.adoc), these lines from 2026-02-17):
  - Many RP2040 and RP2350 chips use Raspberry Pi's vendor and product IDs. A third-party board built on either chip may need a PID of its own for a custom Windows driver, or to be identifiable as a separate product.
  - Raspberry Pi holds USB-IF's permission "for common silicon components used with RP2040 and RP2350", and PIDs are reserved through the usb-pid repository.
  - Without a PID of its own, a device can be told apart by its iManufacturer, iProduct and iSerial strings.
- **Result:** the README and the form name only the RP2040. The documentation and current practice name and include the RP2350 too.

### 4. USB-IF

- **Getting a vendor ID** ([usb.org/getting-vendor-id](https://www.usb.org/getting-vendor-id), no date shown):
  - Membership: US$5,000 a year; includes a vendor ID if the company has none.
  - Non-member logo licensee: US$3,500 per two-year term, waived for members; a vendor ID is bought separately.
  - Vendor ID without a logo licence: US$6,000. The page names no renewal. Without the logo agreement, the USB logo may not be used whatever the test status.
  - Each vendor ID is assigned to one company for its "sole and exclusive use", with its product IDs. Vendor and product IDs may not be sold, transferred or used by others without USB-IF's prior written approval.
- **VID policy** ([USB-IF Policy Regarding VIDs](https://www.usb.org/usb-if-policy-regarding-vendor-id-numbers-vids), no date shown):
  - An OEM may obtain a vendor ID for a silicon component or equipment and let a reseller use it. It must notify USB-IF and get prior written approval, and it manages and records the product IDs it assigns.
  - A reseller needs its own vendor ID to be on the Integrators List.
  - A component maker may share its IDs with another maker for interoperability only, with USB-IF's approval.
  - The page states no penalty.
- **Logo licence** ([usb.org/logo-license](https://www.usb.org/logo-license), no date shown): US$3,500 for non-members, waived for members. It requires a vendor ID. The logos may be used only on products that passed USB-IF compliance testing and are on the Integrators List. This page states no term.
- **Membership** ([usb.org/members](https://www.usb.org/members)): US$5,000 a year, with a vendor ID if none was assigned; the page speaks of member companies.
- **Product ID without a vendor ID of one's own:** USB-IF offers no product ID on its own. The only route in its policy is the OEM exception through an ID holder with USB-IF's approval, which is the arrangement Raspberry Pi's README describes.
- **Invalid vendor IDs:** USB-IF's [developer page](https://www.usb.org/developers) lists "Invalid VIDs" in a PDF (`obsoletevids_10232019`), which was not opened.
- **Selling without a vendor ID or logo licence:** none of the pages says whether selling a USB device needs a vendor ID or a logo licence of one's own. The logo licence governs the logo only.

### 5. udev rule

Sources: systemd v263, released 2026-12-17; stable branches v259.12 to v262.3, released 2026-12-19 and 2026-12-20. Read in the source of the manual pages at tag v263 ([`man/udev.xml`](https://github.com/systemd/systemd/blob/v263/man/udev.xml), [`man/sd-login.xml`](https://github.com/systemd/systemd/blob/v263/man/sd-login.xml)), published as [udev(7)](https://www.freedesktop.org/software/systemd/man/latest/udev.html).

- **Match keys:**
  - `ATTR{…}` matches a sysfs attribute of the event device.
  - `ATTRS{…}` searches the device and its parents; all parent keys of one rule must match the same device.
  - `ENV{…}` matches a device property.
  - Most values are shell glob patterns with `|` alternatives.
- **USB device attributes:** the `usb_id` builtin reads the sysfs attributes `idVendor`, `idProduct`, `manufacturer`, `product` and `serial` of a USB device ([udev-builtin-usb_id.c](https://github.com/systemd/systemd/blob/v263/src/udev/udev-builtin-usb_id.c)). It sets the properties `ID_VENDOR_ID` and `ID_MODEL_ID`, `ID_VENDOR` and `ID_VENDOR_ENC` from the manufacturer string, and `ID_MODEL` and `ID_MODEL_ENC` from the product string.
- **Default rules:** [`50-udev-default.rules.in`](https://github.com/systemd/systemd/blob/v263/rules.d/50-udev-default.rules.in) imports `usb_id` for every USB device and sets its node to mode 0664.
- **Every route matches:** a rule can match each route by vendor and product ID (`ATTRS{idVendor}` and `ATTRS{idProduct}`, or the two `ENV` properties), and by the product or manufacturer string (`ATTRS{product}`, `ATTRS{manufacturer}`). Strings are what the firmware reports; no registry assigns them, so a rule that matches only a string also matches any other device reporting it.
- **Access for the logged-in user:** the tag `uaccess` ties access to the device to the active session on the seat ([sd-login(3)](https://github.com/systemd/systemd/blob/v263/man/sd-login.xml)). [`73-seat-late.rules.in`](https://github.com/systemd/systemd/blob/v263/rules.d/73-seat-late.rules.in) applies it to tagged devices. A rule that sets the tag therefore has to run before that file; this is an inference from udev's ordering of rule files, not a sentence in the manual.

### 6. Flatpak and the xdg-desktop-portal USB portal

- **Flatpak** (stable 1.18.6 of 2026-11-24, development 1.19.4; manual pages at tag 1.18.6: [flatpak-build-finish](https://github.com/flatpak/flatpak/blob/1.18.6/doc/flatpak-build-finish.xml), [flatpak-metadata](https://github.com/flatpak/flatpak/blob/1.18.6/doc/flatpak-metadata.xml), [NEWS](https://github.com/flatpak/flatpak/blob/1.18.6/NEWS)):
  - `--usb=TYPE[:DATA]` adds a query that makes devices visible to the USB portal. The types are `all`, `cls:CLASS:SUBCLASS` (subclass may be `*`), `dev:PID` (needs a `vnd` in the same query) and `vnd:VID`, joined with `+` (for example `vnd:0123+dev:4567`).
  - `--nousb` hides devices and wins over `--usb`; `--usb-list` and `--usb-list-file` take several queries.
  - The queries are stored as `enumerable-devices` and `hidden-devices` in the `[USB Devices]` group of the metadata. Flatpak validates the IDs but does not use them, and they change nothing in `/dev`.
  - Availability: since 1.15.11, a development release of 2024-11-26. The first stable release with it is 1.16.0 of 2025-01-09.
  - `--device=usb` (also since 1.15.11) exposes the raw nodes under `/dev/bus/usb`. NEWS calls it a subset of `--device=all`, and [docs.flatpak.org](https://docs.flatpak.org/en/latest/sandbox-permissions.html) calls it broader than what the portal provides.
  - The conditions `has-usb-device` and `has-usb-portal` came in 1.17.7, a development release of 2026-05-06, so the first stable release with them is 1.18.0 of 2026-06-08. NEWS says they let apps drop `--device=all` and `--device=usb`; the documentation's example grants `--device-if=usb:!has-usb-portal` only where no portal exists.
- **xdg-desktop-portal** (stable 1.22.2 of 2026-12-16; read at tag 1.22.2):
  - **Versions** ([NEWS.md](https://github.com/flatpak/xdg-desktop-portal/blob/1.22.2/NEWS.md)): the USB portal came in 1.19.1, a development release of 2024-12-21. The first stable release with it is 1.20.0 of 2025-02-19. The interface is at version 1 ([org.freedesktop.portal.Usb.xml](https://github.com/flatpak/xdg-desktop-portal/blob/1.22.2/data/org.freedesktop.portal.Usb.xml)).
  - **Build:** the portal needs xdg-desktop-portal built with its `gudev` feature, which is on `auto` ([meson.options](https://github.com/flatpak/xdg-desktop-portal/blob/1.22.2/meson.options)).
  - **Matching** ([src/usb.c](https://github.com/flatpak/xdg-desktop-portal/blob/1.22.2/src/usb.c), [src/xdp-usb-query.c](https://github.com/flatpak/xdg-desktop-portal/blob/1.22.2/src/xdp-usb-query.c)):
    - The parser knows only the rule types `all`, `cls`, `dev` and `vnd`.
    - A device is compared through its udev properties `ID_VENDOR_ID` and `ID_MODEL_ID` and its sysfs attributes `bDeviceClass` and `bDeviceSubclass`.
    - There is no string match. A hiding query wins over every enumerating one.
  - **What the app receives:** `EnumerateDevices` returns, for each device the app may see, its parent, whether it is readable and writable, its device file and a fixed set of udev properties: `ID_VENDOR_ID`, `ID_MODEL_ID`, `ID_VENDOR_ENC`, `ID_MODEL_ENC`, the two `…_FROM_DATABASE` names, `ID_REVISION`, `ID_SERIAL`, `ID_SERIAL_SHORT`, `ID_TYPE` and `ID_INPUT_JOYSTICK`. The app can therefore pick devices by their strings among those it may see.
  - **Permissions** ([doc/usb-portal.md](https://github.com/flatpak/xdg-desktop-portal/blob/1.22.2/doc/usb-portal.md)):
    - A blanket per-app USB permission, plus a per-device permission. The per-device permission is stored under the device's vendor ID, product ID and `ID_SERIAL`.
    - `AcquireDevices` may show a dialog.
    - The portal process opens the device file itself, read-write or read-only, and passes the file descriptor on, so the node's permissions from udev apply.
    - The document states: "Neither `--devices=all` nor `--device=usb` do influence the portal".
- **Desktop backends:** the portal's dialog comes from a backend implementing `org.freedesktop.impl.portal.Usb`. xdg-desktop-portal-gnome 51.0 lists it ([data/meson.build](https://github.com/GNOME/xdg-desktop-portal-gnome/blob/51.0/data/meson.build), GitHub mirror; gitlab.gnome.org refused the automated read). xdg-desktop-portal-kde v6.8.4 lists it too ([data/kde.portal](https://github.com/KDE/xdg-desktop-portal-kde/blob/v6.8.4/data/kde.portal)).

### 7. Sources

All read on 2026-12-20.

| Title | Publisher | Version / date named | URL |
|---|---|---|---|
| How to get a PID code | pid.codes | `howto.md` changed 2026-02-12 | https://pid.codes/howto/ |
| FAQ | pid.codes | `faq.md` changed 2021-01-20 | https://pid.codes/faq/ |
| About pid.codes | pid.codes | `about.md` changed 2023-01-10 | https://pid.codes/about/ |
| VID 1209 | pid.codes | `1209/index.md` from 2015-04-03 | https://pid.codes/1209/ |
| 1209/0001 Test PID (and 0002 to 0010) | pid.codes | no date | https://pid.codes/1209/0001/ |
| validate_pids.py and pull requests | pid.codes on GitHub | `master`, pushed 2026-12-17 | https://github.com/pidcodes/pidcodes.github.com |
| Raspberry Pi USB product ID list | Raspberry Pi on GitHub | `main` at `a9d68e64ff7f`, 2026-12-15 | https://github.com/raspberrypi/usb-pid/blob/main/Readme.md |
| Application to use the Raspberry Pi USB Vendor ID | Raspberry Pi (Google Forms) | no date | https://docs.google.com/forms/d/e/1FAIpQLSeaAkcxVD5xSgf-vFdZe7URqDeUhAo9Vx-17YZgtpXpeTHpVQ/viewform |
| Microcontroller chips, "USB identifiers" | Raspberry Pi | source lines from 2026-02-17 | https://www.raspberrypi.com/documentation/microcontrollers/microcontroller-chips.html |
| Getting a Vendor ID | USB-IF | no date | https://www.usb.org/getting-vendor-id |
| USB-IF Policy Regarding VIDs | USB-IF | no date | https://www.usb.org/usb-if-policy-regarding-vendor-id-numbers-vids |
| Logo licence | USB-IF | no date | https://www.usb.org/logo-license |
| Membership | USB-IF | no date | https://www.usb.org/members |
| Developers ("Invalid VIDs") | USB-IF | no date | https://www.usb.org/developers |
| udev(7), sd-login(3), `usb_id`, default rules | systemd | v263, 2026-12-17 | https://github.com/systemd/systemd/tree/v263 |
| flatpak-build-finish(1), flatpak-metadata(5), NEWS | Flatpak | 1.18.6, 2026-11-24 | https://github.com/flatpak/flatpak/tree/1.18.6 |
| Sandbox Permissions | Flatpak documentation | `latest`, no date | https://docs.flatpak.org/en/latest/sandbox-permissions.html |
| USB portal: interface, design note, source, NEWS | xdg-desktop-portal | 1.22.2, 2026-12-16 | https://github.com/flatpak/xdg-desktop-portal/tree/1.22.2 |
| GNOME portal backend | xdg-desktop-portal-gnome | 51.0 | https://github.com/GNOME/xdg-desktop-portal-gnome/blob/51.0/data/meson.build |
| KDE portal backend | xdg-desktop-portal-kde | v6.8.4 | https://github.com/KDE/xdg-desktop-portal-kde/blob/v6.8.4/data/kde.portal |

## Differences from the plan

| Document and section | What it states | What the source states | What would need updating |
|---|---|---|---|
| O-84, notes | Raspberry Pi's list "names only the RP2040 as the silicon the permission covers" | The list's allocation text (unchanged since 2021) and the form still name only the RP2040. Raspberry Pi's documentation names the RP2040 and the RP2350, and the list holds at least 28 RP2350 boards | A dated note that the documentation covers both chips while the list text and the form name only the RP2040 |
| O-84, notes | pid.codes "gives them to open-source projects" | The project's repository must be public with a LICENSE file. A device with a board and firmware publishes both under recognised OSHW and OSS licences, and its `source` URL must lead to the PCB designs and the firmware. Requests have waited 17 to 41 days | Name the condition in full, since it decides whether this route is open |
| O-84, notes | Matching the product string in the udev rule, "which the Flatpak's USB portal does not offer" | Confirmed: the portal filters only by `all`, `cls`, `dev` and `vnd`. It hands the product and manufacturer strings to the app, so the app can choose among the devices it may see. With a shared Raspberry Pi PID, every device using that PID is enumerable | Add that the shared-PID route makes the portal enumerate every device with that ID |
| O-84 and ADR-0026 rule 16 | The test ID 1209:0001 is allowed "only for tests in-house" | Confirmed, for 0x0001 to 0x0010. pid.codes also asks that code and configuration naming a test ID warn that it is not unique | Where firmware or a configuration names 1209:0001, that warning belongs beside it |
| ADR-0026 rule 16 | USB portal with "Flatpak 1.15.11 or later" | 1.15.11 is a development release; the first stable Flatpak with `--usb` is 1.16.0. The portal is in xdg-desktop-portal from 1.19.1 (development), first stable 1.20.0. It needs the `gudev` build feature and a desktop backend with the USB interface (GNOME 51.0 and KDE v6.8.4 have one) | Name the stable minimums of both and the backend requirement, for example in the platform table of 03 §4.17 |
| ADR-0014 rule 3 and ADR-0026 rule 16 | The Flatpak keeps `--device=all` and lists the USB IDs as the only devices the portal enumerates | The portal document says `--device=all` and `--device=usb` do not influence the portal, and `--device=usb` (a subset of `all`) exposes every raw USB node. The ID list limits what the portal enumerates, not what the app can open in `/dev` within the node permissions | A sentence in ADR-0014's consequences or a dated note. ADR-0014's re-check of 2026-12-20 names `--device-if` but not the conditions `has-usb-device` and `has-usb-portal`, stable since Flatpak 1.18.0 |
| ADR-0026 rule 16 | "The portal asks the user once per device" | Consistent: an app-wide USB permission plus a per-device permission stored under vendor ID, product ID and `ID_SERIAL`; the dialog comes from the desktop backend | None |
| ADR-0026 rule 16 | The portal opens the device with the user's rights, so the udev rule is needed in the Flatpak too | Consistent: the portal process opens the device file itself, and default rules leave USB nodes at mode 0664 | None |

## Not checked

- **USB-IF PDFs** (not downloaded):
  - The obsolete-VID list, so pid.codes' statement that USB-IF lists 0x1209 as invalid is **unverified**.
  - The vendor-ID form and the membership agreement: whether US$6,000 is a one-time fee, whether an individual may buy a vendor ID, and payment terms are **unverified**.
- **USB-IF logo licence term:** the vendor-ID page says two years; the logo-licence page states no term.
- **USB-IF on selling:** whether selling a USB device needs a vendor ID or logo licence of one's own is not stated on the pages read.
- **Raspberry Pi terms:**
  - The "certain conditions" of the form, any fee, the processing time, and whether an individual without a company qualifies (the form asks for a legal company name, yet some list rows name a person).
  - Whether Raspberry Pi currently follows the README (RP2040) or the documentation (RP2040 and RP2350) for new applications: Raspberry Pi was not asked.
- **pid.codes:** no statement was found on third parties building and selling an open design under its assigned PID, or on descriptor strings. The turnaround comes from the eight most recent merges only.
- **Portal backends** other than GNOME and KDE (`-gtk`, `-wlr`, `-hyprland`, `-cosmic`) were not checked for the USB interface, nor the first GNOME and KDE releases that carried it, nor which distributions ship xdg-desktop-portal 1.20.0 or later with `gudev`.
- **`ID_SERIAL`:** its exact composition was not read.
- **The kernel's sysfs attribute names:** taken from systemd's `usb_id` source, not from the kernel's ABI documentation.
- **Windows and macOS:** out of scope (ADR-0026 rule 16: WinUSB on Windows, no setup on macOS). Raspberry Pi's remark that Windows selects vendor-specific drivers by product ID was not checked against Microsoft's documentation.
- **No test on a machine:** no udev rule, Flatpak permission or portal call was tried; every finding comes from documentation and source.
