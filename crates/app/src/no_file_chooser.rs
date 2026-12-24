// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The answer where the program has no way to the platform's dialog for files.

use spwk_ports_platform::api::FileAnswer;
use spwk_ports_platform::api::FileChooser;
use spwk_ports_platform::api::FileQuestion;

/// Says for every question that there is no dialog.
#[derive(Clone, Copy, Debug)]
pub(crate) struct NoFileChooser;

impl FileChooser for NoFileChooser {
    fn ask(&mut self, _question: FileQuestion) {}

    fn answer(&mut self) -> FileAnswer {
        FileAnswer::Failed
    }
}
