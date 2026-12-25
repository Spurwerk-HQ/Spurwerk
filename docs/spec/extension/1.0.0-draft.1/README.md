# Spurwerk extension interface 1.0.0-draft.1

> **Doc type:** Living spec — pre-release draft (ADR-0059). Last reviewed: 2026-12-23.

<!--
SPDX-License-Identifier: MIT OR Apache-2.0
SPDX-FileCopyrightText: The Spurwerk contributors
-->

[Interface description (WIT)](wit/) · [Python subset](python/README.md) ·
[Module `spurwerk`](python/spurwerk.pyi) · [Licences](../../README.md)

This is the interface between Spurwerk and an extension: code from outside the app that runs in the
app's sandbox. The [WIT files](wit/) hold its functions and types; this page holds the rules they
cannot express. The design is in
[08](../../../plan/08-extension-system.md), the decision in
[ADR-0059](../../../adr/0059-version-1-of-the-extension-interface.md).

**It is a draft.** It may change in any way until release 1.0 of the app, and pre-releases promise no
compatibility. With release 1.0 it becomes version 1.0 and never changes again; a change is then a
new version beside it.

## 1. Files

| File | Interfaces |
|---|---|
| [`types.wit`](wit/types.wit) | `types`: IDs, values, texts, refusals |
| [`project.wit`](wit/project.wit) | `shapes`, `project`, `control-plan`, `facets` |
| [`edits.wit`](wit/edits.wit) | `edits` |
| [`data.wit`](wit/data.wit) | `catalogue`, `collection`, `source-file`, `target-file`, `support` |
| [`operation.wit`](wit/operation.wit) | `operation-state`, `operation-commands`, `emergency-stop` |
| [`kinds.wit`](wit/kinds.wit) | What an extension implements, with one world per kind |

An item of the WIT files without a comment is what its name and its types say.

## 2. Extension kinds

| Kind | World | It implements | Extension point |
|---|---|---|---|
| Check | `check-extension` | `check-rules` | Plan-check rule |
| Import | `import-extension` | `importer` | Importer |
| Document (list or report) | `document-extension` | `document-source` | Exporter |
| Export in a file format | `export-extension` | `exporter` | Exporter |
| Assistant | `assistant-extension` | `assistant` | Assistant |
| Facets | `facet-extension` | `facet-migration`, only to bring stored facets to new fields | None; facets extend the model |
| Script language | `script-language-extension` | `script-language` | Event-rule condition and action |

1. An extension of several kinds writes a world of its own that includes theirs. The worlds list
   what a kind may import; an extension imports only what it calls.
2. An extension that only adds facets and forms for them needs no code of its own beyond a component
   that exports nothing, until its fields change.
3. The app calls an instance for one piece of work at a time. An instance may be ended after any
   call, so it keeps nothing that must last.

## 3. Manifest

An extension declares in the package's `manifest.json`, beside the fields every package has, what
the app shows before any of its code runs. The JSON Schema of these fields comes with the schema of
the manifest (ADR-0024).

| Field | Content |
|---|---|
| Interface | The version the component was built against, as `MAJOR.MINOR` |
| Capabilities | The IDs of §4 that it needs |
| Settings | Parameters the user sets once for the extension |
| Rules | Per check rule: ID, title, parameters, reason codes |
| Import formats | Per format: ID, title, file extensions, parameters |
| Documents | Per document: ID, title, parameters |
| Export formats | Per format: ID, title, file extension, parameters |
| Assistants | Per assistant: ID, title, parameters |
| Facets | The kinds of object that can hold one, its fields, and the number of this version of the fields |
| Script language | Name, file extension, and whether it can answer conditions |

Every title is the ID of a message in the package's Fluent catalogues.

**Parameters, settings and facet fields** are declared in the same way:

| Property | Content |
|---|---|
| `id` | The name under which the value reaches the extension |
| `title`, `description` | Message IDs; the description may be missing |
| `type` | `number`, `whole`, `length`, `angle`, `truth`, `text`, `choice`, `date` or `object` |
| `list` | Whether it holds several values of this type |
| `required` | Whether it may be empty; an empty value is not passed |
| `default` | The value at the start |
| `lowest`, `highest`, `unit` | For `number`, `whole`, `length` and `angle`; the unit is shown |
| `longest` | For `text`, in characters |
| `choices` | For `choice`: the IDs with their titles |
| `objects` | For `object`: the kinds of object that may be chosen |

The app builds the form from the declaration, converts between the user's units and the
interface's, and checks every value against it: what the user enters, and every facet the extension
writes. A `length` reaches the extension in millimetres and an `angle` in degrees, both as `number`.

## 4. Capabilities

Each function, and each group of edits, names its capability in a line `capability: …` of its comment;
an interface whose comment has that line gives it to all its functions. A function without the line
needs none.

| Capability | Risk | Allows in this version |
|---|---|---|
| `project.read` | Low | `project`, `control-plan` |
| `project.edit.own` | Low | `facets`, facet edits |
| `project.edit` | Medium | Edits of the track plan, heights, layers, drawings, labels and names |
| `project.edit.control` | High | Edits of blocks, signals, routes and addresses |
| `catalogue.read` | Low | `catalogue` |
| `collection.read` | Medium | `collection` |
| `file.import` | Low | `source-file` |
| `file.export` | Low | `target-file` |
| `runtime.observe` | Low | `operation-state` |
| `runtime.command` | High | `operation-commands`, `emergency-stop` |

1. The install check reads the functions a component imports and refuses the component if one of
   them needs a capability the manifest does not declare. An interface of which it uses only types
   counts for nothing.
2. Edits are data, so the app checks their capability when it receives them.
3. A call without a granted capability is refused with `not-granted`. A call that this kind of work
   does not allow is refused with `not-now`.
4. A script runs with what both its own grant and that of its script language allow.

## 5. Reading

1. All calls of an extension within one call of the app see the same state of the Project, the
   Catalogue and the Collection. Only `operation-state` shows the state of the moment.
2. Functions that return many objects return them in pages. The order stays the same within one call
   of the app. A page of a few hundred pieces costs little more per piece than all of them at once.
3. IDs are opaque texts. An extension compares them only for equality and creates none.
4. The Collection comes without photos, documents and owners' names.
5. While an exporter that writes a file runs, articles imported from another tool or from a package
   of third-party data come without their measures (ADR-0020).
6. Texts of the user, such as names, are data: they come as they are.

## 6. Editing

1. An extension never changes the Project. It returns a list of edits: the fix of a finding, the
   content of an import, the proposal of an assistant.
2. The app checks the whole list against the rules of the model and shows the result as a preview.
   When the user agrees, it applies all of it as one undo step, named after the extension, or none.
3. An edit can point to an object that an earlier edit of the same list creates.
4. `try-edits` tells an extension beforehand whether the app would accept a list. It changes
   nothing.
5. Facet edits replace the whole facet of the extension at an object. An extension reads and writes
   only its own facets. It never reads those of another.
6. Edits of the control configuration never reach a running session where a route is locked or a
   train is affected.

## 7. Documents

An extension hands over a document as headings, paragraphs, bullets, tables and figures. The app
shows it with its theme, prints it and writes it as PDF, or its tables as CSV, under the same
standards as its own (R-IO-13, R-IO-14). Every figure has an alternative text. A stroke names a
design token, never a colour. An extension writes no PDF of its own: the app refuses a file that
starts as a PDF does.

## 8. Operation

1. Only the calls of a user script reach operation in this version, through its script language. They
   work only while the user has switched the script on for the operating session.
2. A command returns once the runtime has accepted it. Whether it took effect shows only in the
   state.
3. A script takes a train over before it drives it. The train then has the control mode `script`:
   the runtime stops it before a signal at danger and before an occupied block, whatever the
   script commands.
4. The user can take the train back at any time. A stop works at once; the hand-over takes place at
   a standstill or at a block boundary the interlocking accepts (R-AUT-3). From then on the
   script's commands for this train are refused with `not-held`.
5. When a script ends, fails, reaches a limit or is switched off, the runtime stops the trains it
   holds and takes them back.
6. A triggered emergency stop ends every script. After the release the user starts it again.
7. `trigger` of `emergency-stop` travels on a connection of its own and is never refused or
   rate-limited. No function releases a stop or switches track power on.
8. A condition of an event rule is answered by a fresh run of its script, which keeps nothing of the
   run before and cannot send commands or wait. The runtime does not wait for the answer: it goes
   on, and when the answer comes it looks again at the built-in conditions of the rule before it
   acts. Without an answer in time, or after a failure, the rule does not act, also where the
   condition is negated, and the app reports it.

## 9. Errors

- A **refusal** is the app's answer to a call it did not carry out.
- A **failure** is the extension's own answer that it could not do its work; the app shows its text.
- A trap, a limit reached or a result that breaks the declaration ends the call and the instance.
  Nothing of its result is used.

## 10. Limits

The values are in [08 §6](../../../plan/08-extension-system.md#6-the-sandbox). An extension that
is close to one works in smaller pieces. After release 1.0 a minor version may raise a limit and
never lowers one. The number of computing steps the engine counts is not promised.

## 11. Versions, fallbacks and defaults

1. Every minor version is a complete WIT package. The app offers an extension exactly the version it
   was built against and converts between that version and its own.
2. A minor version may add interfaces, functions, worlds, cases of an enum or variant, and fields of
   a record. It removes and changes nothing.
3. The comment of an item states, each on a line of its own:

   | Line | On | Meaning |
   |---|---|---|
   | `since: 1.N` | Anything added after 1.0 | The version that added it |
   | `fallback: <case>` | An enum or variant the app sends | The case an older extension gets for one it does not know |
   | `default: <value>` | A field added after 1.0 to a record the extension sends | The value the app assumes for an older extension |

4. An enum or variant that the app sends without a `fallback` line gets no new cases within this
   major version. A new case without a harmless fallback comes with a function of its own.
5. A field added to a record the app sends is left out for an older extension.
6. A check compares each minor version with the one before it and fails if something was removed or
   changed, or if an addition lacks its line.
7. An extension cannot ask at run time whether a function exists. An author builds against the
   oldest minor version that has what the extension needs.
