// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The components of the MSI, as WiX source.

use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::fmt;
use std::fmt::Write as _;

use crate::package::msi::guid;
use crate::package::msi::product::Product;
use crate::package::windows::WINDOW_PROGRAM;

/// The folder of the programs, as `packaging/windows/spurwerk.wxs` names it.
const PROGRAMS: &str = "APPLICATIONFOLDER";
/// The program that the uninstall runs, as `packaging/windows/spurwerk.wxs` names it.
const WINDOW_PROGRAM_ID: &str = "WindowProgram";

/// Writes one component per folder, with a value in the registry as its key path (ICE38), for the
/// files of `product` with the `names`, which have `/` between folders. WiX finds each file by its
/// name.
pub(super) fn source(product: Product, names: &[&str]) -> Result<String, fmt::Error> {
    let mut folders: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for name in names {
        folders.entry(folder(name)).or_default().push(name);
    }
    let parents: BTreeSet<&str> = folders.keys().copied().flat_map(parents).collect();
    for parent in parents {
        folders.entry(parent).or_default();
    }
    let ids: BTreeMap<&str, String> = folders
        .keys()
        .enumerate()
        .map(|(index, folder)| (*folder, id(folder, index)))
        .collect();
    let id_of = |folder: &str| ids.get(folder).map_or(PROGRAMS, String::as_str);

    let mut text = String::from("<Wix xmlns=\"http://wixtoolset.org/schemas/v4/wxs\">\n");
    text.push_str("  <Fragment>\n");
    for path in folders.keys().filter(|path| !path.is_empty()) {
        let (parent, id) = (id_of(folder(path)), id_of(path));
        let name = escape(path.rsplit('/').next().unwrap_or(path));
        writeln!(
            text,
            "    <DirectoryRef Id=\"{parent}\"><Directory Id=\"{id}\" Name=\"{name}\" /></DirectoryRef>"
        )?;
    }
    text.push_str("    <ComponentGroup Id=\"Files\">\n");
    let mut number = 0;
    for (path, files) in &folders {
        let id = id_of(path);
        writeln!(
            text,
            "      <Component Id=\"C_{id}\" Directory=\"{id}\" Guid=\"{}\">",
            guid::of(format!("{} {path}", product.id()).as_bytes())
        )?;
        let value = if path.is_empty() { "Programs" } else { path };
        writeln!(
            text,
            "        <RegistryValue Root=\"HKCU\" Key=\"Software\\$(InstallerId)\" Name=\"{}\" \
             Type=\"integer\" Value=\"1\" KeyPath=\"yes\" />",
            escape(value)
        )?;
        if !path.is_empty() {
            writeln!(
                text,
                "        <RemoveFolder Id=\"R_{id}\" On=\"uninstall\" />"
            )?;
        }
        for file in files {
            number += 1;
            let source = escape(&file.replace('/', "\\"));
            let id = if *file == WINDOW_PROGRAM {
                WINDOW_PROGRAM_ID.to_owned()
            } else {
                format!("F_{number}")
            };
            writeln!(
                text,
                "        <File Id=\"{id}\" Source=\"$(Content)\\{source}\" />"
            )?;
        }
        text.push_str("      </Component>\n");
    }
    text.push_str("    </ComponentGroup>\n  </Fragment>\n</Wix>\n");
    Ok(text)
}

/// The folder of `path`, which is empty for a file beside the programs.
fn folder(path: &str) -> &str {
    path.rsplit_once('/').map_or("", |(folder, _)| folder)
}

/// Every folder above `path`, the one of the programs included.
fn parents(path: &str) -> impl Iterator<Item = &str> {
    let above = path.match_indices('/');
    above.filter_map(|(end, _)| path.get(..end)).chain([""])
}

fn id(folder: &str, index: usize) -> String {
    if folder.is_empty() {
        PROGRAMS.to_owned()
    } else {
        format!("D_{index}")
    }
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('"', "&quot;")
        // WiX replaces `$(…)` with a variable.
        .replace('$', "$$")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_folder_is_a_component_that_the_uninstall_removes() {
        let text = source(
            Product::Release,
            &["a.exe", "guide/de/x.html", "guide/de/y.html"],
        )
        .unwrap();
        assert_eq!(text.matches("<Component Id=").count(), 3);
        assert_eq!(text.matches("KeyPath=\"yes\"").count(), 3);
        assert_eq!(text.matches("<RemoveFolder").count(), 2);
        assert_eq!(text.matches("<File Id=").count(), 3);
        assert!(text.contains("Source=\"$(Content)\\guide\\de\\y.html\""));
        assert!(text.contains("<DirectoryRef Id=\"D_1\"><Directory Id=\"D_2\" Name=\"de\" />"));
    }

    #[test]
    fn the_uninstall_finds_the_program_that_it_runs() {
        let text = source(Product::Release, &["a.exe", WINDOW_PROGRAM]).unwrap();
        let file = format!("<File Id=\"WindowProgram\" Source=\"$(Content)\\{WINDOW_PROGRAM}\"");
        assert!(text.contains(&file));
    }

    #[test]
    fn the_products_share_no_component() {
        let of = |product| source(product, &["a.exe"]).unwrap();
        assert_ne!(of(Product::Release), of(Product::PreRelease));
    }

    #[test]
    fn a_name_cannot_break_the_source() {
        let text = source(Product::Release, &["a&\"$(b).txt"]).unwrap();
        assert!(text.contains("a&amp;&quot;$$(b).txt"));
    }
}
