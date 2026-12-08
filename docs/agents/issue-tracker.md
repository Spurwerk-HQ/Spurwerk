# Issue tracker: GitHub

> **Doc type:** Living reference — current. Last reviewed: 2026-12-08.

The GitHub repository is `Spurwerk-HQ/Spurwerk` in the organisation `Spurwerk-HQ` ("Spurwerk
HQ", O-2, ADR-0016). Issues live in its GitHub Issues and are handled with the `gh` CLI; open
owner decisions and verifications stay in [`docs/open-points.md`](../open-points.md). Reading
needs no approval. Creating, editing, commenting on, labelling or closing
an issue needs @greluc's yes for that action (`AGENTS.md`, "External writes"); so does creating or
changing a label.

## Conventions

- **Create an issue:** `gh issue create --title "..." --body-file <file>`. Write multi-line bodies
  to a file first; no heredocs.
- **Read an issue:** `gh issue view <number> --comments`.
- **List issues:** `gh issue list --state open --json number,title,labels`.
- **Comment:** `gh issue comment <number> --body-file <file>`.
- **Labels:** `gh issue edit <number> --add-label "..."`; only labels that exist (`gh label list`).
- **Close:** `gh issue close <number> --comment "..."`.

Inside a clone `gh` takes the repository from `git remote -v`; elsewhere pass
`--repo Spurwerk-HQ/Spurwerk`.

## Pull requests as a triage surface

Pull requests are not a request surface: a request or a bug goes into an issue, and a pull request
refers to the issue it resolves.

## When a skill says "publish to the issue tracker"

Create a GitHub issue, after @greluc's yes.

## When a skill says "fetch the relevant ticket"

Run `gh issue view <number> --comments`.
