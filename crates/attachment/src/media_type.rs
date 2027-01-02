// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Kinds of files.

/// The kind of an attachment.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum MediaType {
    /// A JPEG image.
    Jpeg,
    /// A PNG image.
    Png,
    /// A PDF document.
    Pdf,
    /// Plain text.
    Text,
    /// A text document of Office Open XML.
    Docx,
    /// A spreadsheet of Office Open XML.
    Xlsx,
    /// A text document of `OpenDocument`.
    Odt,
    /// A spreadsheet of `OpenDocument`.
    Ods,
    /// Any other file.
    Other,
}

const JPEG: &[u8] = b"\xff\xd8\xff";
const PNG: &[u8] = b"\x89PNG\r\n\x1a\n";
const PDF: &[u8] = b"%PDF-";
const ZIP: &[u8] = b"PK\x03\x04";

impl MediaType {
    /// Every kind.
    pub const ALL: [Self; 9] = [
        Self::Jpeg,
        Self::Png,
        Self::Pdf,
        Self::Text,
        Self::Docx,
        Self::Xlsx,
        Self::Odt,
        Self::Ods,
        Self::Other,
    ];

    /// The kind of a file, by its content first. `extension` tells apart what looks the same.
    pub(crate) fn of(content: &[u8], extension: &str) -> Self {
        if content.starts_with(JPEG) {
            return Self::Jpeg;
        }
        if content.starts_with(PNG) {
            return Self::Png;
        }
        if content.starts_with(PDF) {
            return Self::Pdf;
        }
        let named = Self::ALL
            .into_iter()
            .find(|kind| kind.extension().eq_ignore_ascii_case(extension));
        match named {
            Some(kind @ (Self::Docx | Self::Xlsx | Self::Odt | Self::Ods))
                if content.starts_with(ZIP) =>
            {
                kind
            }
            Some(Self::Text) if str::from_utf8(content).is_ok() => Self::Text,
            _ => Self::Other,
        }
    }

    /// The kind that is registered under this name.
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|kind| kind.name() == name)
    }

    /// The name that is registered with IANA.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Jpeg => "image/jpeg",
            Self::Png => "image/png",
            Self::Pdf => "application/pdf",
            Self::Text => "text/plain",
            Self::Docx => "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
            Self::Xlsx => "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
            Self::Odt => "application/vnd.oasis.opendocument.text",
            Self::Ods => "application/vnd.oasis.opendocument.spreadsheet",
            Self::Other => "application/octet-stream",
        }
    }

    /// The extension of a file of this kind, without the point.
    #[must_use]
    pub const fn extension(self) -> &'static str {
        match self {
            Self::Jpeg => "jpg",
            Self::Png => "png",
            Self::Pdf => "pdf",
            Self::Text => "txt",
            Self::Docx => "docx",
            Self::Xlsx => "xlsx",
            Self::Odt => "odt",
            Self::Ods => "ods",
            Self::Other => "bin",
        }
    }

    /// Whether the kind is an image, which holds no metadata once it is attached.
    #[must_use]
    pub const fn is_image(self) -> bool {
        matches!(self, Self::Jpeg | Self::Png)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_content_goes_before_the_name() {
        for (content, extension, expected) in [
            (PDF, "jpg", MediaType::Pdf),
            (JPEG, "txt", MediaType::Jpeg),
            (ZIP, "ODT", MediaType::Odt),
            (ZIP, "zip", MediaType::Other),
            (b"text", "txt", MediaType::Text),
            (b"\xff\xfe", "txt", MediaType::Other),
            (b"text", "docx", MediaType::Other),
            (b"MZ", "exe", MediaType::Other),
        ] {
            assert_eq!(MediaType::of(content, extension), expected, "{extension}");
        }
        for kind in MediaType::ALL {
            assert_eq!(MediaType::from_name(kind.name()), Some(kind));
        }
    }
}
