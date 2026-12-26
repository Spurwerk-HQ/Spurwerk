// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Finding a font of the system by the name of its family.

use std::ffi::OsStr;
use std::fs;
use std::fs::File;
use std::io;
use std::io::Read;
use std::io::Seek;
use std::io::SeekFrom;
use std::path::Path;
use std::path::PathBuf;

use skrifa::raw::FontData;
use skrifa::raw::FontRead;
use skrifa::raw::tables::name::Name;
use skrifa::raw::types::NameId;
use spwk_ports_platform::api::ByteLimit;
use spwk_ports_platform::api::FileLocation;
use spwk_ports_platform::api::FileService;

use crate::font::PackFont;
use crate::font::check_font;

/// The largest font file that is read. Fonts for Chinese, Japanese and Korean are the largest.
pub const MAX_FONT_SIZE: ByteLimit = ByteLimit::new(64 << 20);

const ENDINGS: [&str; 4] = ["ttf", "otf", "ttc", "otc"];
/// How deep folders lie in each other, and how many font files are looked at.
const MAX_DEPTH: usize = 6;
const MAX_FILES: usize = 20_000;
/// The largest table of names and number of tables and of fonts in a collection.
const MAX_NAMES: u32 = 1 << 20;
const MAX_TABLES: u16 = 256;
const MAX_COLLECTION: u32 = 256;

const COLLECTION: &[u8; 4] = b"ttcf";
const NAME_TABLE: &[u8; 4] = b"name";
const REGULAR: &str = "Regular";

/// Looks for the regular font of `family` in `folders` and what lies in them.
#[must_use]
pub fn find_font(
    files: &dyn FileService,
    folders: &[FileLocation],
    family: &str,
) -> Option<PackFont> {
    let mut found = Vec::new();
    for folder in folders {
        collect(folder.as_path(), MAX_DEPTH, &mut found);
    }
    let mut other_style = None;
    for path in found {
        // A damaged font is none to choose.
        let Ok(names) = names(&path) else {
            continue;
        };
        let fonts = names.into_iter().zip(0..);
        for (name, index) in fonts.filter(|(name, _)| name.is_of(family)) {
            if name.is_regular(family) {
                return read(files, path, index);
            }
            other_style.get_or_insert((path.clone(), index));
        }
    }
    let (path, index) = other_style?;
    read(files, path, index)
}

fn read(files: &dyn FileService, path: PathBuf, index: u32) -> Option<PackFont> {
    let content = files.read(&FileLocation::new(path), MAX_FONT_SIZE).ok()?;
    check_font(content, index)
}

/// Adds the font files in `folder` in the order of their names.
fn collect(folder: &Path, depth: usize, found: &mut Vec<PathBuf>) {
    // Not every folder of the system can be read.
    let entries = fs::read_dir(folder).into_iter().flatten().flatten();
    let mut paths: Vec<_> = entries.map(|entry| entry.path()).collect();
    paths.sort_unstable();
    for path in paths {
        if found.len() == MAX_FILES {
            return;
        }
        let ending = path.extension().and_then(OsStr::to_str);
        let is_font = |ending: &str| {
            ENDINGS
                .iter()
                .any(|known| ending.eq_ignore_ascii_case(known))
        };
        if path.is_dir() {
            if let Some(depth) = depth.checked_sub(1) {
                collect(&path, depth, found);
            }
        } else if ending.is_some_and(is_font) {
            found.push(path);
        }
    }
}

/// A family and its style as a font names them, in all its languages.
#[derive(Debug, Default)]
struct Naming {
    families: Vec<String>,
    styles: Vec<String>,
}

/// What a font calls itself.
#[derive(Debug, Default)]
struct FontName {
    /// The names for families of at most four styles.
    simple: Naming,
    /// The names for larger families, where they differ.
    typographic: Naming,
}

impl Naming {
    fn is_of(&self, family: &str) -> bool {
        let mut families = self.families.iter();
        families.any(|name| name.eq_ignore_ascii_case(family))
    }
}

impl FontName {
    fn is_of(&self, family: &str) -> bool {
        self.simple.is_of(family) || self.typographic.is_of(family)
    }

    fn is_regular(&self, family: &str) -> bool {
        let mut namings = [&self.simple, &self.typographic].into_iter();
        namings.any(|naming| {
            naming.is_of(family) && naming.styles.iter().any(|style| style == REGULAR)
        })
    }
}

/// The names of the fonts in a file, for which only a small part of it is read.
fn names(path: &Path) -> io::Result<Vec<FontName>> {
    let mut file = File::open(path)?;
    let mut tag = [0; 4];
    file.read_exact(&mut tag)?;
    if tag != *COLLECTION {
        return Ok(vec![name(&mut file, 0)?]);
    }
    file.seek_relative(4)?;
    let count = number(&mut file)?.min(MAX_COLLECTION);
    let starts: Vec<_> = (0..count)
        .map(|_| number(&mut file))
        .collect::<io::Result<_>>()?;
    let names = starts
        .into_iter()
        .map(|start| name(&mut file, start.into()));
    names.collect()
}

/// The names of the font whose table directory begins at `start`.
fn name(file: &mut File, start: u64) -> io::Result<FontName> {
    file.seek(SeekFrom::Start(start + 4))?;
    let mut count = [0; 2];
    file.read_exact(&mut count)?;
    file.seek_relative(6)?;
    for _ in 0..u16::from_be_bytes(count).min(MAX_TABLES) {
        let mut tag = [0; 4];
        file.read_exact(&mut tag)?;
        let [_checksum, offset, length] = [number(file)?, number(file)?, number(file)?];
        if tag == *NAME_TABLE && length <= MAX_NAMES {
            file.seek(SeekFrom::Start(offset.into()))?;
            let mut table = Vec::new();
            file.take(length.into()).read_to_end(&mut table)?;
            return Ok(parse(&table));
        }
    }
    Ok(FontName::default())
}

fn number(file: &mut File) -> io::Result<u32> {
    let mut bytes = [0; 4];
    file.read_exact(&mut bytes)?;
    Ok(u32::from_be_bytes(bytes))
}

fn parse(table: &[u8]) -> FontName {
    let mut font = FontName::default();
    let Ok(table) = Name::read(FontData::new(table)) else {
        return font;
    };
    for record in table.name_record() {
        let names = match record.name_id() {
            NameId::FAMILY_NAME => &mut font.simple.families,
            NameId::SUBFAMILY_NAME => &mut font.simple.styles,
            NameId::TYPOGRAPHIC_FAMILY_NAME => &mut font.typographic.families,
            NameId::TYPOGRAPHIC_SUBFAMILY_NAME => &mut font.typographic.styles,
            _ => continue,
        };
        if let Ok(name) = record.string(table.string_data()) {
            names.push(name.to_string());
        }
    }
    font
}

#[cfg(test)]
mod tests {
    use spwk_testkit::api::DiskFileService;
    use spwk_testkit::api::TestFolder;

    use super::*;

    const FONTS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../theme/fonts");

    fn find(folder: &str, family: &str) -> Option<PackFont> {
        let folder = FileLocation::new(PathBuf::from(folder));
        find_font(&DiskFileService, &[folder], family)
    }

    #[test]
    fn finds_the_regular_font_of_a_family() {
        for (family, file) in [
            ("noto sans", "NotoSans-Regular.ttf"),
            ("Noto Sans Mono", "NotoSansMono-Regular.ttf"),
            ("Noto Sans SemiBold", "NotoSans-SemiBold.ttf"),
        ] {
            let font = find(FONTS, family).unwrap();
            let expected = fs::read(Path::new(FONTS).join(file)).unwrap();
            assert!(font.content == expected, "{family}");
            assert_eq!(font.index, 0);
        }
        assert_eq!(find(FONTS, "Noto Serif"), None);
    }

    /// The size of what stands before the font in a collection of one.
    const HEAD: u32 = 16;

    #[test]
    fn looks_into_folders_and_collections_and_passes_what_is_damaged() {
        let folder = TestFolder::new();
        let mono = fs::read(Path::new(FONTS).join("NotoSansMono-Regular.ttf")).unwrap();
        let deep = folder.path().join("a/b");
        fs::create_dir_all(&deep).unwrap();
        fs::write(folder.path().join("a.ttf"), "nothing").unwrap();
        fs::write(folder.path().join("b.ttc"), COLLECTION).unwrap();
        fs::write(deep.join("c.TTF"), &mono).unwrap();
        let root = folder.path().to_str().unwrap().to_owned();
        assert!(find(&root, "Noto Sans Mono").is_some());
        assert_eq!(find("/no/such/folder", "Noto Sans Mono"), None);

        // In a collection, the tables begin later than in the file alone.
        let mut collection = [COLLECTION.as_slice(), &[0, 1, 0, 0]].concat();
        collection.extend(1_u32.to_be_bytes());
        collection.extend(HEAD.to_be_bytes());
        let mut font = mono;
        let tables = usize::from(u16::from_be_bytes([font[4], font[5]]));
        for table in 0..tables {
            let offset = 12 + 16 * table + 8..12 + 16 * table + 12;
            let before = u32::from_be_bytes(font[offset.clone()].try_into().unwrap());
            font[offset].copy_from_slice(&(before + HEAD).to_be_bytes());
        }
        collection.extend(font);
        fs::write(deep.join("c.TTF"), collection).unwrap();
        let found = find(&root, "Noto Sans Mono").unwrap();
        assert_eq!(found.index, 0);
    }
}
