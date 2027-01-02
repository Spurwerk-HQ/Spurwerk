# The record of the protocol monitor

> **Doc type:** Living spec — draft of version 1. Last reviewed: 2026-12-25.

<!--
SPDX-License-Identifier: MIT OR Apache-2.0
SPDX-FileCopyrightText: The Spurwerk contributors
-->

The protocol monitor shows the messages between Spurwerk and the command stations and saves them on
request as a CSV file, for example for a report about a fault. Until Spurwerk 1.0 the format may change
without a new version. See the [example](examples/record.csv).

| Column | Meaning |
|---|---|
| `time in s` | Seconds since Spurwerk started, with three decimals; empty for `missed` |
| `connection` | The name that the user gave the connection; empty for `missed` |
| `event` | `sent` by Spurwerk, `received` from the command station, or `missed` |
| `message` | The message, decoded where the protocol is known; for `missed` the number of messages that are missing here |

The records stand in the order in which the messages passed. `missed` marks a place where messages came
faster than the monitor takes them. A message longer than 4 KiB is cut there.

The file holds no passwords, no keys, no name of a computer or a folder, and no date. It does not hold
the frames with which Spurwerk stops the layout in an emergency: they take a path of their own.

## CSV

The file follows RFC 4180 in UTF-8 without a byte order mark: a header row, commas, CRLF at the end of
every record and quotation marks only around fields that need them. The names of the columns and of the
events are the same in every language. The file does not name its version.
