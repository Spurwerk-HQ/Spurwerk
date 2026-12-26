# Runbook

> **Doc type:** Living reference — current. Last reviewed: 2026-12-25.

Operational procedures: how the project's machines are set up for a measurement or a check, and
how a release, a security review or a hardware test is carried out. Each procedure says what it
needs, its steps, and how its result is checked.

| Procedure | What it covers |
|---|---|
| [Reference profile](reference-profile.md) | Applying and checking the reference profile of [03](../plan/03-requirements.md) §4.17 on the reference hardware before a performance target is measured |
| [Release checklist](release.md) | Making and checking a pre-release and a release, with every point that the acceptance of M9 names (O-70, R-SEC-6, R-SEC-12) |
| [Website](website.md) | Setting up, publishing and checking `https://spurwerk.org/` (ADR-0016, ADR-0017) |
| [Security-review checklist](security-review.md) | Reviewing a new parser or network service, and the record in `docs/security-reviews/` (O-70) |
| [Screen-reader pass through the user guide](user-guide-screen-reader.md) | Reading the guide with a screen reader per milestone (ADR-0019) |
| [Screen-reader check of the app](app-screen-reader.md) | Planning, wiring, driving and the emergency stop with NVDA, Narrator and Orca before 1.0 (O-73) |
| [Check of exported PDFs](pdf-check.md) | A layout book of every document kind, checked by a person (ADR-0013 rule 7) |
| [Hardware-test procedure](hardware-test.md) | Asking for, running and recording an opt-in test on real hardware, and capturing its traffic (O-69) |
| [Test machines](test-machines.md) | The machine, runner or container behind each minimum version of the platform table, and the gaps (O-40, O-68) |
| [Registering the media types](media-types.md) | The drafts of the two IANA registrations and their submission (ADR-0038, O-91) |
