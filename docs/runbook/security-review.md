# Security-review checklist

> **Doc type:** Living reference — current. Last reviewed: 2026-12-23.

How a new or changed parser of untrusted input or network service is reviewed (O-70,
[05](../plan/05-roadmap.md) §2). The review takes place in the milestone that builds the part,
before its pull request is merged; M9 reviews every part once more.

## 1. Who reviews

1. **An agent session without the context in which the code was written.** It gets the paths of the
   part, this checklist, [04](../plan/04-architecture.md) §9 and the part's specification, and no
   summary of how or why the code was written.
2. **@greluc**, with the agent's findings at hand. Only he closes the review.
3. For M9 an outside reviewer is sought as well. The project does not wait for one.

## 2. Before the review

| Step | How its result is checked |
|---|---|
| Name the part: crate, entry points, the commit under review | The commit is on the pull request's branch |
| Name where its bytes come from, and what an attacker controls | The threat model (04 §9.1) has a row for it |
| List the promises it makes: requirement and ADR IDs, limits, formats | Each ID exists |

## 3. The checklist

Answer each point with "yes" and the place in the code or the test that shows it, "no" with a
finding, or "does not apply" with the reason.

### Limits

- Every length, count, nesting depth and duration that the input chooses has a limit, named as a
  constant and stated in the specification. *Check: a test per limit sends one more than allowed.*
- The limit is applied before memory is allocated or work begins, and to the unpacked size as well
  as the packed one. *Check: a test with a small file that unpacks to more than the limit.*
- Arithmetic on values from the input is checked. *Check: a test with the largest value of each
  type.*
- Every wait on a peer has a deadline, and queues have a fixed length. *Check: a test with a peer
  that connects and stays silent, and one that sends without pause.*

### Fuzz target

- A fuzz target feeds raw bytes into the outermost entry point (ADR-0018). *Check: it is listed in
  `fuzz/` and ran on this pull request.*
- The corpus holds a valid sample of each kind and every input that once failed. *Check: the
  coverage of the target reaches every branch that reads the input.*
- The target ran for an hour on the reviewed commit without a finding. *Check: the log is linked in
  the record.*

### Paths and files

- No path from the input reaches the file system as it is: names with `..`, a root, a drive letter,
  a device name, a link or a character of another platform are refused. *Check: a test per kind.*
- Files are written only below the data root or where the user chose, first under a temporary name.
  *Check: the platform port is the only caller of file functions.*
- Messages name a file without the user's folder. *Check: search the error texts for absolute
  paths.*

### Secrets, personal data and logging

- No token, key, password or pairing code is in a log, an error text, a `Debug` output or an
  exported file. *Check: a test formats each type that holds a secret.*
- Secrets are compared in constant time and removed from memory where the crate offers it. *Check:
  name the function used.*
- Host names, addresses, user names and paths stay out of exported files and shared logs.
  *Check: search an exported sample for the machine's name and user name.*
- Text from the input is shown as text: control characters and bidirectional overrides cannot
  imitate the app's own words. *Check: a test with such a text.*

### Errors and state

- A refused input leaves nothing changed: no half-written file, no open connection, no changed
  Project. *Check: a test compares the state before and after.*
- No input ends in a panic, and a failure of the part never delays or blocks the emergency stop.
  *Check: the fault-injection suite passes with the part under load (once the stop path exists).*

### Network services and connections

- A service is off by default and bound to loopback until the user opens it to the LAN (R-SEC-5).
  *Check: a test of the default settings.*
- Peers authenticate before they can change anything; attempts are limited in rate. *Check: a test
  with a wrong token, repeated.*
- The destination and its data are in the data-flow inventory (04 §9.3) with @greluc's approval.
  *Check: the row exists and matches what is sent.*
- TLS follows ADR-0046 where the peer offers it. *Check: a test with a certificate of another host.*

### Dependencies

- Every crate the part adds was read for native code, build scripts, `unsafe` and its advisories.
  *Check: `cargo deny --locked check` passes, and 04 §10 names the crate.*

## 4. The record

One file `docs/security-reviews/YYYY-MM-DD-<part>.md` with the header line of every document, type
`Historical record`, and:

1. the part, its crate and the commit reviewed;
2. the reviewers: @greluc and the agent with its model name;
3. every point of section 3 with its answer;
4. the findings, each with its issue, and the result: "passed" or "passed after fixes in commit …".

A finding that is a **vulnerability is not written into the record, an issue or a pull request**
while it is open. It becomes a private draft security advisory on GitHub; the record says only that
one exists, and names it once it is published with the fix. Other findings become issues.
Creating either needs @greluc's yes.

**The result is checked** by @greluc: every point is answered, every finding has its place, and the
part is merged only when no finding of the kind "must be fixed first" is left.
