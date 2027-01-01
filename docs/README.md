# Documentation

> **Doc type:** Living reference — current. Last reviewed: 2026-12-25.

`docs/` is the project's single source of truth ([`AGENTS.md`](../AGENTS.md), "The documentation
is the project"). This file says what belongs where. A new directory or top-level file under
`docs/` gets its row here in the same commit.

| Path | What belongs there |
|---|---|
| [`plan/`](plan/) | The plan, numbered: the owner's initial plan, verbatim and in German (00), its review (01), the survey of reference and other tools (02), requirements (03), architecture (04), roadmap (05), licence analysis (06), modularity and extensibility (07), the extension system (08) |
| [`adr/`](adr/README.md) | Architecture decision records `NNNN-kebab-title.md`, their index and the template `0000-template.md` |
| [`development.md`](development.md) | Maintainability, approval of best practices, development environments, CI, commits and pull request updates |
| [`tool-inventory.md`](tool-inventory.md) | The tools of M0 with their versions and the guidance of their makers, and the proposals that wait for @greluc |
| [`open-points.md`](open-points.md) | The single register of open owner decisions and open verifications (`O-…`) |
| [`cla-signatures.md`](cla-signatures.md) | The public roster of contributors who signed the [CLA](../CLA.md) |
| [`agents/`](agents/) | Per-repository configuration for agents and the engineering skills: issue tracker, triage labels, domain docs |
| [`design/`](design/README.md) | The research of UI and UX practice and of the accessibility standards and laws (R-UI-22), and the design system (R-UI-23); both before the UI is built (ADR-0012) |
| [spec/](spec/README.md) | The specifications of the formats and interfaces that programs or people outside the project read or write: per format a folder with the specification text, a JSON Schema per version (a CDDL schema for CBOR, as Spurwerk Link has, ADR-0026) and examples (ADR-0016 rule 2), for Spurwerk Link also its generated Wireshark dissector (ADR-0027). The Depot draft precedes the first persisted format in M0b. |
| [`user/`](user/README.md) | The user guide: mdBook source in English, its German PO file and the guide's theme (ADR-0019) |
| [`site/`](site/README.md) | The website's own pages in English and German and the template of its specifications (ADR-0016 rule 4) |
| [`runbook/`](runbook/README.md) | Operational procedures: the reference profile for performance measurements; from M0 also the release checklist, the security-review checklist and the opt-in hardware test procedure |
| [`security-reviews/`](security-reviews/README.md) | One record per security review of a parser or network service: what was reviewed, the version, the checklist and the reviewers; from M0b (O-70) |

Diagrams are Mermaid or plain-text trees, never binary files.
