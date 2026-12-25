// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The size of files in words.

use spwk_l10n::api::Arguments;
use spwk_l10n::api::Number;
use spwk_l10n::api::Translator;
use spwk_shared_kernel::api::MessageId;

const BYTES_PER_KILOBYTE: u64 = 1000;
const KILOBYTES_PER_MEGABYTE: usize = 1000;

/// `bytes` in whole kilobytes, or from one megabyte on in megabytes with one decimal.
pub(crate) fn size(bytes: u64, translator: &Translator) -> String {
    let kilobytes = usize::try_from(bytes.div_ceil(BYTES_PER_KILOBYTE)).unwrap_or(usize::MAX);
    let (id, number) = if kilobytes < KILOBYTES_PER_MEGABYTE {
        let number = Number::whole(kilobytes);
        (MessageId::new("attachment-kilobytes"), number)
    } else {
        let tenths = Number::whole(kilobytes.div_ceil(KILOBYTES_PER_MEGABYTE / 10));
        let number = Number {
            value: tenths.value / 10.0,
            decimals: 1,
        };
        (MessageId::new("attachment-megabytes"), number)
    };
    translator.text_with(id, &Arguments::new().number("size", number))
}

#[cfg(test)]
mod tests {
    use spwk_l10n::api::Languages;

    use super::*;

    #[test]
    fn a_size_is_rounded_up() {
        let bundled = Languages::bundled().unwrap();
        let translator = Translator::new(&bundled, "de-DE").unwrap();
        for (bytes, expected) in [
            (0, "0 kB"),
            (1, "1 kB"),
            (999_000, "999 kB"),
            (999_001, "1,0 MB"),
            (2_345_678, "2,4 MB"),
        ] {
            let size = size(bytes, &translator).replace('\u{a0}', " ");
            assert_eq!(size, expected);
        }
    }
}
