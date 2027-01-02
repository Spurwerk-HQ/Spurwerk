// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Finds and deletes the data of the program on threads of their own (04 §5.4).

use std::sync::mpsc;
use std::sync::mpsc::Receiver;
use std::sync::mpsc::TryRecvError;
use std::thread;

use spwk_data_root::api::DataRootError;
use spwk_data_root::api::KeptData;
use spwk_data_root::api::KeptFolder;
use spwk_data_root::api::Problem;
use spwk_platform_native::api::NativeFileService;
use spwk_ports_platform::api::FileLocation;
use spwk_ui::api::RemovableFolder;
use spwk_ui::api::RemovableKind;
use spwk_ui::api::RemovalAnswer;
use spwk_ui::api::RemovalDesk;
use spwk_ui::api::RemovalObstacle;
use spwk_ui::api::RemovalRequest;
use spwk_ui::api::RemovedFolder;

/// Finds and deletes data of the program.
#[derive(Debug)]
pub(crate) struct RemovalKeeper {
    kept: KeptData,
    result: Option<Receiver<RemovalAnswer>>,
}

impl RemovalKeeper {
    pub(crate) const fn new(kept: KeptData) -> Self {
        Self { kept, result: None }
    }
}

impl RemovalDesk for RemovalKeeper {
    fn ask(&mut self, request: RemovalRequest) {
        let (sender, result) = mpsc::channel();
        let before = self.result.replace(result);
        let kept = self.kept.clone();
        // Without a thread the channel closes, which counts as a failure.
        let _started = thread::Builder::new()
            .name("removal".to_owned())
            .spawn(move || {
                // The one before may still be at work.
                let _answer = before.map(|before| before.recv());
                // The program may be ending.
                let _received = sender.send(carry_out(&kept, request));
            });
    }

    fn take_answer(&mut self) -> Option<RemovalAnswer> {
        let answer = match self.result.as_ref()?.try_recv() {
            Ok(answer) => answer,
            Err(TryRecvError::Empty) => return None,
            Err(TryRecvError::Disconnected) => RemovalAnswer::Found {
                folders: Vec::new(),
                may_miss_some: true,
            },
        };
        self.result = None;
        Some(answer)
    }
}

fn carry_out(kept: &KeptData, request: RemovalRequest) -> RemovalAnswer {
    match request {
        RemovalRequest::FindPreReleases => found(Vec::new(), kept.pre_releases(), |_| {
            RemovableKind::PreRelease
        }),
        RemovalRequest::FindAll => {
            let own = kept.own().map(|own| {
                let names = own_pre_releases(kept);
                removable(own, RemovableKind::Own(names))
            });
            let overrides = kept.overrides(&NativeFileService);
            found(own.into_iter().collect(), overrides, |_| {
                RemovableKind::Chosen
            })
        }
        RemovalRequest::Remove(folders) => {
            let removed = folders.into_iter().map(|folder| remove(kept, folder));
            RemovalAnswer::Removed(removed.collect())
        }
    }
}

/// The names of the pre-releases whose data goes with the own folder.
fn own_pre_releases(kept: &KeptData) -> Vec<String> {
    if !kept.takes_pre_releases() {
        return Vec::new();
    }
    // The removal itself reports a folder that cannot be read.
    let folders = kept.pre_releases().unwrap_or_default().into_iter();
    folders.map(|one| one.folder.name()).collect()
}

fn found(
    mut folders: Vec<RemovableFolder>,
    more: Result<Vec<KeptFolder>, DataRootError>,
    kind: impl Fn(&KeptFolder) -> RemovableKind,
) -> RemovalAnswer {
    let may_miss_some = more.is_err();
    let more = more.unwrap_or_default().into_iter();
    folders.extend(more.map(|one| {
        let kind = kind(&one);
        removable(one, kind)
    }));
    RemovalAnswer::Found {
        folders,
        may_miss_some,
    }
}

fn removable(kept: KeptFolder, kind: RemovableKind) -> RemovableFolder {
    RemovableFolder {
        folder: kept.folder,
        kind,
        bytes: kept.bytes,
        obstacle: kept.obstacle.map(obstacle),
    }
}

fn remove(kept: &KeptData, folder: FileLocation) -> RemovedFolder {
    match kept.remove(&NativeFileService, &folder) {
        Ok(()) => RemovedFolder {
            folder,
            obstacle: None,
        },
        Err(error) => RemovedFolder {
            folder: error.folder,
            obstacle: Some(obstacle(error.problem)),
        },
    }
}

const fn obstacle(problem: Problem) -> RemovalObstacle {
    match problem {
        Problem::InUse => RemovalObstacle::InUse,
        Problem::Foreign => RemovalObstacle::Foreign,
        Problem::Newer | Problem::Damaged | Problem::File(_) | _ => RemovalObstacle::Disk,
    }
}

#[cfg(test)]
mod tests {
    use spwk_data_root::api::DataRoot;
    use spwk_data_root::api::ProgramVersion;
    use spwk_data_root::api::Section;
    use spwk_testkit::api::TestFolder;

    use super::*;

    const RELEASE: ProgramVersion = ProgramVersion::new("1.0.0");
    const PRE_RELEASE: ProgramVersion = ProgramVersion::new("0.3.0");

    fn ask(keeper: &mut RemovalKeeper, request: RemovalRequest) -> RemovalAnswer {
        keeper.ask(request);
        loop {
            if let Some(answer) = keeper.take_answer() {
                assert_eq!(keeper.take_answer(), None);
                return answer;
            }
            thread::yield_now();
        }
    }

    #[test]
    fn a_release_names_the_pre_releases_that_go_with_it() {
        let folder = TestFolder::new();
        let (root, other) = (folder.location("root"), folder.location("other"));
        let open = |place, version| DataRoot::open(&NativeFileService, place, version).unwrap();
        for (place, version) in [(&root, RELEASE), (&root, PRE_RELEASE), (&other, RELEASE)] {
            drop(open(place, version).section(Section::Logs).unwrap());
        }
        let files = &NativeFileService;
        spwk_data_root::api::record_override(files, &root, &other, RELEASE).unwrap();
        let mut keeper = RemovalKeeper::new(KeptData::new(&root, RELEASE));
        let RemovalAnswer::Found {
            folders,
            may_miss_some: false,
        } = ask(&mut keeper, RemovalRequest::FindAll)
        else {
            panic!("nothing is found");
        };
        let kinds: Vec<_> = folders.iter().map(|one| one.kind.clone()).collect();
        let own = RemovableKind::Own(vec!["0.3.0".to_owned()]);
        assert_eq!(kinds, [own, RemovableKind::Chosen]);

        let running = open(&root, PRE_RELEASE);
        let request = RemovalRequest::Remove(vec![other.clone(), root.clone()]);
        let RemovalAnswer::Removed(removed) = ask(&mut keeper, request) else {
            panic!("nothing is removed");
        };
        let obstacles: Vec<_> = removed.iter().map(|one| one.obstacle).collect();
        assert_eq!(obstacles, [None, Some(RemovalObstacle::InUse)]);
        assert!(!other.as_path().exists() && root.as_path().exists());
        drop(running);
    }
}
