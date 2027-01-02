// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! One embedded file.

use std::fmt;
use std::sync::Arc;

use spwk_shared_kernel::api::ContentHash;

use crate::image::ImageInfo;
use crate::jpeg;
use crate::media_type::MediaType;
use crate::png;

/// A file as a Project holds it, named by its content. A clone shares the content.
#[derive(Clone, PartialEq, Eq)]
pub struct Attachment {
    hash: ContentHash,
    media_type: MediaType,
    image: Option<ImageInfo>,
    content: Arc<[u8]>,
}

/// Why a file cannot be attached.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum AttachmentError {
    /// There is nothing in the file.
    #[error("the file is empty")]
    Empty,
    /// The file is larger than [`Attachment::MAX_BYTES`].
    #[error("the file is larger than {} MiB", Attachment::MAX_BYTES >> 20)]
    TooLarge,
    /// The image is damaged, or its form is not known.
    #[error("the image is damaged or has a form that is not known")]
    Image,
    /// The image has more than [`ImageInfo::MAX_PIXELS`].
    #[error("the image has too many pixels")]
    TooManyPixels,
    /// The stored image tells more than how it looks.
    #[error("the image carries metadata")]
    Metadata,
}

impl Attachment {
    /// The largest file.
    pub const MAX_BYTES: usize = 50 << 20;

    /// The attachment that holds `content`, an image without its metadata except orientation and
    /// colour profile, any other file as it is. The `extension` of the file's name tells only
    /// kinds of documents apart.
    ///
    /// # Errors
    ///
    /// Returns an error if the file is empty or too large or an image that cannot be read.
    pub fn new(content: &[u8], extension: &str) -> Result<Self, AttachmentError> {
        check_size(content)?;
        let media_type = MediaType::of(content, extension);
        match media_type {
            MediaType::Jpeg => Self::stored(media_type, jpeg::cleaned(content)?),
            MediaType::Png => Self::stored(media_type, png::cleaned(content)?),
            MediaType::Pdf
            | MediaType::Text
            | MediaType::Docx
            | MediaType::Xlsx
            | MediaType::Odt
            | MediaType::Ods
            | MediaType::Other => Self::stored(media_type, content.to_vec()),
        }
    }

    /// The attachment as a file of a Project holds it, which stays as it is.
    ///
    /// # Errors
    ///
    /// Returns an error if the file is empty or too large or an image that cannot be read or carries
    /// other metadata than orientation and colour profile.
    pub fn stored(media_type: MediaType, content: Vec<u8>) -> Result<Self, AttachmentError> {
        check_size(&content)?;
        let head = match media_type {
            MediaType::Jpeg => Some(jpeg::head(&content)?),
            MediaType::Png => Some(png::head(&content)?),
            MediaType::Pdf
            | MediaType::Text
            | MediaType::Docx
            | MediaType::Xlsx
            | MediaType::Odt
            | MediaType::Ods
            | MediaType::Other => None,
        };
        if head.is_some_and(|head| head.has_metadata) {
            return Err(AttachmentError::Metadata);
        }
        Ok(Self {
            hash: ContentHash::of(&content),
            media_type,
            image: head.map(|head| head.info),
            content: content.into(),
        })
    }

    /// The name of the attachment.
    #[must_use]
    pub const fn hash(&self) -> ContentHash {
        self.hash
    }

    /// What kind of file it is.
    #[must_use]
    pub const fn media_type(&self) -> MediaType {
        self.media_type
    }

    /// What the image is like, or `None` for any other file.
    #[must_use]
    pub const fn image(&self) -> Option<ImageInfo> {
        self.image
    }

    /// The bytes of the file.
    #[must_use]
    pub const fn content(&self) -> &Arc<[u8]> {
        &self.content
    }
}

impl fmt::Debug for Attachment {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Attachment")
            .field("hash", &self.hash)
            .field("media_type", &self.media_type)
            .field("image", &self.image)
            .field("size", &self.content.len())
            .finish()
    }
}

const fn check_size(content: &[u8]) -> Result<(), AttachmentError> {
    if content.is_empty() {
        return Err(AttachmentError::Empty);
    }
    if content.len() > Attachment::MAX_BYTES {
        return Err(AttachmentError::TooLarge);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;
    use crate::orientation::Orientation;
    use crate::sample;

    fn has(content: &[u8], text: &str) -> bool {
        content
            .windows(text.len())
            .any(|part| part == text.as_bytes())
    }

    #[test]
    fn an_image_keeps_only_orientation_and_colour_profile() {
        for (image, media_type) in [
            (sample::jpeg(), MediaType::Jpeg),
            (sample::png(), MediaType::Png),
        ] {
            assert!(has(&image, sample::SECRET));
            let attachment = Attachment::new(&image, "").unwrap();
            assert_eq!(attachment.media_type(), media_type);
            assert!(!has(attachment.content(), sample::SECRET), "{media_type:?}");
            assert!(has(attachment.content(), sample::PROFILE), "{media_type:?}");
            let info = attachment.image().unwrap();
            assert_eq!((info.width, info.height), (40, 30));
            assert_eq!(info.orientation, Orientation::RightTop);

            let again = Attachment::new(attachment.content(), "").unwrap();
            assert_eq!(again, attachment, "a clean image stays as it is");
        }
    }

    #[test]
    fn a_stored_image_with_metadata_is_refused() {
        for image in [sample::jpeg(), sample::png()] {
            let media_type = MediaType::of(&image, "");
            let refused = Attachment::stored(media_type, image.clone());
            assert_eq!(refused, Err(AttachmentError::Metadata));

            let clean = Attachment::new(&image, "").unwrap();
            let stored = Attachment::stored(media_type, clean.content().to_vec());
            assert_eq!(stored.as_ref(), Ok(&clean));
            let followed = [clean.content(), sample::SECRET.as_bytes()].concat();
            let refused = Attachment::stored(media_type, followed);
            assert_eq!(refused, Err(AttachmentError::Metadata), "{media_type:?}");
        }
    }

    #[test]
    fn an_image_has_a_limit_of_pixels() {
        let info = |width: u32| {
            let mut wide = sample::png();
            // The width and the height in IHDR.
            wide[16..20].copy_from_slice(&width.to_be_bytes());
            wide[20..24].copy_from_slice(&1_u32.to_be_bytes());
            Attachment::new(&wide, "").map(|image| image.image().unwrap().width)
        };
        assert_eq!(info(100_000_000), Ok(100_000_000));
        assert_eq!(info(100_000_001), Err(AttachmentError::TooManyPixels));
    }

    #[test]
    fn another_file_stays_as_it_is() {
        let document = b"%PDF-2.0 /Author (someone)";
        let attachment = Attachment::new(document, "PDF").unwrap();
        assert_eq!(attachment.content().as_ref(), document);
        assert_eq!(attachment.hash(), ContentHash::of(document));
        assert_eq!(attachment.image(), None);
    }

    #[test]
    fn a_file_without_a_use_is_refused() {
        let large = vec![0; Attachment::MAX_BYTES + 1];
        let mut huge = sample::png();
        // The width in IHDR.
        huge[16..20].copy_from_slice(&u32::MAX.to_be_bytes());
        let cut = |image: Vec<u8>| image[..image.len() / 2].to_vec();
        for (content, error) in [
            (Vec::new(), AttachmentError::Empty),
            (large, AttachmentError::TooLarge),
            (huge, AttachmentError::TooManyPixels),
            (cut(sample::png()), AttachmentError::Image),
            (cut(sample::jpeg()), AttachmentError::Image),
        ] {
            assert_eq!(Attachment::new(&content, ""), Err(error));
        }
    }

    proptest! {
        /// Changed bytes give an error or an image that stays the same when it is read again.
        #[test]
        fn a_changed_image_never_panics(
            changes in prop::collection::vec((any::<prop::sample::Index>(), any::<u8>()), 1..6),
            is_jpeg in any::<bool>(),
        ) {
            let mut image = if is_jpeg { sample::jpeg() } else { sample::png() };
            for (place, byte) in changes {
                let place = place.index(image.len());
                image[place] = byte;
            }
            if let Ok(attachment) = Attachment::new(&image, "") {
                let again = Attachment::new(attachment.content(), "");
                prop_assert_eq!(again, Ok(attachment));
            }
        }
    }
}
