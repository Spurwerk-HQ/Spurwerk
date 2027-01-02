// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The order in which the file thread does its jobs.

use std::collections::VecDeque;
use std::sync::mpsc::Receiver;
use std::sync::mpsc::TryRecvError;

use spwk_attachment::api::Attachment;

use crate::project_files::FileJob;

/// The jobs of the file thread, in the order in which they came; only images for the screen wait
/// until nothing else does, as a preview may need many of them.
#[derive(Debug)]
pub(crate) struct FileJobs<'a> {
    waiting: &'a Receiver<FileJob>,
    images: VecDeque<Box<Attachment>>,
}

impl<'a> FileJobs<'a> {
    pub(crate) const fn new(waiting: &'a Receiver<FileJob>) -> Self {
        Self {
            waiting,
            images: VecDeque::new(),
        }
    }

    /// The next job, for which it waits, or `None` once no more can come. Nobody sees the images that
    /// are left then.
    pub(crate) fn next(&mut self) -> Option<FileJob> {
        loop {
            let job = if self.images.is_empty() {
                self.waiting.recv().ok()?
            } else {
                match self.waiting.try_recv() {
                    Ok(job) => job,
                    Err(TryRecvError::Empty) => {
                        return self.images.pop_front().map(FileJob::ReadImage);
                    }
                    Err(TryRecvError::Disconnected) => return None,
                }
            };
            let FileJob::ReadImage(image) = job else {
                return Some(job);
            };
            self.images.push_back(image);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc;

    use spwk_testkit::api::sample_jpeg;
    use spwk_testkit::api::sample_photo;

    use super::*;
    use crate::project_files::VersionNote;

    #[test]
    fn images_wait_for_every_other_job() {
        let images = [sample_photo("someone"), sample_jpeg()];
        let images = images.map(|file| Attachment::new(&file, "").unwrap());
        let [first, second] = &images;
        let (jobs, waiting) = mpsc::channel();
        let ask = |image: &Attachment| {
            let job = FileJob::ReadImage(Box::new(image.clone()));
            jobs.send(job).unwrap();
        };
        let mut queue = FileJobs::new(&waiting);
        ask(first);
        ask(second);
        jobs.send(FileJob::Note(VersionNote::Left(1))).unwrap();
        assert!(matches!(
            queue.next(),
            Some(FileJob::Note(VersionNote::Left(1)))
        ));
        let read = |job: Option<FileJob>| {
            let Some(FileJob::ReadImage(image)) = job else {
                return None;
            };
            Some(image.hash())
        };
        assert_eq!(read(queue.next()), Some(first.hash()));
        jobs.send(FileJob::Note(VersionNote::Left(2))).unwrap();
        drop(jobs);
        assert!(matches!(
            queue.next(),
            Some(FileJob::Note(VersionNote::Left(2)))
        ));
        assert!(queue.next().is_none());
    }
}
