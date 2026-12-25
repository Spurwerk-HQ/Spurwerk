# Website

> **Doc type:** Living reference — current. Last reviewed: 2026-12-25.

How `https://spurwerk.org/` is set up and published (ADR-0016 rule 4, ADR-0017 rule 5). What it holds
and how it is built is in [`docs/site/`](../site/README.md). Every setting here is made by @greluc.

## Setting it up

Read at GitHub's documentation of Pages on 2026-12-25.

1. In the repository under *Settings*, *Secrets and variables*, *Actions*, create the repository
   secret `SITE_PUBLISHER`: the name and the postal address for the legal notice, a line each. It is a
   secret because the logs of a public repository show variables. Without it nothing is published.
2. Under *Settings*, *Pages*, choose *GitHub Actions* as the source.
3. On the same page enter `spurwerk.org` as the custom domain.
4. At the DNS provider create these records, without a proxy in between. Keep the TXT record that
   verifies the domain, and create no wildcard record.

   | Type | Name | Value |
   |---|---|---|
   | A | `spurwerk.org` | `185.199.108.153`, `185.199.109.153`, `185.199.110.153`, `185.199.111.153` |
   | AAAA | `spurwerk.org` | `2606:50c0:8000::153`, `2606:50c0:8001::153`, `2606:50c0:8002::153`, `2606:50c0:8003::153` |
   | CNAME | `www` | `spurwerk-hq.github.io` |

5. Switch on *Enforce HTTPS* as soon as GitHub offers it, which takes up to 24 hours.
6. Start the workflow `Website` on `main`.

## Publishing

The workflow [`site.yml`](../../.github/workflows/site.yml) builds the whole site anew, from the pages
on `main` and the signed website part of every published release. It runs when a release is published,
when the pages, the logo or a release key change on `main`, and by hand. A part without a valid
signature stops it, and the site stays as it was.

## Checking

| Step | How its result is checked |
|---|---|
| Open `http://www.spurwerk.org/` | The browser ends at `https://spurwerk.org/` |
| Open the legal notice in both languages | Name and address are right |
| Compare the page of the release key with [`release-keys/`](../../release-keys/README.md) | The keys are the same |
| Open the guide and the specifications of the latest release | Both show its version |
| Open the `$id` of each schema in `docs/spec/` | The schema appears |

## Changing the publisher

Change the secret and start the workflow. The old site stays in the artifacts of its run for one day.
