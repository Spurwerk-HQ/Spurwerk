// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! PDF spike (O-39): writes the same tagged test page with krilla and with a writer of our own,
//! for veraPDF to check against PDF/A-4, PDF/UA-2 and WTPDF.

mod krilla_path;
mod own;
mod sample;

use std::path::Path;
use std::process::ExitCode;

/// Folder the PDFs are written to, relative to the working directory.
const OUT_DIR: &str = "out";

fn main() -> ExitCode {
    let outputs: [(&str, fn() -> Result<Vec<u8>, String>); 4] = [
        ("krilla-a4.pdf", krilla_path::write),
        ("own-a4.pdf", || own::write(own::Profile::A4)),
        ("own-a4f.pdf", || own::write(own::Profile::A4F)),
        ("own-a4e.pdf", || own::write(own::Profile::A4E)),
    ];
    if let Err(e) = std::fs::create_dir_all(OUT_DIR) {
        eprintln!("cannot create {OUT_DIR}: {e}");
        return ExitCode::FAILURE;
    }
    let mut status = ExitCode::SUCCESS;
    for (name, write) in outputs {
        let path = Path::new(OUT_DIR).join(name);
        match write().and_then(|bytes| std::fs::write(&path, &bytes).map_err(|e| e.to_string())) {
            Ok(()) => println!("wrote {}", path.display()),
            Err(e) => {
                eprintln!("{name}: {e}");
                status = ExitCode::FAILURE;
            }
        }
    }
    status
}
