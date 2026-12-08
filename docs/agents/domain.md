# Domain docs

> **Doc type:** Living reference — current. Last reviewed: 2026-12-08.

How agents and the engineering skills read this repository's domain documentation.

## Before exploring, read these

- **[`GLOSSARY.md`](../../GLOSSARY.md)** at the repository root: the glossary.
- **[`docs/adr/`](../adr/README.md)**: the ADRs that touch the area you are about to work in, and
  [`docs/open-points.md`](../open-points.md) for what is still undecided.
- **[`docs/plan/04-architecture.md`](../plan/04-architecture.md)** §3–§5 for the crate map and the
  domain model.

## File structure

The repository is single-context: one glossary and one ADR folder, no `GLOSSARY-MAP.md`.

```text
/
├── GLOSSARY.md
├── docs/
│   ├── adr/
│   ├── open-points.md
│   └── plan/
└── …                 (workspace layout fixed in M0)
```

## Use the glossary's vocabulary

When your output names a domain concept (an issue title, a type or test name, a commit message),
use the term as `GLOSSARY.md` defines it and avoid the synonyms it lists under _Avoid_. Model
railway terms differ between scales, countries and manufacturers; the glossary fixes one English
term per concept and names its German equivalent.

If a concept is not in the glossary yet, either you are inventing language the project does not
use (reconsider) or there is a real gap: add the term to `GLOSSARY.md` in the same change.

## Flag ADR conflicts

If your output contradicts an existing ADR, say so explicitly rather than overriding it silently:

> _Contradicts ADR-0003 (hardware only behind the hardware abstraction), but worth reopening
> because…_
