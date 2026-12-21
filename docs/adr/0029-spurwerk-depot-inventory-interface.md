# ADR-0029 — A dedicated inventory interface for Spurwerk Depot

> **Doc type:** Decision record — Proposed. Last reviewed: 2026-12-21.

- **Status:** Proposed. Delivery before Spurwerk 1.0 is a requirement (O-86). @greluc decided the
  design, the data flow D7 and its limits under O-87 on 2026-12-20, and the TLS provider and
  verifier under O-14 and O-54 on 2026-12-21 (ADR-0046); the record waits for his acceptance
- **Date:** 2026-12-17
- **Deciders:** @greluc
- **Related:** R-COL-8, R-COL-11 to R-COL-13 · R-EXT-3 · R-SEC-1 to R-SEC-4 · R-SAFE-8 to
  R-SAFE-11 · O-14 · O-33 · O-54 · O-70 · O-86 · O-87 · ADR-0009 · ADR-0014 · ADR-0015 · ADR-0016 ·
  ADR-0023 · ADR-0025 · ADR-0041 · ADR-0046 ·
  [contract 0.1.0-draft.2](../spec/depot/0.1.0-draft.2/README.md)

## Context

On 2026-12-17 @greluc named the independently released, self-hosted inventory application
[Spurwerk Depot](https://github.com/Spurwerk-HQ/Spurwerk-Depot) and required bidirectional
inventory access **before Spurwerk 1.0**. A modeller who enters a locomotive in Spurwerk must
be able to link it to an existing holding or create it in Depot. A later change in either
application must reach the other. The same applies to track and other owned articles.

The Collection belongs to one data root and is saved explicitly (ADR-0023). A Project refers to
Collection entries. A planned track piece is not evidence that the modeller owns or has installed
it. Depot can serve several users and installations, each with different permissions.

On 2026-12-20 @greluc decided under O-87 the open parts of the design: the data in each
direction, pairing, the headless workflow, secrets at rest, trust, approval, triggers and limits.
The research of the same day found that the platform verifier fetches revocation data and
certificates on Windows and macOS and that the *ring* provider lacks `X25519MLKEM768`; O-14 and
O-54 decide what follows from it.

## Decision

We design the interface for [R-COL-11 to R-COL-13](../plan/03-requirements.md) as follows.
[O-86](../open-points.md) fixes the scope and deadline.

1. **Keep the products independent.** Depot is a first-party satellite under ADR-0016 rules 5–9.
   Spurwerk remains usable offline, without Depot or an account. The same optional inventory
   adapter serves the desktop and headless builds. It starts disabled. Enabling it does not
   enable a network listener, the general integration API (O-33) or a third-party backend
   (ADR-0025).
2. **Publish one versioned contract.** Spurwerk owns the specification, schemas and examples in
   `docs/spec/` under ADR-0016 rules 2–4 and ADR-0004 rule 12. Publish compatible versioned
   schemas and validators before Depot consumes them, including for the pre-release milestones.
   The repositories share no Rust source. Each tested pre-release pair uses isolated synthetic
   data (O-70). Define compatibility, supported fields, errors and limits in the contract.
3. **Authenticate each installation.** Spurwerk initiates encrypted, authenticated requests to
   the one service the user confirms ([04 §9.3](../plan/04-architecture.md), D7). Begin with
   read access. Check the user, inventory and grant on every operation. Grant creation, editing
   and stock actions separately, and confirm every extension of a grant. Allow revocation. Never
   grant a server user another user's permissions.
4. **Pair with a device code everywhere.** Both builds pair through the OAuth device
   authorisation grant (RFC 8628): Spurwerk shows a short-lived code and the verification address,
   and the user confirms the installation and inventory in Depot. Spurwerk opens no local listener
   and uses no redirect into the app.
5. **Trust and transport.** Requests go directly to the confirmed HTTPS origin, never through a
   proxy. TLS 1.3 with the key exchange `X25519MLKEM768` is required. The service certificate is
   verified against the operating system's trust store, or pinned after the user has compared its
   fingerprint with the one Depot shows. The crypto provider and the network access of the
   verifier follow ADR-0046 (O-14, O-54).
6. **Secrets at rest.** Credentials live in `store-secrets` (04 §3.5), apart from settings, the
   Collection, Projects, logs, backups and exports. They are protected by the operating system:
   DPAPI on Windows, the Keychain on macOS, the Secret Service on Linux and the secret portal in the
   Flatpak. On Linux without a keyring the user may confirm a file that only the user can read
   (mode 0600). Where neither holds, as on a FAT or exFAT volume of a portable installation,
   Spurwerk refuses persistent pairing.
7. **Data in each direction.** Descriptive fields, quantities and movements travel as the field
   matrix of the contract allows. Purchase, warranty and receipt data are read only, each under a
   grant of its own, and never written. Photos and documents travel in both directions, under the
   formats, sizes and metadata rules of ADR-0041.
8. **Files in pieces.** A file is uploaded in pieces as `draft-ietf-httpbis-resumable-upload-16`
   specifies, each piece at most 1 MiB. The upload names the SHA-256 of the whole file in
   `Repr-Digest` (RFC 9530), and Depot checks it when the upload completes. An unfinished upload
   expires after 24 hours. A download resumes with `Range` and `If-Range` against a strong entity
   tag (RFC 9110). A later RFC of the upload protocol is adopted with a new contract version.
9. **Link by stable identity.** Map each local Collection ID to the Depot instance, inventory,
   record kind and record ID. A match by manufacturer, article number or address needs
   confirmation. Distinguish individual vehicles and quantities of stock. Unlinking preserves
   both records. Keep Catalogue provenance, third-party reference rules and the division between
   owned stock and the layout plan.
10. **Respect explicit saves.** Apply incoming changes as validated, undoable Collection commands.
    At an explicit save Spurwerk lists what it will send; the user approves the list, and the
    approved changes are then sent without a further step. Persist enough state with the saved
    revision to retry an interrupted write without duplicating it. Show pending delivery
    separately from local save. Check the base revision, preserve unrecognised fields and require
    review of conflicting edits, with base, local and remote values. After a restore, change the
    generation, pair again and reconcile a fresh snapshot before resending. A missing grant never
    means deletion. Disconnecting removes the credentials and offers to remove sensitive imports
    locally.
11. **Fetch on a schedule.** While the adapter is enabled, Spurwerk asks Depot for changes at start,
    every 5 minutes, before each send and when the user asks.
12. **Limits.** The contract's limits are starting values: 1 MiB per JSON body, depth 16, 100
    records per page, 120 characters per search term, 15 seconds per JSON request, one JSON request
    and one file transfer per inventory at a time, no new shared changes beyond 100 pending
    operations, three retries and a replay window of 24 hours. M2 measures them against the real
    service; a change is a new contract version.
13. **The headless build as a service with a console.** `spurwerk-headless serve`, started by
    hand, runs the adapter and holds the data root (ADR-0015 rule 10). `spurwerk-headless console`
    connects to it as a local client and offers pairing, search, linking, saving, pending changes,
    conflicts and disconnecting. Only the same operating-system user may connect, through a Unix
    socket in a folder of the data root that only this user can open, or a named pipe whose access
    list admits only this user; one client at a time. Their protocol is internal and versioned,
    bounded and fuzzed like every parser of outside input; it is not an API for other programs
    (O-33). The service, its peer check and its parser get the security review of O-70. No
    system service unit starts it before 1.0 (ADR-0014).
14. **Keep operation independent.** Exchange inventory data only. Depot has no route to hardware,
    track power, CV programming or the operation runtime. Synchronisation cannot change active
    control settings or share the emergency-stop path. Exclude network and disk I/O from the model
    thread and the UI.

## Consequences

- [M2, M6 and M9](../plan/05-roadmap.md) cover read and link, full bidirectional acceptance and
  the final release check respectively. Both desktop and headless workflows must be usable with
  the actual Depot service before M9. A contract test alone cannot complete acceptance.
- The headless operator pairs, saves, inspects pending work and resolves conflicts in the console,
  without a desktop window. This does not depend on the later web control panel or general
  distribution of the operating server (R-CTL-13, R-NF-9, R-NF-12).
- The first Depot connection in M2 uses the provider and verifier of ADR-0046. A change to saved
  state needs versioned schemas, migrations and restore tests. Both projects need a compatible
  pre-release for the end-to-end checks.
- The upload protocol is still an Internet-Draft. The contract names revision 16 exactly, so that
  both sides implement the same text, and a change to the draft does not reach the contract until
  a new contract version adopts it.
- The console's peer check reads the connecting user from the operating system, per platform; a
  crate it needs goes through the dependency and native-code rules (04 §11) before M2, as our own
  code stays without `unsafe`.
- `X25519MLKEM768` rules out a provider without post-quantum key exchange, such as *ring*.
- Without a proxy, a network that allows web access only through a proxy cannot reach Depot.

## Alternatives considered

- **Wait for the companion API.** Its post-1.0 schedule misses O-86 and its scope includes
  capabilities outside inventory management.
- **Share a Collection file.** Concurrent writers would break the one-instance rule and bypass
  the model thread, authorisation and explicit save.
- **Use periodic file imports.** They can seed a Collection but cannot confirm the outcome of an
  edit or resolve competing updates to a linked record.
- **Authorisation code flow in the system browser for the desktop.** It needs a redirect into the
  app or a local listener; @greluc chose the device code for both builds.
- **An interactive console in the terminal of the running process.** It needs no socket or pipe and
  keeps the protection of the operating-system user, but fetches and sends only while the terminal
  is open. @greluc chose a service with a local console client, which keeps exchanging in the
  background.
- **Single commands, one per call.** Scriptable, but "change, review, then save" would need a second
  persistent intermediate state, and a scheduled job could send without review.
- **A web administration page.** It would be a listener, which rule 1 rules out.
- **Own endpoints for pieces in the shape of the draft.** They would not change with the draft, but
  would not follow its text either; @greluc chose the draft's text as written.
