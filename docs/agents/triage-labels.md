# Triage labels

> **Doc type:** Living reference — current. Last reviewed: 2026-12-08.

The engineering skills speak of five triage roles. This table maps each role to the label string
on `Spurwerk-HQ/Spurwerk`; when a skill names a role, apply the label from the second column.

| Role in the skills | Label on GitHub | Meaning |
|---|---|---|
| `needs-triage` | `needs-triage` | @greluc needs to evaluate the issue |
| `needs-info` | `needs-info` | Waiting for the reporter to give more information |
| `ready-for-agent` | `ready-for-agent` | Fully specified, ready for an agent working alone |
| `ready-for-human` | `ready-for-human` | Needs a human to implement it |
| `wontfix` | `wontfix` | Will not be acted on |

The issue forms in `.github/ISSUE_TEMPLATE/` apply `needs-triage` to every issue opened with
them. Applying or removing a label is an external write and needs @greluc's yes for that action
([`AGENTS.md`](../../AGENTS.md), "External writes"). The `wayfinder:*` labels belong to
`/wayfinder` ([`issue-tracker.md`](issue-tracker.md), "Wayfinding operations") and never share an
issue with a triage label.
