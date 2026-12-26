// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What a layout file says, in our terms.

mod car;
mod corners;
mod drawing;
mod joints;
mod layer_line;
mod note;
mod origin;
mod plain_track;
mod reader;
mod record;
mod segment;
mod timber;
mod track_object;

pub(crate) use reader::read;
