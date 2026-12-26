// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The libraries that a Windows program loads at its start, from its import tables (PE format,
//! "Import Directory Table" and "Delay-Load Directory Table").

/// Where the DOS header holds the offset of the PE header.
const PE_OFFSET_AT: usize = 0x3c;
const PE_SIGNATURE: &[u8] = b"PE\0\0";
/// The size of the COFF header, which follows the signature.
const COFF_HEADER_SIZE: usize = 20;
/// The magic number of an optional header for 64 bits, PE32+.
const PE32_PLUS: u16 = 0x20b;
/// Where the data directories start in an optional header of PE32+.
const DIRECTORIES_AT: usize = 112;
const DIRECTORY_SIZE: usize = 8;
const SECTION_HEADER_SIZE: usize = 40;

/// A data directory that names libraries.
struct Table {
    directory: usize,
    entry_size: usize,
    /// Where an entry holds the address of the library's name.
    name_at: usize,
}

const TABLES: [Table; 2] = [
    Table {
        directory: 1,
        entry_size: 20,
        name_at: 12,
    },
    // Loaded on first use.
    Table {
        directory: 13,
        entry_size: 32,
        name_at: 4,
    },
];

/// Why the libraries of a file could not be read.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub(crate) enum ImportError {
    #[error("the file is no Windows program for 64 bits")]
    Format,
    #[error("the import table leaves the file")]
    Damaged,
}

/// A range of addresses in memory and where the file holds it.
struct Section {
    address: usize,
    size: usize,
    offset: usize,
}

/// The names of the libraries, as the program spells them.
pub(crate) fn libraries(file: &[u8]) -> Result<Vec<String>, ImportError> {
    let pe = number(file, PE_OFFSET_AT).ok_or(ImportError::Format)?;
    let coff = pe + PE_SIGNATURE.len();
    let optional = coff + COFF_HEADER_SIZE;
    if file.get(pe..coff) != Some(PE_SIGNATURE) || short(file, optional) != Some(PE32_PLUS) {
        return Err(ImportError::Format);
    }
    let sections = sections(file, coff, optional).ok_or(ImportError::Damaged)?;
    let mut names = Vec::new();
    for table in TABLES {
        let directory = optional + DIRECTORIES_AT + table.directory * DIRECTORY_SIZE;
        let address = number(file, directory).ok_or(ImportError::Damaged)?;
        if address != 0 {
            read_table(file, &sections, &table, address, &mut names).ok_or(ImportError::Damaged)?;
        }
    }
    Ok(names)
}

fn sections(file: &[u8], coff: usize, optional: usize) -> Option<Vec<Section>> {
    let count = usize::from(short(file, coff + 2)?);
    let first = optional + usize::from(short(file, coff + 16)?);
    let headers = (0..count).map(|index| first + index * SECTION_HEADER_SIZE);
    headers
        .map(|header| {
            Some(Section {
                address: number(file, header + 12)?,
                size: number(file, header + 16)?,
                offset: number(file, header + 20)?,
            })
        })
        .collect()
}

/// Adds the names of the table at `address`, which ends with an entry without a name.
fn read_table(
    file: &[u8],
    sections: &[Section],
    table: &Table,
    address: usize,
    names: &mut Vec<String>,
) -> Option<()> {
    let mut entry = offset(sections, address)?;
    loop {
        let name = number(file, entry + table.name_at)?;
        if name == 0 {
            return Some(());
        }
        let name = file.get(offset(sections, name)?..)?;
        let end = name.iter().position(|byte| *byte == 0)?;
        names.push(String::from_utf8_lossy(name.get(..end)?).into_owned());
        entry += table.entry_size;
    }
}

/// Where the file holds `address`.
fn offset(sections: &[Section], address: usize) -> Option<usize> {
    let holds = |section: &&Section| {
        address
            .checked_sub(section.address)
            .is_some_and(|inside| inside < section.size)
    };
    let section = sections.iter().find(holds)?;
    Some(address - section.address + section.offset)
}

fn short(file: &[u8], at: usize) -> Option<u16> {
    let (bytes, _) = file.get(at..)?.split_first_chunk()?;
    Some(u16::from_le_bytes(*bytes))
}

fn number(file: &[u8], at: usize) -> Option<usize> {
    let (bytes, _) = file.get(at..)?.split_first_chunk()?;
    usize::try_from(u32::from_le_bytes(*bytes)).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    const PE: usize = 0x40;
    const OPTIONAL: usize = PE + 4 + COFF_HEADER_SIZE;
    const OPTIONAL_SIZE: usize = 240;
    const SECTION_OFFSET: usize = 0x200;
    const SECTION_ADDRESS: usize = 0x1000;

    fn put(file: &mut [u8], at: usize, bytes: &[u8]) {
        file[at..at + bytes.len()].copy_from_slice(bytes);
    }

    fn put_number(file: &mut [u8], at: usize, number: usize) {
        let number = u32::try_from(number).unwrap();
        put(file, at, &number.to_le_bytes());
    }

    /// A program with one section that imports `A.dll` and loads `B.dll` on first use.
    fn program() -> Vec<u8> {
        let mut file = vec![0; 0x400];
        put_number(&mut file, PE_OFFSET_AT, PE);
        put(&mut file, PE, PE_SIGNATURE);
        put(&mut file, PE + 4 + 2, &1_u16.to_le_bytes());
        let size = u16::try_from(OPTIONAL_SIZE).unwrap();
        put(&mut file, PE + 4 + 16, &size.to_le_bytes());
        put(&mut file, OPTIONAL, &PE32_PLUS.to_le_bytes());
        let directories = OPTIONAL + DIRECTORIES_AT;
        put_number(&mut file, directories + DIRECTORY_SIZE, SECTION_ADDRESS);
        let delayed = SECTION_ADDRESS + 0x80;
        put_number(&mut file, directories + 13 * DIRECTORY_SIZE, delayed);
        let section = OPTIONAL + OPTIONAL_SIZE;
        put_number(&mut file, section + 12, SECTION_ADDRESS);
        put_number(&mut file, section + 16, 0x200);
        put_number(&mut file, section + 20, SECTION_OFFSET);
        put_number(&mut file, SECTION_OFFSET + 12, SECTION_ADDRESS + 0x100);
        put_number(&mut file, SECTION_OFFSET + 0x84, SECTION_ADDRESS + 0x110);
        put(&mut file, SECTION_OFFSET + 0x100, b"A.dll\0");
        put(&mut file, SECTION_OFFSET + 0x110, b"B.dll\0");
        file
    }

    #[test]
    fn reads_both_tables() {
        assert_eq!(libraries(&program()).unwrap(), ["A.dll", "B.dll"]);
    }

    #[test]
    fn refuses_other_files() {
        assert_eq!(libraries(b"PK"), Err(ImportError::Format));
        let mut program = program();
        put(&mut program, OPTIONAL, &0x10b_u16.to_le_bytes());
        assert_eq!(libraries(&program), Err(ImportError::Format));
    }

    #[test]
    fn a_shortened_program_is_an_error() {
        let program = program();
        for length in 0..SECTION_OFFSET + 0x116 {
            assert!(libraries(&program[..length]).is_err(), "{length}");
        }
    }
}
