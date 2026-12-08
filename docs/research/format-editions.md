# Editions of ECMA-404, the ZIP application note and Fluent (O-57)

> **Doc type:** Historical record — research findings for the ticket https://github.com/Spurwerk-HQ/Spurwerk/issues/14; kept on a research branch, never merged. Last reviewed: 2026-12-08.

## Question

What are the current editions of ECMA-404 (JSON), PKWARE's ZIP application note (APPNOTE.TXT) and the Project Fluent syntax specification, and what differs from the editions the format register assumes?

## Answer

All three editions the register leaves open or provisional can now be named. None of them is newer than the plan expects, so no writer rule changes. The one new fact of substance is on the JSON side: RFC 8259 is unchanged as a document, but five of its errata were verified on 2026-05-28. One of them, EID 5318, changes the ABNF so that a literal solidus `/` is no longer in the RFC grammar. ECMA-404 still allows it. That needs a short decision, set out below.

| Format | Edition in the plan (04 §6.1) | Current edition and date (checked 2026-12-08) | Differs? |
|---|---|---|---|
| ECMA-404 | "verified in M0 (O-57)", no edition named | 2nd edition, December 2017. The 1st edition (October 2013) is archived, and Ecma lists no newer edition or revision | Gap: fill in |
| ISO/IEC 21778 | not named | ISO/IEC 21778:2017, edition 1, published 2017-11-15, confirmed 2023 | Not in the plan (optional) |
| RFC 8259 | RFC 8259 (2017-12) | Internet Standard, STD 90, December 2017. Not obsoleted or updated. 16 errata: 5 Verified, 3 Held, 8 Rejected | Same edition. The errata are new to the plan |
| RFC 7493 (I-JSON) | RFC 7493 (2015-03) | Proposed Standard, March 2015. Not obsoleted or updated. 2 errata, both only Reported | No |
| PKWARE APPNOTE.TXT | 6.3.10 (2022-11), "the current release confirmed in M0" | 6.3.10, FINAL, revised 1 November 2022. Nothing newer is on PKWARE's servers | No: confirmed |
| ISO/IEC 21320-1 | not named | ISO/IEC 21320-1:2015, edition 1, references APPNOTE **6.3.3**, confirmed again 2026-09-28 | Not in the plan (optional) |
| Fluent syntax | "Verified in M0 (O-57)" | Fluent Syntax 1.0, tag `v1.0.0`, 2019-04-17. Still the only release after 0.9, and the grammar file has had no grammar change since | Gap: fill in |
| `fluent-bundle` (ADR-0006) | 0.16.0 | 0.16.0 (2025-05-22) is still the newest | No |

What to do:
- Write the three editions into the register.
- Decide how the JSON writer handles `/`. Writing it escaped as `\/` conforms to ECMA-404 and to RFC 8259 both with and without EID 5318.
- Optionally name ISO/IEC 21778 and ISO/IEC 21320-1 as related standards.
- O-57 can be marked found on 2026-12-08. Its own text still requires a re-check before the first writer in M0.

## Findings

### 1. ECMA-404

- **Current edition:** Ecma's page for ECMA-404, "The JSON data interchange syntax", names the **2nd edition, December 2017**. Under "Archives" it lists the "1st edition, October 2013". It mentions no revision in progress or newer edition. Under "Classification" it gives "ISO/IEC number 21778" ([Ecma, ECMA-404](https://ecma-international.org/publications-and-standards/standards/ecma-404/), 2nd edition, checked 2026-12-08). No Ecma or TC39 source naming a 3rd edition was found. A search turned up none, but the absence of a statement is not proof.
- **Content of the 2nd edition** ([ECMA-404 2nd edition PDF](https://ecma-international.org/wp-content/uploads/ECMA-404_2nd_edition_december_2017.pdf), checked 2026-12-08):
  - TC39 developed it, and the General Assembly of December 2017 adopted it.
  - The Introduction states that this specification and RFC 8259 are "intended to be identical" in the syntax they define.
  - Clause 3 (Normative references) cites RFC 8259. It says the two documents use different formalisms for the same syntactic language. If a difference is found, Ecma and the IETF will work together to update both.
  - Clause 9 (String): all code points may appear unescaped except quotation mark, reverse solidus and U+0000 to U+001F. `\/` is an allowed escape of the solidus, but the escape is not required.
- **ISO/IEC 21778:2017** ([ISO, committee catalogue page 71616](https://committee.iso.org/standard/71616.html?browse=ics), checked 2026-12-08):
  - Title "Information technology — The JSON data interchange syntax", edition 1.
  - Published 2017-11-15. Stage 90.93 "International Standard confirmed", 2023-03-06. "last reviewed and confirmed in 2023". No revision under development is shown.
  - Its abstract matches the scope text of ECMA-404 2nd edition.
  - The main page www.iso.org/standard/71616.html refused automated reading (HTTP 403).
- **Relation to RFC 8259:**
  - RFC 8259 §1.2 calls its reference to ECMA-404 normative, "not with the usual meaning" that implementers must consult it. The reference only emphasises that the specifications define "JSON text" consistently.
  - §1.2 also notes that ECMA-404 allows practices RFC 8259 recommends avoiding.
  - The [ECMA-404] reference entry is undated ("Standard ECMA-404") ([RFC 8259 HTML](https://www.rfc-editor.org/rfc/rfc8259.html), checked 2026-12-08).

### 2. RFC 8259 and RFC 7493 (I-JSON)

- **RFC 8259 status:**
  - Internet Standard, STD 90, December 2017. Obsoletes RFC 7159.
  - The RFC Editor lists no "Obsoleted by" and no "Updated by" ([RFC Editor info page](https://www.rfc-editor.org/info/rfc8259), checked 2026-12-08).
  - The datatracker lists the same: "RFC - Internet Standard (December 2017)", "also known as STD 90", no updating document ([IETF datatracker](https://datatracker.ietf.org/doc/rfc8259/), checked 2026-12-08).
- **RFC 8259 errata** ([RFC Editor errata list](https://errata.rfc-editor.org/rfc8259), checked 2026-12-08): 16 in total, of which 5 Verified, 3 Held for Document Update and 8 Rejected. All five verified errata were verified on 2026-05-28:
  - **EID 5318** (labelled Editorial, §7; [erratum page](https://errata.rfc-editor.org/eid5318)): `unescaped = %x20-21 / %x23-5B / %x5D-10FFFF` becomes `unescaped = %x20-21 / %x23-2E / %x30-5B / %x5D-10FFFF`.
    - The ABNF now excludes U+002F from `unescaped`, so a literal `/` inside a string matches only through the escape `\/`.
    - The prose of §7 is unchanged. It still says only the quotation mark, the reverse solidus and U+0000 to U+001F "MUST be escaped". §10 still requires generated text to "strictly conform to the JSON grammar".
    - *My reading* (uncertain, not stated by the RFC Editor): an RFC-8259 generator that follows the verified erratum writes `/` as `\/`, while ECMA-404 §9 allows both forms. Writing `\/` satisfies both. Every conforming reader accepts both, so the choice affects only what we write.
  - **EID 7600** (Technical, §6; [erratum page](https://errata.rfc-editor.org/eid7600)): "Leading zeros are not allowed" becomes "Leading zeros in the integer component beyond the units digit are not allowed". This aligns the prose with the unchanged ABNF: `0.1` and exponents like `1E01` are valid.
  - **EID 7603** (Technical, §1): a string is a sequence of Unicode "code points", not "characters". A terminology change, with no change to the accepted set.
  - **EID 7383** (Technical, §3): hex digits of the `false` and `null` rules in upper case. Same bytes.
  - **EID 5210** (Editorial): the "STD: 90" boilerplate.
  - **Held for Document Update:**
    - EID 7650: rename the `char` rule.
    - EID 8438: the ECMA-404 URL, held 2025-05-29.
    - EID 9095: the `charset` note in the media-type registration, reported 2026-08-06 and held 2026-12-02.
- **RFC 7493 status:**
  - Proposed Standard, March 2015. No "Obsoleted by" or "Updated by" ([RFC Editor info page](https://www.rfc-editor.org/info/rfc7493); [IETF datatracker](https://datatracker.ietf.org/doc/rfc7493/), checked 2026-12-08).
  - The datatracker lists no draft replacing it.
- **RFC 7493 errata** ([RFC Editor errata list](https://errata.rfc-editor.org/rfc7493), checked 2026-12-08): two, both Technical and both only **Reported** (not verified):
  - EID 5354 (§2.2) proposes the exact-integer bound 2^53 instead of 2^53−1.
  - EID 6861 (§2.1) proposes applying the surrogate/noncharacter ban to all string values.
  - Neither changes the plan's rules.
- **RFC 7493 rules** ([RFC 7493 HTML](https://www.rfc-editor.org/rfc/rfc7493.html), checked 2026-12-08). The rules the plan summarises match:
  - §2.1: UTF-8; no surrogate or noncharacter code points.
  - §2.2: numbers beyond binary64 magnitude or precision SHOULD NOT appear; "RECOMMENDED to encode them in JSON string values".
  - §2.3: no duplicate member names.
  - The plan's rule "integers outside ±(2^53−1) as strings" is consistent and stricter.
  - The plan does not mention three protocol-design recommendations of RFC 7493: §4.1 top-level object or array, §4.3 dates as ISO 8601 strings, §4.4 binary data as base64url. They are SHOULD/RECOMMENDED, not conformance rules.

### 3. PKWARE APPNOTE.TXT

- **Current version.** The file served by PKWARE carries the header "Version: 6.3.10 / Status: FINAL - replaces version 6.3.9 / Revised: Nov 01, 2022" ([PKWARE CDN copy](https://pkware.cachefly.net/webdocs/casestudies/APPNOTE.TXT); the same header appears in [PKWARE's download storage](https://pkwaredownloads.blob.core.windows.net/pkware-general/Documentation/APPNOTE-6.3.10.TXT), checked 2026-12-08).
- **No newer version found.** `APPNOTE-6.3.11.TXT` and `APPNOTE-6.4.0.TXT` return HTTP 404 on both PKWARE hosts, and a web search found no 6.3.11.
- **PKWARE's landing page** (§1.5.2 of the note names http://www.pkware.com/appnote) redirects to support.pkware.com/pkzip/appnote and then to a Salesforce community page. That page did not render for an automated reader.
- **Stale legacy link.** The old "always latest" URL www.pkware.com/documents/casestudies/APPNOTE.TXT redirects to **6.3.9** (revised July 15, 2020), not to 6.3.10.
- **Changes between versions.** The plan names 6.3.10, which is the current version, so there is no difference. The change log in §2.2 of 6.3.10 lists the changes since 6.3.3, the edition ISO/IEC 21320-1 references:
  - 6.3.4 (10/01/2014): address change.
  - 6.3.5 (dated "11/31/2018" in the source, an impossible date):
    - documented methods 16 and 99;
    - marked legacy algorithms as no longer suitable for use (§4.4.5.1);
    - clarified the MS-DOS time format (§4.4.6);
    - assigned an extra-field ID for timestamps;
    - used MAY/SHOULD/MUST more consistently.
  - 6.3.6 (04/26/2019): typo fix (§4.4.1.3).
  - 6.3.7 (header "Revised: June 01, 2020"):
    - added the Zstandard method ID;
    - marked the intended use of general purpose bit 14;
    - added the Data Stream Alignment extra field (§4.6.11).
  - 6.3.8 (header "Revised: June 15, 2020"):
    - resolved the Zstandard method ID conflict (§4.4.5);
    - added further method IDs.
  - 6.3.9 (header "Revised: July 15, 2020"): typo fix in §4.6.11.
  - 6.3.10 (Nov 01, 2022):
    - "Added several z/OS attribute values for APPENDIX B";
    - added further third-party extra-field mappings.
  - Header dates for 6.3.7 to 6.3.9 come from their own files on PKWARE's download storage ([6.3.7](https://pkwaredownloads.blob.core.windows.net/pkware-general/Documentation/APPNOTE-6.3.7.TXT), [6.3.8](https://pkwaredownloads.blob.core.windows.net/pkware-general/Documentation/APPNOTE-6.3.8.TXT), [6.3.9](https://pkwaredownloads.blob.core.windows.net/pkware-general/Documentation/APPNOTE-6.3.9.TXT), checked 2026-12-08). The change log itself gives no dates for them.
  - None of these changes touches the stored method, deflate, ZIP64 or the UTF-8 flag.
- **Features that matter for a Project file** (APPNOTE 6.3.10, checked 2026-12-08):
  - **Stored entries** (ADR-0005): §4.4.5 method "0 - The file is stored (no compression)".
  - **Other compression methods:** "8 - The file is Deflated". "93 - Zstandard (zstd) Compression". "20 - deprecated (use method 93 for zstd)".
  - **UTF-8 names:**
    - §4.4.4 bit 11, "Language encoding flag (EFS)": if set, filename and comment "MUST be encoded using UTF-8".
    - Appendix D.2: the Unicode Standard 4.1.0 or later, with no byte order mark.
    - D.5: bit 11 implies nothing about file content.
  - **Info-ZIP Unicode Path extra field:**
    - §4.6.9, header ID 0x7075. Fields: version (1 byte, currently 1), CRC-32 of the header file name, UTF-8 name.
    - D.6 describes it as an alternative for when bit 11 is "not desirable", for example for backward compatibility. A writer that sets bit 11 does not need it.
  - **ZIP64:**
    - §4.3.14 "Zip64 end of central directory record" and §4.3.15 "Zip64 end of central directory locator".
    - The extended-information extra field 0x0001 holds 8-byte sizes and offsets when a 32-bit field is 0xFFFFFFFF.
    - §4.4.3.2 "version needed to extract": 4.5 for ZIP64, 2.0 for Deflate.
  - **Data descriptor:**
    - §4.4.4 bit 3: CRC and sizes are zero in the local header and follow the data.
    - §4.3.9.1/2: sizes are 8 bytes in ZIP64 archives.
    - §4.3.9.4: "When writing ZIP files, implementors SHOULD include the signature value" 0x08074b50.
  - **Encryption:** not used by the plan. §4.4.5.1 (since 6.3.5) marks the legacy algorithms as no longer suitable.
- **ISO/IEC 21320-1:2015**, "Document Container File — Part 1: Core":
  - Edition 1, published 2015-10-20. Stage 90.93 "International Standard confirmed", 2026-09-28: "last reviewed and confirmed in 2026. Therefore this version remains current" ([ISO, committee catalogue page 60101](https://committee.iso.org/standard/60101.html?browse=ics), checked 2026-12-08).
  - Its abstract "normatively references the Zip File Format Specification version 6.3.3 of PKWARE® Inc."
  - The first-page preview ([IEC preview via VDE Verlag](https://assets.vde-verlag.de/iec-normen/preview-pdf/info_isoiec21320-1%7Bed1.0%7Den.pdf), checked 2026-12-08) shows the normative references APPNOTE 6.3.3, IETF RFC 1951 (deflate) and ISO/IEC 10646:2014, and a clause "5.2 Annotations to Appnote".
  - The restrictions themselves (clause 5) were **not reached**: the preview stops after clause 3, and iso.org refused automated reading.
  - It matters only if the Project file is to claim conformance to the ISO container profile. The register does not claim that.

### 4. Project Fluent syntax

- **Current version: Fluent Syntax 1.0.**
  - Tag `v1.0.0`, commit `ce153b3e…`, release "Fluent Syntax 1.0", published 2019-04-17T07:18:15Z.
  - All earlier releases (0.1 to 0.9) are flagged as pre-releases. No release or tag after `v1.0.0` exists ([GitHub releases API](https://api.github.com/repos/projectfluent/fluent/releases); [tags API](https://api.github.com/repos/projectfluent/fluent/tags), checked 2026-12-08).
  - The release page shows the date without a year. The year comes from the API.
- **Changes after 1.0:** none to the grammar.
  - `spec/CHANGELOG.md` tops out at "## 1.0.0 (April 17, 2019)", with no Unreleased section. 1.0 has "no grammar changes compared to version 0.9" ([spec/CHANGELOG.md](https://raw.githubusercontent.com/projectfluent/fluent/main/spec/CHANGELOG.md), checked 2026-12-08).
  - The grammar file `spec/fluent.ebnf`, which `spec/README.md` names as the definition of the grammar, has one commit after the 1.0 tag. That commit, 2019-06-18 (#265), changes a single comment line from `syntax/abstract.mjs` to `syntax/abstract.js` ([commits on spec/fluent.ebnf](https://api.github.com/repos/projectfluent/fluent/commits?path=spec/fluent.ebnf&per_page=5); [commit 94dae4de9d](https://api.github.com/repos/projectfluent/fluent/commits/94dae4de9d), checked 2026-12-08).
  - The repository is still maintained, but its later commits are tooling, documentation and fixture typos. Latest: 2026-01-02, renaming the default branch to `main` ([commits API](https://api.github.com/repos/projectfluent/fluent/commits?per_page=15), checked 2026-12-08).
- **Compatibility promise.** The 1.0 release notes commit to "no braking changes to the syntax and to the AST during the 1.x lifetime" (sic). `spec/compatibility.md` allows new features in 1.x only "as extensions to the 1.0 syntax and the AST", and reserves breaking changes for a 2.0 ([spec/compatibility.md](https://raw.githubusercontent.com/projectfluent/fluent/main/spec/compatibility.md), checked 2026-12-08).
- **Reference implementations in Rust:**
  - `fluent-bundle` 0.16.0 (2025-05-22, Apache-2.0 OR MIT) is the newest version ([crates.io API](https://crates.io/api/v1/crates/fluent-bundle), checked 2026-12-08).
  - `fluent-syntax` 0.12.0 (crates.io 2025-05-22; its changelog says "May 20, 2025") is the newest version ([crates.io API](https://crates.io/api/v1/crates/fluent-syntax), checked 2026-12-08).
  - Neither the fluent-rs README, the crate READMEs nor the docs.rs page of `fluent-syntax` 0.12.0 names a syntax version.
  - The `fluent-syntax` changelog last names one at 0.9.0 (March 26, 2019): "Update to Fluent Syntax 0.9" ([fluent-syntax CHANGELOG](https://raw.githubusercontent.com/projectfluent/fluent-rs/main/fluent-syntax/CHANGELOG.md), checked 2026-12-08).
  - Since 1.0 has the grammar of 0.9, this amounts to the 1.0 grammar. That is an inference, not a claim the crate makes.
  - 0.11.1 (March 16, 2024) "Treat tab as text, not whitespace", in line with the spec.

### 5. Other rows of the format register

Only the Zstandard row was rechecked. RFC 8878 (Informational, February 2021) is "updated by" RFC 9659 (Informational, September 2024), and neither is obsoleted ([RFC 8878](https://www.rfc-editor.org/info/rfc8878); [RFC 9659](https://www.rfc-editor.org/info/rfc9659), checked 2026-12-08). This matches the register. No other row was checked, so none is reported as outdated.

## Differences from the plan

| Document and section | What it states | What the source states | Suggested correction |
|---|---|---|---|
| 04 §6.1, JSON row, "Edition" | "the ECMA-404 edition verified in M0 (O-57)" | ECMA-404 2nd edition, December 2017. Ecma lists no newer edition. Identical text as ISO/IEC 21778:2017, confirmed 2023 | "ECMA-404 2nd edition (2017-12), also ISO/IEC 21778:2017" and the check date 2026-12-08 |
| 04 §6.1, JSON row; 04 §6; ADR-0013 rule 6 | "RFC 8259 (2017-12)"; no mention of errata | RFC 8259 unchanged and not updated, but 5 errata verified 2026-05-28. EID 5318 removes U+002F from `unescaped` in the ABNF, while ECMA-404 §9 and the RFC 8259 §7 prose allow a literal `/` | Name "RFC 8259 with its verified errata". Ask @greluc whether writers emit `/` as `\/`, which conforms to both readings, and record the answer in §6 and ADR-0013 rule 6 |
| 04 §6.1, ZIP row | "6.3.10 (2022-11) is the newest edition found; the current release confirmed in M0 (O-57)" | 6.3.10, FINAL, revised 2022-11-01. No 6.3.11 or 6.4.0 on PKWARE's servers. PKWARE's legacy "latest" link still points to 6.3.9 | "6.3.10 (2022-11-01)", confirmed at PKWARE on 2026-12-08. Keep the M0 re-check that O-57 requires before the first writer |
| 04 §6.1, Fluent row | "Verified in M0 (O-57)" | Fluent Syntax 1.0 (`v1.0.0`, 2019-04-17), the only release since. 1.x allows only backwards-compatible extensions | "Fluent Syntax 1.0 (2019-04-17); 1.x extensions are backwards compatible" |
| 04 §6.1, introduction | "Editions were checked at the source on 2026-12-07" | The editions above were checked on 2026-12-08 | Name the date per row, or add a dated note for the JSON, ZIP and Fluent rows |
| ADR-0006 rule 2 and context | Fluent edition "that the format register … names, verified in M0, O-57"; `fluent-bundle` 0.16.0 | Register edition: 1.0. `fluent-bundle` 0.16.0 is still the newest version. `fluent-syntax` claims "Fluent Syntax 0.9", which has the same grammar as 1.0 | No change to the rule, which points to the register. Optionally note that the crates name 0.9, which has the 1.0 grammar |
| ADR-0013 context | "RFC 8259 … which references ECMA-404 normatively" | RFC 8259 §1.2: normative "not with the usual meaning" that implementers need it. The reference entry is undated | Optional wording: "references ECMA-404, to state that both define the same syntax" |
| 04 §6.1, ZIP row (scope) | APPNOTE only | ISO/IEC 21320-1:2015 (confirmed 2026-09-28) profiles ZIP on APPNOTE 6.3.3 | Optional: name it as not claimed, or decide whether `.spwk` should conform to it (its clause 5 restrictions not yet read) |
| docs/open-points.md, O-57 | "open" | The three editions are found (above) | Dated note "editions found 2026-12-08". Status as @greluc decides; the M0 re-check stays |

## Not reached or uncertain

- **PKWARE's landing page.** pkware.com/appnote redirects to a Salesforce community page that did not render for an automated reader. "6.3.10 is current" therefore rests on two things: the files PKWARE serves (its CDN and its Azure download storage, the redirect target of pkware.com), and the 404 for `APPNOTE-6.3.11.TXT` and `APPNOTE-6.4.0.TXT`. No PKWARE page explicitly saying "latest" was found. That pkware.cachefly.net belongs to PKWARE is inferred from its use for PKWARE's documents. The Azure host is established by pkware.com's own redirect.
- **ISO/IEC 21320-1 clause 5** ("Annotations to Appnote": allowed compression methods, ZIP64, encryption, name encoding) was not reached. iso.org returned HTTP 403, the former ITTF free-standards page is closed, and the preview stops after clause 3.
- **www.iso.org pages** for 21778 and 21320-1 returned HTTP 403. The data comes from the committee.iso.org mirror of the same catalogue. That page lists undated future stages (90.20 to 95.99) as the usual template, not as events.
- **ECMA-404 revision work.** No statement from Ecma or TC39 about revision work was found. The absence on Ecma's page is not proof that none exists.
- **EID 5318.** The consequence for writers is my reading of the corrected ABNF together with RFC 8259 §10. The RFC Editor's verification carries no explanatory note.
- **fluent-rs and the syntax version.** The crates do not state "Fluent Syntax 1.0". That they implement it is inferred from "Update to Fluent Syntax 0.9" and the spec's "no grammar changes compared to version 0.9".
- **Other register rows** (PDF, SVG, PNG, TOML, JSON Schema, 3MF, glTF, CSV and the rest) were not rechecked.

## Sources

All checked 2026-12-08.

- Ecma International, "ECMA-404 — The JSON data interchange syntax", 2nd edition (December 2017), https://ecma-international.org/publications-and-standards/standards/ecma-404/
- Ecma International, ECMA-404 2nd edition PDF, December 2017, https://ecma-international.org/wp-content/uploads/ECMA-404_2nd_edition_december_2017.pdf
- ISO, ISO/IEC 21778:2017 "Information technology — The JSON data interchange syntax", edition 1, https://committee.iso.org/standard/71616.html?browse=ics
- RFC Editor, RFC 8259 info page, December 2017, https://www.rfc-editor.org/info/rfc8259
- RFC Editor, RFC 8259 HTML, December 2017, https://www.rfc-editor.org/rfc/rfc8259.html
- RFC Editor, errata for RFC 8259, https://errata.rfc-editor.org/rfc8259 ; EID 5318, https://errata.rfc-editor.org/eid5318 ; EID 7600, https://errata.rfc-editor.org/eid7600
- IETF datatracker, RFC 8259, https://datatracker.ietf.org/doc/rfc8259/
- RFC Editor, RFC 7493 info page, March 2015, https://www.rfc-editor.org/info/rfc7493
- RFC Editor, RFC 7493 HTML, March 2015, https://www.rfc-editor.org/rfc/rfc7493.html
- RFC Editor, errata for RFC 7493, https://errata.rfc-editor.org/rfc7493
- IETF datatracker, RFC 7493, https://datatracker.ietf.org/doc/rfc7493/
- PKWARE, APPNOTE.TXT 6.3.10 (revised 2022-11-01), https://pkware.cachefly.net/webdocs/casestudies/APPNOTE.TXT and https://pkwaredownloads.blob.core.windows.net/pkware-general/Documentation/APPNOTE-6.3.10.TXT
- PKWARE, APPNOTE.TXT 6.3.9 (2020-07-15), 6.3.8 (2020-06-15), 6.3.7 (2020-06-01), https://pkwaredownloads.blob.core.windows.net/pkware-general/Documentation/APPNOTE-6.3.9.TXT (likewise -6.3.8.TXT and -6.3.7.TXT)
- PKWARE, legacy link www.pkware.com/documents/casestudies/APPNOTE.TXT (redirects to 6.3.9) and www.pkware.com/appnote (redirects to support.pkware.com, then pkware.my.site.com, which did not render)
- ISO, ISO/IEC 21320-1:2015 "Information technology — Document Container File — Part 1: Core", edition 1, https://committee.iso.org/standard/60101.html?browse=ics
- IEC (via VDE Verlag), ISO/IEC 21320-1 ed. 1.0 preview, https://assets.vde-verlag.de/iec-normen/preview-pdf/info_isoiec21320-1%7Bed1.0%7Den.pdf
- Project Fluent, fluent repository releases and tags (Fluent Syntax 1.0, 2019-04-17), https://api.github.com/repos/projectfluent/fluent/releases , https://api.github.com/repos/projectfluent/fluent/tags , https://github.com/projectfluent/fluent/releases/tag/v1.0.0
- Project Fluent, spec/CHANGELOG.md, spec/README.md, spec/compatibility.md, https://raw.githubusercontent.com/projectfluent/fluent/main/spec/
- Project Fluent, commit history of spec/fluent.ebnf and commit 94dae4de9d, https://api.github.com/repos/projectfluent/fluent/commits?path=spec/fluent.ebnf&per_page=5
- crates.io, `fluent-bundle` (0.16.0) and `fluent-syntax` (0.12.0), https://crates.io/api/v1/crates/fluent-bundle , https://crates.io/api/v1/crates/fluent-syntax
- Project Fluent, fluent-rs README and fluent-syntax CHANGELOG, https://raw.githubusercontent.com/projectfluent/fluent-rs/main/README.md , https://raw.githubusercontent.com/projectfluent/fluent-rs/main/fluent-syntax/CHANGELOG.md
- RFC Editor, RFC 8878 (February 2021) and RFC 9659 (September 2024) info pages, https://www.rfc-editor.org/info/rfc8878 , https://www.rfc-editor.org/info/rfc9659
