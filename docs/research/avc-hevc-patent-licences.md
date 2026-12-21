# AVC and HEVC patent pool terms for a free GPL decoder

> **Doc type:** Historical record — research findings for the ticket https://github.com/Spurwerk-HQ/Spurwerk/issues/201; kept on a research branch, never merged. Last reviewed: 2026-12-21.

> **This is not legal advice.** It reports what the licensors' own documents and the projects' own
> pages state, as read on 2026-12-21. Where a document does not say something, this file says so and
> does not fill the gap. Whether and how the terms bind one individual who distributes a free
> GPL-3.0-or-later program, and whether the patents are valid or infringed, needs legal counsel.

## Question

What do the licence agreements of the AVC/H.264 pool (Via LA) and of both HEVC pools (HEVC Advance,
and the former Via LA HEVC/VVC programme, both now administered by Access Advance) say about a
decoder in software that an individual distributes free of charge under GPL-3.0-or-later?

1. Who is the licensee, what counts as a unit, a copy or a "Sale", and whether a free download is one.
2. Duties below the free thresholds (registration, reports), and whether the thresholds apply to an
   individual.
3. The expiry of each pool's essential patents in Germany, the EU and the US.
4. Whether the same applies to decoding HEIC photos (HEVC still images in HEIF).
5. How comparable free projects handle it.

Context: Spurwerk plans pure-Rust H.264 and H.265 decoders compiled into the program (ADR-0047),
released free of charge as GitHub artefacts by one individual in Germany, recording by stream copy
without an encoder, and possibly HEIC decoding (ADR-0041 rule 1).

## Answer (short)

- **Licensee.** In all three pools the licensee is the party that makes and distributes ("Sells")
  the product, not the end user. The only AVC licence text that could be read, a 2007 copy filed
  with the US SEC, defines "Sale" to include copying, transfer and distribution with no price
  element, so a free download reads as a Sale there; the current AVC agreement was not available.
  HEVC Advance licenses "parties that Sell" software and its FAQ says HEVC software downloaded by
  users "in general" requires a licence, with unnamed exceptions. The former Via LA programme
  charges for products "Sold to End Users by a Licensee"; its agreement was not available.
- **Thresholds.** AVC and the former Via LA HEVC/VVC programme charge $0 for the first 100,000 units
  a year, for one legal entity per group; HEVC Advance has no free tier, only a $25,000 annual
  credit for enterprises that owe royalties and are in compliance, and its July 2026 overview lists
  software at $1.00 (Region 1, which includes the EU and the US) per copy on the best terms. In the
  2007 AVC text a "Legal Entity" is a corporation, company, partnership "or other entity"; whether a
  natural person qualifies is not stated. Every tier, the $0 one included, presupposes a signed
  licence; reports in the 2007 AVC text are tied to royalty payments "if any". No document read
  addresses free or open-source software or an individual.
- **Expiry.** No pool states when its last patent expires. HEVC Advance gives estimated expiry dates
  per patent: for Main/Main10 the last listed dates are 2034-01-06 in Germany and the EU and
  2036-07-25 in the US; with optional features and other profiles, 2040-03-11 (Germany, EU) and
  2041-05-21 (US). The AVC and former Via LA lists give no dates for active patents; sample checks
  of their newest entries on Google Patents show estimated expiries up to 2037-10 in Europe and the
  US. Its general terms say HEVC Advance licences renew in five-year terms "until all Licensors’
  essential patents have expired".
- **HEIC.** Every document read licenses the HEVC standard as a whole (HEVC Advance: all profiles of
  versions 1 to 10); none has a separate term or exemption for still images, HEIF or HEIC. A HEIC
  decoder is an HEVC decoder under the same terms.
- **Comparable projects.** Firefox relies on Cisco's OpenH264 binary, for which Cisco pays the AVC
  royalties, downloaded from Cisco; Fedora builds OpenH264 but lets Cisco distribute it and switches
  Firefox's automatic download off; VideoLAN states that software patents do not apply to VLC under
  French and European law; Debian will not knowingly distribute patent-encumbered software;
  the Freedesktop SDK ships FFmpeg without its H.264 and HEVC decoders. None of the four pure-Rust
  decoders states a patent position beyond `rusty_h265`'s note that it "makes no licensing
  representation".

## 1. Licensee, unit and "Sale"

### AVC/H.264 — Via LA

- **Programme page** (patent list of 2026-11-01): a unit is a decoder, an encoder or a product with
  one of each; per calendar year units 1–100,000 cost $0, 100,001–5,000,000 $0.20, above that $0.10;
  the $0 tier is "available to one legal entity in an affiliated group"; enterprise cap $9.75
  million a year. Operating-system products follow the same fees, and their end users may use them
  for personal, consumer and internal business purposes. The page says royalties are "apportioned
  throughout the AVC/H.264 value chain" and states nothing about free or open-source software. The
  current agreement is not linked; the page links only its Attachment 1 (patent list).
- **Agreement text.** The only full agreement found is an AVC Patent Portfolio License dated
  2007-10-01 between MPEG LA (now Via LA) and a licensee, filed as an exhibit with the US SEC. It is
  older than today's terms, which may differ. In it:
  - §1.39 defines "Sale" to include any sale, rental, lease, licence, "copying, transfer,
    reproduction" or Transmission of an AVC Product, directly or through a chain of distribution;
    there is no price element. A copy given away is therefore a "Sale" in that text, and royalties
    under §3.1.1 are per unit Sold.
  - §1.10 defines an AVC Product as anything that contains a fully functioning AVC decoder,
    encoder or codec; §1.30 includes software.
  - The grant (§2.1) goes to the licensee to make and sell AVC Products, with a use right for
    Consumers (§1.22: natural persons using AVC video in a personal capacity, not for
    remuneration). End users do not take the licence; they rely on the licensee's.
  - No section mentions distribution free of charge or without remuneration.
- **Conclusion from the documents:** under the 2007 text the distributor of the program is the
  licensee and each copy downloaded is a unit. Whether the current agreement says the same was not
  verified.

### HEVC — HEVC Advance (Access Advance)

- **Program Overview July 2026** (28 pages, read 2026-12-21; it supersedes the July 2025 edition
  read for the earlier report):
  - It licenses HEVC decoders and encoders in "Consumer HEVC Products", whether in devices,
    software or cloud services, and seeks one royalty per device or software copy on "First Sale";
    royalties are due for HEVC software "Sold separately from a device".
  - "Licenses are granted to parties that Sell Consumer HEVC Products", including parties that Sell
    substantially completed software ready for an End User. A footnote reserves the right to seek
    licences from any infringer, with the focus on parties selling branded products to End Users.
  - A royalty is due upon the Sale where a listed patent is in force in the country of manufacture
    or the country of Sale; with no patent in force in both, none is due.
  - It does not license the transmission of HEVC content (streaming, download).
  - The overview does not define "Sale" and states that only the Patent Portfolio License is
    definitive; that agreement is sent only on request through a form and was not read.
- **FAQ:** to the question whether software "free for users to download" needs a licence, it
  answers that HEVC software downloaded by users "in general" requires a licence; "there are some
  situations wherein a license is not needed", unnamed, and Access Advance asks to be contacted
  about specific software. Its VVC section gives the same answer. Open-source software and
  individuals are not mentioned.
- **Conclusion from the documents:** the distributor is the intended licensee, and the FAQ treats
  downloaded software as licensable; whether a free download is a "Sale" depends on the agreement's
  definition, which was not read.

### HEVC — former Via LA HEVC/VVC programme (now Video Codec Licensing LLC, Access Advance)

- **Programme page** (patent list of 2026-10-01): royalties apply to HEVC/VVC Products "Sold to End
  Users by a Licensee" that controls the brand or, without a brand, decides to Sell; units
  1–100,000 a year $0 ("available to one Legal Entity in an affiliated group"), then $0.30 (R1) /
  $0.20 (R2); enterprise cap $30 million; coverage from 2013-05-01. The licence "extends to devices
  implementing the technology". The FAQ leaves each user to determine its own licensing needs.
  Software, free distribution, open source and reporting are not addressed; the agreement is not
  linked.
- **Conclusion from the documents:** the distributor is the licensee; whether a free copy is
  "Sold" was not verified.

## 2. Duties below the thresholds, and individuals

- **AVC.** The $0 tier is part of the royalty schedule of a signed licence; nothing on the page or
  in the 2007 text exempts a party from taking the licence. In the 2007 text, statements are due
  "at least thirty (30) days before a royalty payment, if any" (§3.11); the text read has no
  separate duty to report a period without royalties, though §3.12 requires books sufficient to
  determine royalties and §6.2 makes a failure to pay or report a breach. The free tier goes to one
  Affiliate per Enterprise (§3.1.9); a Legal Entity is "a corporation, limited liability company,
  partnership or other entity" with the power to contract and to sue or be sued (§1.29). Whether
  an individual counts is not stated.
- **HEVC Advance.** There is no free tier. The "Annual Enterprise Credit" of $25,000 applies to
  enterprises "that owe royalties and are In-Compliance", paid as $6,250 a quarter, unused amounts
  lapse. Caps and credits apply only in quarterly reporting periods in which the licensee is In
  Compliance. The July 2026 rate table (as of 2026-07-01, read from a text extraction of the PDF)
  lists "All HEVC Software" at $1.00 (Region 1) / $0.50 (Region 2) in compliance with the trademark
  discount, $1.111 / $0.555 without it and $1.333 / $0.667 at standard rates; a footnote ties the
  lowest rates to signing the Platform licence and reporting quantities and selling prices
  quarterly, otherwise the rate for devices above $600 applies. Region 1 includes the EU and the
  US. The earlier report's $0.80 / $0.40 were the 2025 rates. The FAQ says a new licensee must
  report its past sales.
- **Former Via LA HEVC/VVC.** As AVC: $0 for 100,000 units for one Legal Entity in a group; no
  statement on registration or reports below the threshold, or on individuals.
- None of the three pools names natural persons, hobby projects or free software as licensees or
  as exempt.

## 3. Patent expiry

Patents expire country by country, normally 20 years after filing; a European patent is in force
only where it was validated. The pools' lists show which patents they count as essential; the dates
below are the lists' own estimates or Google Patents' "anticipated expiration", not legal findings.

### AVC — Via LA (Attachment 1, active patents, 2026-11-01)

- No expiry dates for active patents, except "Exp." marks on patents expiring between 2026-11 and
  2027-01 (in the US the last marked is 2027-01-28). No statement of when the last patent expires.
- Germany: 61 German validations of European patents, from EP 2,005,607 to EP 4,618,543; EU: about
  1,160 entries in EU member states for 63 European patents; US: about 350 entries, the newest
  around US 12,764,288.
- Samples (Google Patents, checked 2026-12-21): EP 3,975,559 (validated in Germany), priority
  2016-10-04, anticipated expiration 2037-10-10; EP 4,618,543, priority 2011-12-06, 2032-12-06;
  US 12,764,288, priority 2016-10-14, 2037-10-12. So the AVC list contains patents expected to run
  to about **2037 in Germany, the EU and the US**; the sample is small and the latest date in the
  list was not established.

### HEVC — HEVC Advance (patent list "2026.04.01", workbook dated April 2026)

- The cover letter says the list includes "estimated expiration dates" that should not be relied on
  as definitive, and a separate list of expired patents.
- Main/Main10 profile (what a camera or HEIC decoder needs; the rows were filtered by profile):
  - Germany: 769 listed entries, most estimated to expire 2029–2033, the last on 2034-01-06
    (decoder claims, five Samsung patents);
  - EU member states: 10,513 entries, last 2034-01-06;
  - US: 2,922 entries, most 2030–2033, last 2036-07-25 (encoder claim) and 2036-05-19 for a
    decoder claim.
- All profiles and optional features: last 2040-03-11 in Germany and the EU, 2041-05-21 in the US;
  the last decoder claim 2037-10-03 in Germany and the EU and 2040-03-11 in the US. These belong to
  optional features and other profiles, which a Main/Main10 decoder may not implement; whether a
  given optional-feature patent reads on a decoder was not assessed.
- The general pool terms: licences run in five-year non-terminable terms "until all Licensors’
  essential patents have expired"; the overview: the first term ends 2030-12-31, then automatic
  five-year renewals, rate increases capped at 20 % per renewal.

### HEVC — former Via LA HEVC/VVC programme (Attachment 1, 2026-10-01)

- One list for HEVC and VVC together; no expiry dates for active patents, only "Exp." on expired
  ones; licensors marked with a dagger have only expired patents. No statement of when the last
  patent expires.
- About 430 German and 1,580 US entries (HEVC and VVC together). The cross-reference chart assigns
  claims to HEVC or VVC; the highest-numbered US patents mapped to HEVC are US 12,389,125 and
  US 12,250,406, both with priority 2016-10-04 and anticipated expiration 2037-10-10 (Google
  Patents). VVC patents will run later; they do not concern an HEVC decoder.

## 4. HEIC photos

- HEVC Advance licenses "all versions through Version 10" of ITU-T H.265 / ISO/IEC 23008-2 with
  all profiles in one royalty; none of its pages or the overview mention still images, HEIF or
  HEIC, and none exempts an image-only decoder. Its list of royalty-bearing devices includes digital
  cameras.
- The former Via LA programme and its FAQ do not mention still images either.
- The documents therefore give a HEIC decoder no different treatment from a video decoder: it is an
  HEVC decoder in software. In a product that has both, HEVC Advance charges one royalty per copy at
  the highest applicable rate.

## 5. GPL-3.0-or-later

The GPL-3.0 text (2007-06-29) bears on any pool licence the project might take:

- §11: whoever conveys a covered work "knowingly relying on a patent license" must make the
  Corresponding Source available, give up the licence's benefit, or extend it to downstream
  recipients; a patent licence granted to some recipients in one transaction extends to all.
- §12: if obligations from an agreement conflict with the licence, one may not convey at all; the
  example is an agreement to collect royalties from recipients.

Whether paying a pool per copy, or taking a licence that covers only one's own distribution and
not downstream redistributors, is compatible with these sections is a legal question that no pool
document addresses. Spurwerk publishes its source, which meets the first option of §11.

## Comparable projects

- **Firefox / Mozilla:** Mozilla announced in 2013 that Cisco pays the MPEG LA licence for its
  OpenH264 binary modules, which Firefox downloads when needed; this lets open-source projects use
  that module "without paying MPEG LA license fees". OpenH264's FAQ: Cisco covers only its own
  binary, builds from source are not covered, and Cisco must package and distribute the binary.
  Mozilla's current support article could not be loaded.
- **Fedora:** builds OpenH264 in its own infrastructure but has Cisco distribute it so that the fees
  stay with Cisco, and disables Firefox's automatic download. Fedora's legal documentation was
  behind a bot check.
- **VLC / VideoLAN:** "software patents licenses do not apply on VideoLAN software", citing French
  law (L 611-10) and Article 52 EPC; the page does not mention H.264, HEVC or the pools.
- **Debian:** "will not knowingly distribute software encumbered by patents" and accepts no patent
  licence that conflicts with the DFSG (policy 1.0, 2012). Its stable release ships FFmpeg's
  `libavcodec61` in main, built against libx264 and libx265; how this squares with the policy is
  not stated on the pages read.
- **GNOME / Freedesktop SDK:** the SDK's base FFmpeg is described as "no patented codecs" and
  disables the H.264, HEVC, VC-1 and VVC decoders; the full codecs live in an extension (earlier
  report). That the GNOME runtime builds on this SDK was not re-read.
- **GStreamer:** its legal FAQ says the only GPL-compatible patent licences are those "open to all
  parties", and discusses binary-only decoders for patented formats.
- **libheif:** its README does not mention patents.
- **Pure-Rust decoders:** the READMEs of `rust_h264` 0.6.1, `rust_h265` 0.4.1 and `rusty_h264`
  0.19.0 say nothing about patents; `rusty_h265` 1.0.0 says HEVC is subject to patents of many
  parties and that it "makes no licensing representation".

## Differences from the plan

- **ADR-0047, Context:** "No page read says how a free program distributed without charge is
  treated." Now: the only AVC agreement text found counts copying and transfer as a "Sale" with no
  price element, and Access Advance's FAQ says downloaded HEVC software generally needs a licence.
  The context should say so when the ADR is accepted.
- **ADR-0047 rule 7** asks for this reading and leaves to @greluc whether counsel is needed. The
  documents do not settle the case of an individual distributing free GPL software; the agreements
  of HEVC Advance and the former Via LA programme, and the current AVC agreement, were not
  available without a request form or a signed licence. They nowhere exempt it either.
- **ADR-0047 Consequences / ADR-0044:** the HEVC patents of the Main profiles are estimated to run
  until 2034 in Germany and the EU and 2036 in the US; AVC samples to 2037. Leaving the question to
  patent expiry is not an option before 1.0.
- **ADR-0041 rule 1 (HEIC):** no exemption for still images exists in the documents read; HEIC
  carries the same HEVC position as camera video.
- **Earlier report:** the HEVC Advance software rate quoted there ($0.80 / $0.40) is the 2025 rate;
  the July 2026 overview lists $1.00 / $0.50.

## Not verified

- The current AVC Patent Portfolio License (only a 2007 copy was read), the HEVC Advance Patent
  Portfolio License (request form with personal data; not used) and the former Via LA HEVC/VVC
  licence (not linked): their definitions of "Sale", of a Legal Entity and any reporting or
  registration duty below the thresholds.
- Whether a natural person can be a licensee or a "Legal Entity" for the free tiers.
- Which "situations" Access Advance means where downloaded software needs no licence.
- The latest expiry date of any AVC or former Via LA patent: their lists give none, and only
  samples were checked on Google Patents, whose dates are estimates. The European Patent Register
  refused automated access, so no German validation or lapse was checked.
- HEVC Advance's dates are its own estimates; patents that lapse early for unpaid renewal fees are
  not reflected.
- Whether an optional-feature patent of HEVC Advance reads on a Main/Main10 decoder.
- Whether software patents of the listed kind are enforceable in Germany, as VideoLAN claims for
  France; this is a legal question.
- GNOME's and Fedora's own current statements (Fedora's documentation sat behind a bot check), and
  Mozilla's current support article.
- Whether taking a pool licence is compatible with GPL-3.0 §11 and §12.

## Sources

All checked 2026-12-21.

- Via LA, AVC/H.264 programme page: https://www.via-la.com/licensing-programs/avc-h-264/ (patent
  list updated 2026-11-01).
- Via LA, AVC Attachment 1, active patents, 2026-11-01:
  https://www.via-la.com/wp-content/uploads/2026/11/Final-Nov.-1-2026-AVC-Active-Attachment-1.pdf
- AVC Patent Portfolio License dated 2007-10-01 (MPEG LA), SEC exhibit 10.24:
  https://www.sec.gov/Archives/edgar/data/1342960/000119312509050004/dex1024.htm
- Access Advance, HEVC Advance programme page: https://accessadvance.com/licensing-programs/hevc-advance/
- HEVC Advance Program Overview, July 2026:
  https://accessadvance.com/wp-content/uploads/2025/07/HEVC-Advance-Program-Overview-July-2026.pdf
- HEVC Advance patent list "2026.04.01" (April 2026):
  https://accessadvance.com/wp-content/uploads/2026/06/2026.04.01-HEVC-Advance-Patent-List.xlsx,
  via https://accessadvance.com/hevc-advance-patent-list/
- HEVC Advance general pool terms (undated, © 2026):
  https://accessadvance.com/hevc-advance-patent-pool-general-pool-terms/
- HEVC Advance, What do we license (undated): https://accessadvance.com/topic-what-do-we-license/
- Access Advance FAQ (undated, © 2026): https://accessadvance.com/faq/
- Access Advance, licence agreement request form (not used):
  https://accessadvance.com/request-hevc-advance-patent-portfolio-license-agreement/
- Via LA / Video Codec Licensing, HEVC/VVC programme page:
  https://www.via-la.com/licensing-programs/hevc-vvc/ (patent list updated 2026-10-01)
- HEVC/VVC Attachment 1, 2026-10-01:
  https://www.via-la.com/wp-content/uploads/2026/10/Final-October-1-2026-HEVC-VVC-Attachment-1.pdf
- HEVC/VVC cross-reference chart, October 2026:
  https://www.via-la.com/wp-content/uploads/2026/10/HEVC-VVC-Cross-Reference-Chart-October-2026.pdf
- Google Patents (estimates, not legal findings): https://patents.google.com/patent/US12764288B2/en,
  https://patents.google.com/patent/EP3975559B1/en, https://patents.google.com/patent/EP4618543B1/en,
  https://patents.google.com/patent/US12389125B2/en, https://patents.google.com/patent/US12250406B2/en
- GNU GPL version 3, 2007-06-29: https://www.gnu.org/licenses/gpl-3.0.html
- Mozilla blog, 2013-10-30:
  https://blog.mozilla.org/en/mozilla/video-interoperability-on-the-web-gets-a-boost-from-ciscos-h-264-codec/
- OpenH264 FAQ (undated): https://www.openh264.org/faq.html
- Fedora wiki, OpenH264 (undated): https://fedoraproject.org/wiki/OpenH264
- VideoLAN legal page (trademark section updated 10/2025): https://www.videolan.org/legal.html
- Debian patent policy 1.0, 2012-02-19: https://www.debian.org/legal/patent
- Debian package `libavcodec61` 7:7.1.6-0+deb13u1 (trixie): https://packages.debian.org/trixie/libavcodec61
- Freedesktop SDK, `elements/components/ffmpeg.bst` (master):
  https://gitlab.com/freedesktop-sdk/freedesktop-sdk/-/raw/master/elements/components/ffmpeg.bst
- GStreamer legal FAQ (undated):
  https://gstreamer.freedesktop.org/documentation/frequently-asked-questions/legal.html
- libheif README: https://github.com/strukturag/libheif
- Crate READMEs: https://static.crates.io/readmes/rust_h264/rust_h264-0.6.1.html,
  https://static.crates.io/readmes/rusty_h264/rusty_h264-0.19.0.html,
  https://static.crates.io/readmes/rust_h265/rust_h265-0.4.1.html,
  https://static.crates.io/readmes/rusty_h265/rusty_h265-1.0.0.html
