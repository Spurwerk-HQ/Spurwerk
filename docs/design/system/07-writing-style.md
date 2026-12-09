# Writing style of UI texts

> **Doc type:** Living spec — version 1b. Last reviewed: 2026-12-09.

How UI texts are written in `en-GB`, the source catalogue, and what every language pack keeps.
Fluent, message IDs and translator comments follow ADR-0006 and `AGENTS.md`, "Language". Sources:
the [synthesis](../research/05-synthesis.md) §2.11 and part 02 §7 of the research.

## 1. Language and terms

- British English with -ise: colour, behaviour, organise, catalogue.
- The terms of [`GLOSSARY.md`](../../../GLOSSARY.md), in lower case in running text as it says; one
  thing has one name everywhere.
- Plain words, short sentences, active voice, present tense.

## 2. Capitalisation

Sentence case for every UI text: buttons, menu items, titles, tabs, column headers, tooltips and
labels (O-79, decided by @greluc on 2026-12-09). Only the first word, proper names and acronyms
take a capital: "Export wiring list", "Connect to DCC-EX", "Open Project". This deviates on purpose
from the title style that Apple and GNOME ask for on buttons, menu items and titles (part 02 §7.1),
so that every language pack keeps one set of messages. Languages with other rules, such as German
with its capitalised nouns, follow their own orthography.

## 3. Controls

- **Buttons** say what happens, with a verb: "Save layout", "Delete 3 turnouts", "Discard
  changes". "OK", "Yes" and "No" only where no verb fits.
- **Destructive actions** name what is lost: "Delete Project", not "Delete".
- **Labels** are nouns with their unit in brackets, without a colon: "Length (mm)", "Address".
- **The ellipsis** (the single character "…") ends a command only when it asks for more input
  before acting: "Export…".
- **Placeholders** in fields show an example, never the label.

## 4. Messages

- **Errors** say what happened, why if known, and what to do, next to their cause: "Address 104 is
  used by W12. Choose another address." No blame, no code alone; a code may follow the text.
- **Safety messages** state the state first, then the consequence: "Short circuit in district 2.
  Track power is off."
- **Confirmations** name the consequence in the question and in the button.
- No "please", no exclamation marks, no jokes, no emoji.

## 5. Accessible text

- The visible label and the accessible name come from one Fluent message, so they never drift
  apart (WCAG 2.2 SC 2.5.3).
- A control with an icon only has a name and a tooltip from one message.
- Texts never refer by colour, shape or position alone: "the occupied block B3", not "the red
  block" (SC 1.3.3).
- Link texts name their target: "Open the wiring list", not "click here" (SC 2.4.4).

## 6. Numbers and units

- A value and its unit are joined by a non-breaking space: "16.5 mm", "1.5 A".
- Units are SI or the model's: mm, m, A, V, km/h, %; scales as "1:87"; DCC addresses as plain
  integers.
- Numbers, dates and times are formatted for the user's locale through Fluent, never by string
  concatenation.

## 7. Sentences with variables

A sentence with variables is one Fluent message with its plural forms; code never builds sentences
from fragments (`AGENTS.md`, "Language").
