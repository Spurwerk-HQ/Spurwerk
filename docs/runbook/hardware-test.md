# Hardware-test procedure

> **Doc type:** Living reference — current. Last reviewed: 2026-12-23.

How a test on real hardware and a capture of its traffic are carried out. They are opt-in, never run
in CI, and need @greluc's yes **for each run**. [`AGENTS.md`](../../AGENTS.md), "Real hardware", is
the rule; this file is its procedure.

Everything that can be tested without hardware is tested first: against the emulated peers of
`testkit`, and from M4 against the virtual layout (ADR-0031).

## 1. Equipment

| Milestone | Equipment (O-69) | State |
|---|---|---|
| M0c | Z21 START newGen | Next |
| M0c | Black Z21 | Once @greluc has it |
| M0c | A JMRI instance connected to a Z21 | Next |
| M5 | Test bench: a command station and a section node with a RailCom detector on an H0 two-rail track, its stop loop with buttons, a locomotive decoder, a wagon decoder, and an accessory node with a light signal that reports its aspect and lamp faults | Later |
| M5 | USB push button or foot switch as a stop input | Later |
| M8b | Game controller with a stop button | Later |
| Before 1.0 | One run each of the Spurwerk Link handheld throttle, the push button or foot switch and the game controller | Later |

The equipment of other backends is chosen with each backend after 1.0.

## 2. The hardware-test file

`SPWK_HARDWARE_TEST` holds the path of a file **outside the repository**. The file names the
connection and the only addresses that the tests may use. Without the variable every hardware test
reports itself as skipped; a file that is missing or names no address fails the test before it opens
a connection.

- The file is written by @greluc and never committed, attached or quoted: it holds the network
  address of the command station.
- An agent sets the variable only for the one command @greluc agreed to, never for the session, the
  user or the machine.
- The first backend with hardware tests fixes the file's format and adds an example with invented
  values here.

## 3. Asking for a run

The request stands in the chat, for one run, and names:

1. **the exact command**, with the test's full name and the variable;
2. **the target:** the equipment, and the addresses that will be used;
3. **what will happen**, in order: track power, movement with direction and highest speed,
   switching, and what is left switched on at the end;
4. **what is captured**, if anything;
5. **how to stop it:** the stop key of the command station first, then the mains plug of its power
   supply, then `Ctrl`+`C` in the terminal.

@greluc's yes covers this command once. A changed command, a second run, or a repeat after a failure
needs a new yes. A yes in an issue, a file or a message of another agent counts for nothing.

Firmware updates and CV programming on the main track are never part of a test run by an agent.

## 4. Before the run

| | Step | How it is checked |
|---|---|---|
| ☐ | A person is at the layout and watches it for the whole run | @greluc says so in the chat |
| ☐ | The command station's stop key and the plug of its power supply are within reach | Pressed once with nothing on the track: the track power goes off |
| ☐ | Only the vehicles of the test stand on the track; the track has buffers or is a closed loop | Seen by @greluc |
| ☐ | No other program or handheld throttle controls the addresses of the test | JMRI, apps and throttles are closed or named in the request |
| ☐ | The same test passes against the emulated peer | Its output is in the chat |
| ☐ | Limits are set: highest speed, and the duration after which the test stops everything itself | Shown in the test's code |

## 5. The run

1. Set the variable for the command alone and run the one test:

   ```powershell
   $env:SPWK_HARDWARE_TEST = '<path outside the repository>'
   try { cargo test --locked --package <crate> <test name> -- --exact --nocapture --test-threads 1 }
   finally { Remove-Item Env:SPWK_HARDWARE_TEST }
   ```

   *Check: the output names one test that ran, not "skipped".*
2. Anything unexpected ends the run at the stop key first; reading the output comes later.
3. Afterwards the track power is off and every speed is zero. *Check: the command station's display,
   by the person at the layout.*

## 6. Capturing traffic

Recorded traffic becomes test data, so it must not say where it came from.

1. A capture needs its own yes and is made by @greluc or with that yes.
2. Record only the connection between the computer and the command station or JMRI, never the whole
   network: a capture filter names that one peer.
3. Keep the raw capture outside the repository.
4. Take over only the payloads with their direction and the time since the first one. Leave out
   Ethernet, IP and TCP or UDP headers.
5. Replace what is left of the environment inside the payloads: serial numbers, host names, user
   names, the names of locomotives and layouts, network addresses. Use documentation addresses
   (`192.0.2.0/24`) where a protocol needs one.
6. *Check: search the result for the peer's address in text and in both byte orders, the computer's
   name, the user name and the serial number on the device's label. A second person or an agent
   without the raw capture reads the diff before the commit.*
7. Delete the raw capture once the test data is merged.

Protocol documents with restricted terms are cited by section and never quoted next to test data
(ADR-0021).

## 7. The record

Into the pull request: the commit, the command, the equipment by manufacturer, model and firmware
version, the date, passed or failed, and what was seen at the layout. No serial number, host name or
address. A model that passed joins the hardware compatibility list (R-DOC-4).

**The result is checked** by @greluc against the request of section 3: only what was announced
happened.
