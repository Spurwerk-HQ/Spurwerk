// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Whether a colour profile may stand in a PDF/A (ISO 15076-1 §7.2, ISO 19005-4 §6.2.4).

use spwk_image_decoder::api::Channels;

/// The length of the header in bytes.
const HEADER: usize = 128;
/// The newest major version that readers of PDF 2.0 know.
const NEWEST_VERSION: u8 = 4;

/// Whether `profile` has a header that describes colours with these `channels`.
pub(super) fn describes(profile: &[u8], channels: Channels) -> bool {
    let word = |place: usize| -> Option<&[u8; 4]> { profile.get(place..)?.first_chunk() };
    let space = match channels {
        Channels::Grey => b"GRAY",
        Channels::Rgb => b"RGB ",
    };
    let is_whole = word(0).is_some_and(|length| {
        usize::try_from(u32::from_be_bytes(*length)) == Ok(profile.len()) && profile.len() > HEADER
    });
    let is_known = word(8).is_some_and(|[version, ..]| *version <= NEWEST_VERSION);
    let is_device = matches!(word(12), Some(b"mntr" | b"scnr" | b"prtr" | b"spac"));
    is_whole
        && is_known
        && is_device
        && word(16) == Some(space)
        && matches!(word(20), Some(b"XYZ " | b"Lab "))
        && word(36) == Some(b"acsp")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pdf::SRGB_PROFILE;

    #[test]
    fn only_a_whole_profile_of_the_same_channels_is_embedded() {
        assert!(describes(SRGB_PROFILE, Channels::Rgb));
        assert!(!describes(SRGB_PROFILE, Channels::Grey));
        assert!(!describes(&SRGB_PROFILE[..200], Channels::Rgb));
        assert!(!describes(b"colour profile", Channels::Rgb));
        let mut newer = SRGB_PROFILE.to_vec();
        newer[8] = 5;
        assert!(!describes(&newer, Channels::Rgb));
    }
}
