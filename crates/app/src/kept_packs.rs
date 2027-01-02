// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What the packs of the user held when they could last be used, so that a faulty edit does not take
//! a theme or a language away while the program runs (ADR-0006 rule 6, ADR-0010 rule 8).

use std::collections::BTreeMap;

use spwk_ports_platform::api::FileError;
use spwk_ports_platform::api::FileLocation;
use spwk_ui::api::InstalledPack;
use spwk_ui::api::PackState;
use spwk_user_packs::api::PackContent;
use spwk_user_packs::api::PackProblem;
use spwk_user_packs::api::PackShape;

use crate::user_packs;
use crate::user_packs::PackRefusal;

/// Reads a pack of one kind and names it.
pub(crate) type Parse<T> = fn(&PackContent) -> Result<(String, T), PackRefusal>;

/// The last usable files of every pack of one kind.
#[derive(Clone, Debug, Default)]
pub(crate) struct KeptPacks(BTreeMap<String, PackContent>);

/// The pack in a folder of the data root, or what is left of it.
#[derive(Debug)]
pub(crate) struct Candidate<T> {
    /// The name of the folder.
    pub(crate) id: String,
    /// The pack that is used, with its files.
    pub(crate) used: Option<(PackContent, T)>,
    pub(crate) state: PackState,
}

impl KeptPacks {
    /// A remembered copy cannot authorise replacement of an unreadable profile on disk.
    pub(crate) fn previous_profile(
        &self,
        installed: Option<&InstalledPack>,
    ) -> Result<Option<&PackContent>, PackProblem> {
        let Some(pack) = installed else {
            return Ok(None);
        };
        if pack.state != PackState::Used || pack.version.is_empty() {
            return Err(PackProblem::UnusableProfile);
        }
        let original = self.0.get(&pack.id).ok_or(PackProblem::UnusableProfile)?;
        Ok(Some(original))
    }

    /// Reads the packs in `folder`. The kept files take the place of those that cannot be used.
    pub(crate) fn read<T>(
        &self,
        folder: &FileLocation,
        shape: &PackShape,
        parse: Parse<T>,
    ) -> Result<Vec<Candidate<T>>, FileError> {
        let found = user_packs::find(folder, shape, parse)?;
        let candidate = |(id, pack)| {
            let state = PackState::Used;
            match pack {
                Ok(used) => Candidate {
                    id,
                    used: Some(used),
                    state,
                },
                Err(cause) => {
                    let used = None;
                    let mut candidate = Candidate { id, used, state };
                    self.replace(&mut candidate, &cause, parse);
                    candidate
                }
            }
        };
        Ok(found.into_iter().map(candidate).collect())
    }
    /// Takes the kept files for `candidate`, which cannot be used because of `cause`.
    pub(crate) fn replace<T>(
        &self,
        candidate: &mut Candidate<T>,
        cause: &PackRefusal,
        parse: Parse<T>,
    ) {
        let was_kept = matches!(candidate.state, PackState::Outdated(_));
        let kept = self.0.get(&candidate.id).filter(|_| !was_kept);
        let kept = kept.and_then(|content| Some((content.clone(), parse(content).ok()?.1)));
        candidate.state = match kept {
            Some(_) => PackState::Outdated(cause.to_string()),
            None => PackState::Refused(cause.to_string()),
        };
        candidate.used = kept;
    }

    /// Keeps the files of these packs instead of those before.
    pub(crate) fn keep<T>(&mut self, candidates: &[Candidate<T>]) {
        let used = candidates.iter().filter_map(|candidate| {
            let (content, _) = candidate.used.as_ref()?;
            Some((candidate.id.clone(), content.clone()))
        });
        self.0 = used.collect();
    }
}
