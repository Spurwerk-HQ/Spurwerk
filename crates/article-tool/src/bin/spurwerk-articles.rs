// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Computes and checks the data sets of the article database.

use std::process::ExitCode;

use spwk_article_tool::api::run;

fn main() -> ExitCode {
    run()
}
