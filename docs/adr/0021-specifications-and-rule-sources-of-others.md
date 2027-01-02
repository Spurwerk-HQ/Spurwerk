# ADR-0021 — Others' formats, protocols and rule sources only as far as their terms carry them without counsel

> **Doc type:** Decision record — Accepted. Last reviewed: 2026-12-25.

- **Status:** Accepted on 2026-12-10 by @greluc; its first consequence superseded by ADR-0025
  on 2026-12-11, and that again for the Z21 and JMRI backends by
  [ADR-0031](0031-z21-and-jmri-backends-before-1-0.md) on 2026-12-18; an exception from rule 1 for
  the analysis of WinTrack plans is decided in
  [ADR-0060](0060-analysis-of-the-wintrack-plan-format-before-1-0.md) on 2026-12-24, and one for
  their import in [ADR-0062](0062-import-of-wintrack-plans-in-m1a-without-the-legal-review.md) the same day;
  one for AnyRail plans in [ADR-0068](0068-import-of-anyrail-plans-in-m1a-from-plan-files-alone.md) on
  2026-12-25
- **Date:** 2026-12-10
- **Deciders:** @greluc
- **Related:** O-17, O-21, O-72 · R-HW-4, R-HW-6 to R-HW-9, R-HW-18, R-CTL-4, R-CTL-8, R-IO-8,
  R-IO-11, R-CHK, R-LIB-3, R-TRK-4 · ADR-0003 · ADR-0004 · ADR-0020 ·
  [06](../plan/06-licence-analysis.md) §3 · [02](../plan/02-tool-survey.md) §5

## Context

Formats and protocols are not protected by software copyright (Directive 2009/24/EC Art. 1(2), UrhG
§69a(2), CJEU C-406/10 para. 39), but the documents that describe them are works with terms of their
own, and so are the standards and regulations behind the rule tables and signal systems. The
research of 2026-12-08 read those terms as far as they could be reached (O-21, O-72,
[06](../plan/06-licence-analysis.md) §3); it is not legal advice:

- the Z21 LAN protocol PDF (version 1.13 of 2023-11-06) keeps its copyright with Modelleisenbahn
  GmbH and needs express consent to reproduce its information or use it in other publications; it
  grants no licence and mentions no implementations;
- BiDiB revision 1.30 grants a royalty-free licence under twelve conditions, among them consent for
  the term "BiDiB" and duties on manufacturer and product IDs;
- having or using the LocoNet Personal Edition counts as accepting its non-commercial terms;
  Märklin's CS2 document sits behind a licence agreement, and no CS3 document was found; the public
  first edition of ESU's ECoS description forbids server implementations and passing it on;
- observing and testing a program one may use cannot be contracted away (UrhG §69d(3)), but a
  manufacturer's built-in catalogue can carry the database right (§87b);
- MOROP allows reprinting the NEM with a specimen copy and asks that they be named as MOROP
  standards; NMRA states copyright in its standards without waiver; the ESO has no copyright (UrhG
  § 5(1)); DB InfraGO's Ril 301 needs its consent for any reproduction passed on to third parties.

@greluc decided on 2026-12-10, on this research alone: no legal counsel and no request to a rights
holder, and what the research does not carry moves after 1.0 (O-21, O-72). The rules below were
rules 5 and 13 of ADR-0004 until he moved them here on the same day.

## Decision

We will build on others' specifications and rule sources only as far as their terms, as read, carry
it:

1. **Formats and protocols** are implemented from their documentation and from observed behaviour,
   after reading the terms of the specification, and only where the terms as read carry it without
   legal counsel or a request to the rights holder, otherwise after 1.0; never from the LocoNet
   Personal Edition. A specification whose terms restrict reproduction (the Z21 LAN protocol, BiDiB,
   the ECoS and Märklin documents) is never committed, shipped, quoted or retold in the repository,
   and code cites it only by section. An undocumented format of a commercial product is imported
   only after O-21 and an accepted ADR for that format, and not before 1.0; commercial tools are
   never decompiled.
2. **Rule tables, signal systems and standard values are our own data:** the NEM, the NMRA
   standards and recommended practices, the ESO and DB InfraGO's Ril 301 feed the rule tables
   (R-CHK), the signal systems (R-CTL-8) and the standard values of the Catalogue (R-LIB-3,
   R-TRK-4) only as values and rules in our own structure, wording and drawings, each entry naming
   its source and edition; the documents' text, tables and figures are never taken. The NEM are
   named as MOROP standards, and the app calls a value conforming to an NEM only where it follows
   the binding standard without deviation (NEM 002).

## Consequences

- Before 1.0 the Z21 and BiDiB systems have direct backends, while LocoNet, Märklin and ECoS
  systems are reached only through the JMRI backend (ADR-0003, O-17), and only documented formats
  of other products are imported (O-21).
- The Z21 backend and the Z21-app server (R-HW-4, R-CTL-4) are built from the PDF, and the
  repository holds no protocol description of our own; a contributor reads the PDF at its source.
- The BiDiB backend (R-HW-7) waits for @greluc's notice to the working group, which asks for
  consent to the term "BiDiB" in the UI and the user guide and which duties on IDs apply to a PC
  program; without the consent the backend moves after 1.0.
- Every entry of a rule table or signal system carries its source and edition, so a new edition of
  a standard is a reviewable change of our data. Ks and Hl, built from Ril 301, stay part of 1.0.
- What the terms leave open stays open after 1.0: the questions of O-21 for LocoNet, Märklin, ECoS
  and undocumented formats, and whether a table that takes over all values of one NMRA table
  reproduces a protected table (O-72).

## Alternatives considered

- **Legal counsel or requests to rights holders before 1.0** — would settle more of the open terms,
  at a cost and a delay that @greluc did not accept for 1.0; what the terms leave open moves after
  1.0 instead.
- **A protocol description of our own in the repository** — the Z21 PDF needs consent to use its
  information in other publications, and a retelling would be such a use.
- **Taking the tables of the standards as they are** — the NEM allow it with a specimen copy, NMRA
  and Ril 301 do not; one rule for every source keeps the data our own.
