# ADR-0029 — A dedicated inventory interface for Spurwerk Depot

> **Doc type:** Decision record — Proposed. Last reviewed: 2026-12-17.

- **Status:** Proposed design. Delivery before Spurwerk 1.0 is a requirement (O-86).
- **Date:** 2026-12-17
- **Deciders:** @greluc
- **Related:** R-COL-11 to R-COL-13 · R-EXT-3 · R-SEC-1 to R-SEC-4 · R-SAFE-8 to R-SAFE-11 ·
  O-14 · O-33 · O-54 · O-70 · O-86 · O-87 · ADR-0009 · ADR-0016 · ADR-0023 · ADR-0025

## Context

On 2026-12-17 @greluc named the independently released, self-hosted inventory application
[Spurwerk Depot](https://github.com/Spurwerk-HQ/Spurwerk-Depot) and required bidirectional
inventory access **before Spurwerk 1.0**. A modeller who enters a locomotive in Spurwerk must
be able to link it to an existing holding or create it in Depot. A later change in either
application must reach the other. The same applies to track and other owned articles.

The Collection belongs to one data root and is saved explicitly (ADR-0023). A Project refers to
Collection entries. A planned track piece is not evidence that the modeller owns or has installed
it. Depot can serve several users and installations, each with different permissions.

## Decision

We propose the following design for [R-COL-11 to R-COL-13](../plan/03-requirements.md).
[O-86](../open-points.md) fixes the scope and deadline. O-87 requires owner approval of the
contract, destination, data categories and storage before the connection is implemented.

1. **Keep the products independent.** Depot is a first-party satellite under ADR-0016 rules 5–9.
   Spurwerk remains usable offline, without Depot or an account. The same optional inventory
   adapter serves the desktop and headless builds. It starts disabled. Enabling it does not
   enable a listener, the general integration API (O-33) or a third-party backend (ADR-0025).
2. **Publish one versioned contract.** Spurwerk owns the specification, schemas and examples in
   `docs/spec/` under ADR-0016 rules 2–4 and ADR-0004 rule 12. Publish compatible versioned
   schemas and validators before Depot consumes them, including for the pre-release milestones.
   The repositories share no Rust source. Each tested pre-release pair uses isolated synthetic
   data (O-70). Define compatibility, supported fields, errors and limits in the contract.
3. **Authenticate each installation.** Spurwerk initiates encrypted, authenticated requests to
   the one service the user confirms ([04 §9.3](../plan/04-architecture.md), D7). Begin with
   read access. Check the user, inventory and grant on every operation. Grant creation and
   editing separately. Allow revocation. Never grant a server user another user's permissions.
   Store credentials apart from settings, backups, logs, Projects and exports.
4. **Link by stable identity.** Map each local Collection ID to the Depot instance, inventory,
   record kind and record ID. A match by manufacturer, article number or address needs
   confirmation. Distinguish individual vehicles and quantities of stock. Unlinking preserves
   both records. Keep Catalogue provenance, third-party reference rules and the division between
   owned stock and the layout plan. Prices and receipts remain private by default.
5. **Respect explicit saves.** Apply incoming changes as validated, undoable Collection commands.
   Send only authorised edits the user has saved for exchange. Persist enough state with the
   saved revision to retry an interrupted write without duplicating it. Show pending delivery
   separately from local save. Check the base revision, preserve unrecognised fields and require
   review of conflicting edits. Reconcile after restore or loss of synchronisation state before
   resending. A missing grant never means deletion.
6. **Keep operation independent.** Exchange descriptive inventory data only. Depot has no route
   to hardware, track power, CV programming or the operation runtime. Synchronisation cannot
   change active control settings or share the emergency-stop path. Exclude network and disk I/O
   from the model thread and the UI.

## Consequences

- [M2, M6 and M9](../plan/05-roadmap.md) cover read and link, full bidirectional acceptance and
  the final release check respectively. Both desktop and headless workflows must be usable with
  the actual Depot service before M9. A contract test alone cannot complete acceptance.
- A headless operator needs a protected way to pair, save, inspect pending work and resolve
  conflicts without a desktop window. This does not depend on the later web control panel or
  general distribution of the operating server (R-CTL-13, R-NF-9, R-NF-12).
- Resolve O-14, O-54 and O-87 before the first Depot connection in M2. A change to saved state
  needs versioned schemas, migrations and restore tests. Both projects need a compatible
  pre-release for the end-to-end checks.

## Alternatives considered

- **Wait for the companion API.** Its post-1.0 schedule misses O-86 and its scope includes
  capabilities outside inventory management.
- **Share a Collection file.** Concurrent writers would break the one-instance rule and bypass
  the model thread, authorisation and explicit save.
- **Use periodic file imports.** They can seed a Collection but cannot confirm the outcome of an
  edit or resolve competing updates to a linked record.
