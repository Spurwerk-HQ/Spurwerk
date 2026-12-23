# Interruption during a Collection save

> **Doc type:** Living spec — isolated example for draft.3. Last reviewed: 2026-12-23.

<!--
SPDX-License-Identifier: MIT OR Apache-2.0
SPDX-FileCopyrightText: The Spurwerk contributors
-->

[Recovery rules](../0.1.0-draft.2/README.md#saving-delivery-and-recovery) ·
[Fixture decisions](checkpoint-cases.md) · [New pairing](recovery-checks.md)

## Scope

Apply [ADR-0029 rules 10 and 12](../../../adr/0029-spurwerk-depot-inventory-interface.md)
to a restart with the same pairing. Each test child writes synthetic
Collection state. A separate process reopens it after the writer exits.
A third description stays local throughout. Two changes have approval
only in the completed save. The first receipt must leave the second
operation pending. A restart cannot create a new operation number.

| Writer stops | Expected state on reopening |
|---|---|
| Halfway through writing the changes, or after flushing them before replacement | The previous local save, no approval |
| Just after replacing the local save | Both approved edits pending |
| After dispatch with no recorded result | The original two changes, first delivery uncertain |
| After spending the third retry | Both pending, require reconciliation for the first |
| Halfway through writing the receipt, or after flushing it before replacement | First delivery still uncertain |
| After replacing the save with the confirmed result | Only the second change pending |

The reader checks the named save against five exact test fixtures for the
current installation. It never uses the candidate to authorise work. The
test also checks the candidate's actual contents where a write was interrupted.
The reader compares at most 4,097 bytes for a 4,096-byte limit. No file
provides a path, executable, credential or command. Debug output is
private to one test binary and is never an interchange or Collection format.

The child exits before unwinding. The two early stops in each write keep
the file open until exit. A completed write flushes the file, closes it
and replaces the named save in the same directory. Check the Rust 1.100.1
references for [file synchronisation](https://doc.rust-lang.org/stable/std/fs/struct.File.html#method.sync_all),
[rename](https://doc.rust-lang.org/stable/std/fs/fn.rename.html),
[process exit](https://doc.rust-lang.org/stable/std/process/fn.exit.html)
and [executable path trust](https://doc.rust-lang.org/stable/std/env/fn.current_exe.html),
reviewed on 23 December 2026.

This checks process interruption on the test host. It cannot establish
durability after power loss, directory synchronisation, concurrent writers,
a production serialiser, migration or protection against file substitution.
There is no network activity or live mutation. A restored Depot, a changed
grant or a lost key requires [fresh review](recovery-checks.md).

## Reproduction

Use an unprivileged, private scratch area for the entire Rust 1.100.1
package and its build outputs. Work only with reviewed sources. The
test starts its own trusted test executable with a fixed test selection
and a cleared environment. Run the package through Cargo, without a
wrapper or symlink. Leave `SPWK_RESTART_FIXTURE` unset. Each child
sets up a fresh directory under the scratch package. Keep this area
until verification finishes and remove it with the other trial outputs.

1. Complete the [Collection comparison](collection-cases.md#journal-comparison)
   using the indicated Depot revision. Keep its PowerShell session with
   `$service`, `$expected`, `$trial` and `Write-DepotSample`. Save the
   checked journal using the block below before compiling the new tests.
2. Append a blank line and the two module lines to `tests/save/queue.rs`.
   Save this page's test as `tests/save/restart.rs` and its
   [fixture module](checkpoint-cases.md#fixture-module) as
   `tests/save/checkpoint.rs`.
3. Repeat the [offline Cargo checks](../0.1.0-draft.2/authorisation-trial.md#reproduction).
   Require six library tests and 23 save tests with no ignored cases.
   Only a child ending with the expected status at the specified
   boundary counts. A missing child, wrong exit or missing evidence
   fails the parent test.

```powershell
if ($expected.Count -ne 200) { throw 'Journal coverage' }
Write-DepotSample 'journal.bin' $service ($expected -join '')
```

```rust,ignore
#[path = "restart.rs"]
mod restart;
```

## Writer and recovery checks

```rust
// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Same-pairing process interruption with a closed set of local fixtures.

use std::env;
use std::fs::{self, File};
use std::io::{self, Read as _, Write as _};
use std::path::{Path, PathBuf};
use std::process::{self, Command};

use super::{HEADLESS, OWNER};
use crate::Binding;

const CHILD: &str = "SPWK_RESTART_FIXTURE";
const INTERRUPTED: i32 = 47;
const PUBLISHED: &str = "published";
const CANDIDATE: &str = "candidate";
const MAX_SAMPLE: usize = 4096;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Cut {
    PartialSave,
    FlushedSave,
    AfterSave,
    LostReply,
    RetryLimit,
    PartialReceipt,
    FlushedReceipt,
    AfterReceipt,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum State {
    Local,
    Approved,
    Sent,
    Exhausted,
    Recorded,
}

const CUTS: [(Cut, State); 8] = [
    (Cut::PartialSave, State::Local),
    (Cut::FlushedSave, State::Local),
    (Cut::AfterSave, State::Approved),
    (Cut::LostReply, State::Sent),
    (Cut::RetryLimit, State::Exhausted),
    (Cut::PartialReceipt, State::Sent),
    (Cut::FlushedReceipt, State::Sent),
    (Cut::AfterReceipt, State::Recorded),
];

fn folder(id: u32, case: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("interruption-{id}-{case}"))
}

fn publish(root: &Path, image: &[u8], cut: Option<Cut>) -> io::Result<()> {
    let candidate = root.join(CANDIDATE);
    let mut file = File::create_new(&candidate)?;
    let (prefix, rest) = image.split_at(image.len() / 2);
    file.write_all(prefix)?;
    if matches!(cut, Some(Cut::PartialSave | Cut::PartialReceipt)) {
        interrupt();
    }
    file.write_all(rest)?;
    file.sync_all()?;
    if matches!(cut, Some(Cut::FlushedSave | Cut::FlushedReceipt)) {
        interrupt();
    }
    drop(file);
    fs::rename(candidate, root.join(PUBLISHED))
}

fn read_sample(path: &Path) -> io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    File::open(path)?
        .take(MAX_SAMPLE as u64 + 1)
        .read_to_end(&mut bytes)?;
    Ok(bytes)
}

fn reopen(root: &Path, owner: Binding) -> io::Result<State> {
    let bytes = read_sample(&root.join(PUBLISHED))?;
    for state in [
        State::Local,
        State::Approved,
        State::Sent,
        State::Exhausted,
        State::Recorded,
    ] {
        let expected = checkpoint::image(owner, state)?;
        if bytes == expected {
            return Ok(state);
        }
    }
    Err(io::Error::from(io::ErrorKind::InvalidData))
}

fn write_until(root: &Path, owner: Binding, cut: Cut) -> io::Result<()> {
    fs::create_dir(root)?;
    publish(root, &checkpoint::image(owner, State::Local)?, None)?;
    let approved = checkpoint::image(owner, State::Approved)?;
    if matches!(cut, Cut::PartialSave | Cut::FlushedSave | Cut::AfterSave) {
        return publish(root, &approved, Some(cut));
    }
    publish(root, &approved, None)?;
    publish(root, &checkpoint::image(owner, State::Sent)?, None)?;
    match cut {
        Cut::LostReply => Ok(()),
        Cut::RetryLimit => publish(root, &checkpoint::image(owner, State::Exhausted)?, None),
        Cut::PartialReceipt | Cut::FlushedReceipt | Cut::AfterReceipt => {
            publish(root, &checkpoint::image(owner, State::Recorded)?, Some(cut))
        }
        Cut::PartialSave | Cut::FlushedSave | Cut::AfterSave => {
            Err(io::Error::other("save boundary"))
        }
    }
}

#[expect(
    clippy::exit,
    reason = "Interrupt only the isolated test child without unwinding its stack."
)]
fn interrupt() -> ! {
    process::exit(INTERRUPTED)
}

#[test]
fn interrupted_collection() -> io::Result<()> {
    let marker = env::var_os(CHILD);
    for owner in [OWNER, HEADLESS] {
        for (cut, expected) in CUTS {
            let case = format!("{}-{cut:?}", owner.installation.0);
            if let Some(selected) = &marker {
                if selected == case.as_str() {
                    write_until(&folder(process::id(), &case), owner, cut)?;
                    interrupt();
                }
                continue;
            }
            let mut child = Command::new(env::current_exe()?)
                .args(["--exact", "outcome::queue::restart::interrupted_collection"])
                .env_clear()
                .env(CHILD, &case)
                .spawn()?;
            let root = folder(child.id(), &case);
            assert_eq!(child.wait()?.code(), Some(INTERRUPTED), "{case}");
            let state = reopen(&root, owner)?;
            assert_eq!(state, expected, "{case}");
            let other = if owner == OWNER { HEADLESS } else { OWNER };
            assert!(
                matches!(reopen(&root, other), Err(e) if e.kind() == io::ErrorKind::InvalidData)
            );
            check_candidate(&root, owner, cut)?;
            checkpoint::recover(owner, state)?;
        }
    }
    if marker.is_some() {
        return Err(io::Error::other("unknown interruption"));
    }
    Ok(())
}

fn check_candidate(root: &Path, owner: Binding, cut: Cut) -> io::Result<()> {
    let path = root.join(CANDIDATE);
    let next = match cut {
        Cut::PartialSave | Cut::FlushedSave => State::Approved,
        Cut::PartialReceipt | Cut::FlushedReceipt => State::Recorded,
        Cut::AfterSave | Cut::LostReply | Cut::RetryLimit | Cut::AfterReceipt => {
            assert!(!path.try_exists()?);
            return Ok(());
        }
    };
    let mut expected = checkpoint::image(owner, next)?;
    if matches!(cut, Cut::PartialSave | Cut::PartialReceipt) {
        expected.truncate(expected.len() / 2);
    }
    assert_eq!(read_sample(&path)?, expected);
    Ok(())
}

#[test]
fn damaged_saved_fixture_never_restores_a_queue() -> io::Result<()> {
    let root = folder(process::id(), "damaged");
    fs::create_dir(&root)?;
    let mut extra = checkpoint::image(OWNER, State::Sent)?;
    extra.push(0);
    let (partial, _) = extra.split_at(extra.len() / 2);
    let oversized = [0; MAX_SAMPLE + 1];
    for bytes in [&[][..], partial, &extra, &oversized] {
        publish(&root, bytes, None)?;
        assert!(matches!(reopen(&root, OWNER), Err(e) if e.kind() == io::ErrorKind::InvalidData));
    }
    Ok(())
}

#[path = "checkpoint.rs"]
mod checkpoint;
```
