// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Commits and what a contribution needs of them.

use crate::contribution::roster::Roster;

/// Separates the fields of a commit in the output of `git log`.
const FIELD: char = '\u{1f}';
/// Separates the sign-offs of a commit in the output of `git log`.
const SIGN_OFF: char = '\u{1e}';

/// The `--format` of `git log` that [`parse_all`] reads; `-z` ends each commit with a NUL.
pub(crate) const LOG_FORMAT: &str = "--format=%H%x1f%s%x1f%an%x1f%ae%x1f\
                                     %(trailers:key=Signed-off-by,valueonly,unfold,separator=%x1e)";

/// What the check reads of a commit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Commit {
    pub(crate) id: String,
    pub(crate) summary: String,
    pub(crate) author_name: String,
    pub(crate) author_address: String,
    /// The values of the `Signed-off-by:` trailers.
    pub(crate) sign_offs: Vec<String>,
}

/// What a commit lacks; its text says how to repair it.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub(crate) enum Problem {
    #[error(
        "no `Signed-off-by:` trailer matches the author {author}; sign off with `git commit -s`, \
         or `git rebase --signoff <base>` for several commits (CONTRIBUTING.md, \"Developer \
         Certificate of Origin\")"
    )]
    MissingSignOff { author: String },
    #[error(
        "{address} is not in docs/cla-signatures.md with CLA version 1.1 or later; sign the CLA \
         once as CLA.md § 11 describes, or commit with the address you signed with"
    )]
    MissingSignature { address: String },
}

/// Reads the output of `git log -z` with [`LOG_FORMAT`], or `None` if it has another form.
pub(crate) fn parse_all(log: &str) -> Option<Vec<Commit>> {
    log.split_terminator('\0').map(parse).collect()
}

fn parse(record: &str) -> Option<Commit> {
    let fields: Vec<&str> = record.split(FIELD).collect();
    let &[id, summary, author_name, author_address, sign_offs] = fields.as_slice() else {
        return None;
    };
    let sign_offs = sign_offs.split(SIGN_OFF).map(str::trim);
    Some(Commit {
        id: id.to_owned(),
        summary: summary.to_owned(),
        author_name: author_name.to_owned(),
        author_address: author_address.to_owned(),
        sign_offs: sign_offs
            .filter(|value| !value.is_empty())
            .map(str::to_owned)
            .collect(),
    })
}

impl Commit {
    /// Everything that keeps this commit from being merged.
    pub(crate) fn problems(&self, roster: &Roster) -> Vec<Problem> {
        let mut problems = Vec::new();
        if !self.sign_offs.iter().any(|value| self.is_author(value)) {
            problems.push(Problem::MissingSignOff {
                author: format!("{} <{}>", self.author_name, self.author_address),
            });
        }
        if !roster.holds(&self.author_address) {
            problems.push(Problem::MissingSignature {
                address: self.author_address.clone(),
            });
        }
        problems
    }

    /// Whether `person`, written as `Name <address>`, is the author.
    fn is_author(&self, person: &str) -> bool {
        let person = person.strip_suffix('>');
        person
            .and_then(|person| person.split_once(" <"))
            .is_some_and(|(name, address)| {
                name == self.author_name && address.eq_ignore_ascii_case(&self.author_address)
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn commit(sign_offs: &[&str]) -> Commit {
        Commit {
            id: "a1".to_owned(),
            summary: "feat: x".to_owned(),
            author_name: "Ann Example".to_owned(),
            author_address: "ann@example.org".to_owned(),
            sign_offs: sign_offs.iter().map(|value| (*value).to_owned()).collect(),
        }
    }

    fn roster() -> Roster {
        let rows = "| Ann | ann | ann@example.org | 2026-12-09 | 1.1 |";
        Roster::parse(&format!(
            "## Individual signatures\n\n| a |\n|:--|\n{rows}\n"
        ))
        .unwrap()
    }

    #[test]
    fn reads_every_commit_with_its_sign_offs() {
        let log = "a1\u{1f}feat: x\u{1f}Ann Example\u{1f}ann@example.org\u{1f}\
                   Ann Example <ann@example.org>\u{1e}Bo <bo@example.org>\0\
                   b2\u{1f}\u{1f}Bo\u{1f}bo@example.org\u{1f}\0";
        let commits = parse_all(log).unwrap();
        let first = commit(&["Ann Example <ann@example.org>", "Bo <bo@example.org>"]);
        assert_eq!(commits.first(), Some(&first));
        assert_eq!(commits.len(), 2);
        assert_eq!(commits[1].sign_offs, Vec::<String>::new());
        assert_eq!(parse_all(""), Some(Vec::new()));
        assert_eq!(parse_all("a1\u{1f}feat: x\0"), None);
    }

    #[test]
    fn accepts_a_signed_off_commit_of_a_signer() {
        for sign_off in [
            "Ann Example <ann@example.org>",
            "Ann Example <Ann@Example.org>",
        ] {
            let commit = commit(&["Bo <bo@example.org>", sign_off]);
            assert_eq!(commit.problems(&roster()), []);
        }
    }

    #[test]
    fn refuses_a_missing_or_foreign_sign_off() {
        for sign_offs in [
            &[] as &[&str],
            &["Bo <bo@example.org>"],
            &["Ann Example <other@example.org>"],
            &["Other Name <ann@example.org>"],
        ] {
            let missing = Problem::MissingSignOff {
                author: "Ann Example <ann@example.org>".to_owned(),
            };
            assert_eq!(commit(sign_offs).problems(&roster()), [missing]);
        }
    }

    #[test]
    fn refuses_an_author_who_did_not_sign_the_agreement() {
        let missing = Problem::MissingSignature {
            address: "ann@example.org".to_owned(),
        };
        let commit = commit(&["Ann Example <ann@example.org>"]);
        assert_eq!(commit.problems(&Roster::default()), [missing]);
    }
}
