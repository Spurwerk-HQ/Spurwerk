// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The single-file bundle of a Flatpak.
//!
//! It is the superblock of an `OSTree` static delta, a serialised `GVariant` of the type
//! `(a{sv}tayay(a{sv}aya(say)sstayay)aya(uayttay)a(yaytt))`. The time after the metadata is in
//! seconds since 1970 with the highest byte first. The end of the metadata stands in the last bytes
//! of the file with the lowest byte first, as wide as the length of the file needs.

const TIME_SIZE: usize = 8;
/// How every bundle begins: the key of the first entry of its metadata.
const START: &[u8] = b"flatpak\0";

/// Why the time of a bundle could not be set.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub(crate) enum BundleError {
    #[error("the file is no bundle of a Flatpak")]
    Damaged,
}

/// Writes `time`, in seconds since 1970, as the time at which the bundle was made.
pub(super) fn set_time(bundle: &mut [u8], time: u64) -> Result<(), BundleError> {
    if !bundle.starts_with(START) {
        return Err(BundleError::Damaged);
    }
    let start = metadata_end(bundle)
        .and_then(|end| end.checked_next_multiple_of(TIME_SIZE))
        .ok_or(BundleError::Damaged)?;
    let field = bundle.get_mut(start..).ok_or(BundleError::Damaged)?;
    let field = field.first_chunk_mut().ok_or(BundleError::Damaged)?;
    *field = time.to_be_bytes();
    Ok(())
}

fn metadata_end(bundle: &[u8]) -> Option<usize> {
    let end = match bundle.len() {
        ..=0xff => usize::from(*bundle.last()?),
        0x100..=0xffff => usize::from(u16::from_le_bytes(*bundle.last_chunk()?)),
        0x1_0000..=0xffff_ffff => {
            usize::try_from(u32::from_le_bytes(*bundle.last_chunk()?)).ok()?
        }
        _ => usize::try_from(u64::from_le_bytes(*bundle.last_chunk()?)).ok()?,
    };
    (end < bundle.len()).then_some(end)
}

#[cfg(test)]
mod tests {
    use super::*;

    const TIME: u64 = 0x0102_0304_0506_0708;

    /// A bundle whose metadata is `metadata` bytes long, followed by `rest` bytes.
    fn bundle(metadata: usize, rest: usize, time: u64, offset: &[u8]) -> Vec<u8> {
        let mut bytes = START.to_vec();
        bytes.resize(metadata, 0xee);
        bytes.resize(metadata.next_multiple_of(TIME_SIZE), 0);
        bytes.extend(time.to_be_bytes());
        bytes.resize(bytes.len() + rest, 0xdd);
        bytes.extend(offset);
        bytes
    }

    #[test]
    fn only_the_time_changes_in_bundles_of_every_size() {
        for (metadata, rest, offset) in [
            (13, 40, 13_u8.to_le_bytes().to_vec()),
            (300, 40, 300_u16.to_le_bytes().to_vec()),
            (70_001, 90, 70_001_u32.to_le_bytes().to_vec()),
        ] {
            let mut first = bundle(metadata, rest, 1, &offset);
            set_time(&mut first, TIME).unwrap();
            assert_eq!(first, bundle(metadata, rest, TIME, &offset), "{metadata}");
        }
    }

    #[test]
    fn another_file_is_refused() {
        let past_the_end = bundle(13, 40, 1, &[0xff]);
        let without_time = [START, &[8]].concat();
        for bytes in [Vec::new(), vec![0; 64], past_the_end, without_time] {
            let mut changed = bytes.clone();
            assert_eq!(set_time(&mut changed, TIME), Err(BundleError::Damaged));
            assert_eq!(changed, bytes);
        }
    }
}
