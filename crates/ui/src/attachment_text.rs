// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What the user reads about files that belong to notes.

use std::borrow::Cow;

use spwk_attachment::api::Attachment;
use spwk_attachment::api::AttachmentError;
use spwk_attachment::api::MediaType;
use spwk_l10n::api::Arguments;
use spwk_l10n::api::Number;
use spwk_l10n::api::Translator;
use spwk_shared_kernel::api::MessageId;
use spwk_track::api::Alternative;
use spwk_track::api::NoteFile;

use crate::attachment_desk::AttachFailure;

const BYTES_PER_KILOBYTE: usize = 1000;
const KILOBYTES_PER_MEGABYTE: usize = 1000;

impl From<AttachmentError> for AttachFailure {
    fn from(error: AttachmentError) -> Self {
        match error {
            AttachmentError::Empty => Self::Empty,
            AttachmentError::TooLarge => Self::TooLarge,
            AttachmentError::TooManyPixels => Self::TooManyPixels,
            AttachmentError::Image | _ => Self::Image,
        }
    }
}

/// What the user calls the file, or that it has no title.
pub(crate) fn title<'a>(file: &'a NoteFile, translator: &'a Translator) -> Cow<'a, str> {
    if file.title.is_empty() {
        translator.text(MessageId::new("attachment-untitled"))
    } else {
        Cow::Borrowed(&file.title)
    }
}

/// The kind of a file.
pub(crate) fn kind(kind: MediaType, translator: &Translator) -> Cow<'_, str> {
    translator.text(match kind {
        MediaType::Jpeg => MessageId::new("attachment-kind-jpeg"),
        MediaType::Png => MessageId::new("attachment-kind-png"),
        MediaType::Pdf => MessageId::new("attachment-kind-pdf"),
        MediaType::Text => MessageId::new("attachment-kind-text"),
        MediaType::Docx | MediaType::Odt => MessageId::new("attachment-kind-document"),
        MediaType::Xlsx | MediaType::Ods => MessageId::new("attachment-kind-spreadsheet"),
        MediaType::Other | _ => MessageId::new("attachment-kind-other"),
    })
}

/// The size of a file in whole kilobytes, or from one megabyte on in megabytes with one decimal.
pub(crate) fn size(attachment: &Attachment, translator: &Translator) -> String {
    let kilobytes = attachment.content().len().div_ceil(BYTES_PER_KILOBYTE);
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

/// What an image shows, or what is said instead.
pub(crate) fn alternative<'a>(
    alternative: &'a Alternative,
    translator: &'a Translator,
) -> Cow<'a, str> {
    match alternative {
        Alternative::Missing => translator.text(MessageId::new("attachment-not-described")),
        Alternative::Decorative => translator.text(MessageId::new("attachment-is-decorative")),
        Alternative::Text(text) => Cow::Borrowed(text),
    }
}

/// Says why the file with this name was not attached.
pub(crate) fn not_attached(file: &str, reason: AttachFailure, translator: &Translator) -> String {
    let id = match reason {
        AttachFailure::Missing => MessageId::new("attach-missing"),
        AttachFailure::Denied => MessageId::new("attach-denied"),
        AttachFailure::TooLarge => MessageId::new("attach-too-large"),
        AttachFailure::Empty => MessageId::new("attach-empty"),
        AttachFailure::Image => MessageId::new("attach-image"),
        AttachFailure::TooManyPixels => MessageId::new("attach-too-many-pixels"),
        AttachFailure::Unreadable => MessageId::new("attach-unreadable"),
    };
    translator.text_with(id, &Arguments::new().text("file", file))
}

#[cfg(test)]
mod tests {
    use spwk_l10n::api::Languages;

    use super::*;

    #[test]
    fn a_size_is_never_nothing() {
        let bundled = Languages::bundled().unwrap();
        let translator = Translator::new(&bundled, "de-DE").unwrap();
        for (bytes, expected) in [
            (1, "1 kB"),
            (999_000, "999 kB"),
            (999_001, "1,0 MB"),
            (2_345_678, "2,4 MB"),
        ] {
            let attachment = Attachment::new(&vec![b'a'; bytes], "txt").unwrap();
            let size = size(&attachment, &translator).replace('\u{a0}', " ");
            assert_eq!(size, expected);
        }
    }
}
