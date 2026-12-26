// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The user's images in a preview, which are decoded in the background.

use std::collections::BTreeMap;
use std::sync::Arc;

use eframe::egui::Color32;
use eframe::egui::ColorImage;
use eframe::egui::Context;
use eframe::egui::TextureHandle;
use eframe::egui::TextureId;
use eframe::egui::TextureOptions;
use spwk_attachment::api::Attachment;
use spwk_document_layout::api::Layout;
use spwk_image_decoder::api::Thumbnail;
use spwk_shared_kernel::api::ContentHash;

#[derive(Default)]
enum State {
    /// Asked for, or damaged.
    #[default]
    Missing,
    Decoded(Arc<Thumbnail>),
    Drawn(TextureHandle),
}

/// The images that were seen since the dialog opened.
#[derive(Default)]
pub(crate) struct PreviewImages {
    images: BTreeMap<ContentHash, State>,
    /// Images that have to be decoded.
    wanted: Vec<Attachment>,
}

impl std::fmt::Debug for PreviewImages {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.debug_set().entries(self.images.keys()).finish()
    }
}

impl PreviewImages {
    /// Asks for the images of `layout` that are not known and makes the others ready to be drawn.
    pub(super) fn prepare(&mut self, context: &Context, layout: &Layout) {
        for placed in layout.pictures() {
            let attachment = &placed.picture.attachment;
            let state = self.images.entry(attachment.hash()).or_insert_with(|| {
                self.wanted.push(attachment.clone());
                State::Missing
            });
            if let State::Decoded(image) = state {
                let size = [image.width, image.height];
                let pixels = image.pixels.iter();
                let pixels = pixels.map(|[red, green, blue, opacity]| {
                    Color32::from_rgba_unmultiplied(*red, *green, *blue, *opacity)
                });
                let image = ColorImage::new(size, pixels.collect());
                let options = TextureOptions::LINEAR;
                *state = State::Drawn(context.load_texture("preview-image", image, options));
            }
        }
    }

    /// The images that have to be decoded, each once.
    pub(super) fn take_wanted(&mut self) -> Vec<Attachment> {
        std::mem::take(&mut self.wanted)
    }

    /// Takes over a decoded image, or `None` for one that cannot be read.
    pub(super) fn receive(&mut self, hash: ContentHash, image: Option<Arc<Thumbnail>>) {
        let state = image.map_or(State::Missing, State::Decoded);
        self.images.insert(hash, state);
    }

    /// The texture of an image, once there is one.
    pub(crate) fn texture(&self, hash: ContentHash) -> Option<TextureId> {
        match self.images.get(&hash)? {
            State::Drawn(texture) => Some(texture.id()),
            State::Missing | State::Decoded(_) => None,
        }
    }
}
