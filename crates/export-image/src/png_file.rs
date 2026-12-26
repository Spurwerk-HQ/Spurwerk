// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! PNG, Third Edition (04 §6.1).

use png::BitDepth;
use png::ColorType;
use png::Encoder;
use png::EncodingError;
use png::PixelDimensions;
use png::SrgbRenderingIntent;
use png::Unit;
use png::text_metadata::ITXtChunk;
use spwk_document::api::Document;
use spwk_document_layout::api::Element;
use spwk_document_layout::api::Role;
use spwk_document_layout::api::lay_out_in_own_language;
use spwk_l10n::api::Languages;
use spwk_ports_component::api::ComponentDescriptor;
use spwk_ports_component::api::ComponentId;
use spwk_ports_component::api::ExtensionPoint;
use spwk_ports_component::api::Origin;
use spwk_ports_interchange::api::DataPolicy;
use spwk_ports_interchange::api::DocumentExporter;
use spwk_ports_interchange::api::DocumentExporterDescriptor;
use spwk_ports_interchange::api::ExportError;
use spwk_ports_interchange::api::FileType;
use spwk_ports_interchange::api::FindingPolicy;
use spwk_ports_interchange::api::Graphics;
use spwk_ports_interchange::api::PageCount;
use spwk_shared_kernel::api::MessageId;

use crate::picture;
use crate::picture::Picture;

/// Writes plans of one page as PNG files.
#[derive(Clone, Debug)]
pub struct PngExporter {
    languages: Languages,
}

impl PngExporter {
    /// An exporter that sets documents in `languages`.
    #[must_use]
    pub const fn new(languages: Languages) -> Self {
        Self { languages }
    }
}

impl DocumentExporter for PngExporter {
    fn descriptor(&self) -> DocumentExporterDescriptor {
        DocumentExporterDescriptor {
            component: ComponentDescriptor {
                id: ComponentId::new("export-png"),
                name: MessageId::new("export-png-name"),
                description: MessageId::new("export-png-description"),
                extension_point: ExtensionPoint::Exporter,
                origin: Origin::BuiltIn,
            },
            file: FileType {
                name: MessageId::new("file-type-png"),
                extension: "png",
                media_type: "image/png",
            },
            pages: PageCount::One,
            graphics: Graphics::Pixels,
            findings: FindingPolicy::Write,
            data: DataPolicy::Refuse,
        }
    }

    fn export(&self, document: &Document) -> Result<Vec<u8>, ExportError> {
        let layout = lay_out_in_own_language(document, &self.languages)
            .map_err(|error| refused(&error.to_string()))?;
        let [page] = layout.pages.as_slice() else {
            return Err(refused("a PNG file holds only one page"));
        };
        if document.data.is_some() {
            return Err(refused("a PNG file holds no data beside its page"));
        }
        if layout.pictures().next().is_some() {
            return Err(refused("a PNG file holds no image of the user"));
        }
        if layout.has_windows() {
            return Err(refused("a PNG file holds no part of a plan"));
        }
        let picture = picture::draw(page, document.page, document.density)
            .map_err(|_missing| refused("a bundled font lacks a character"))?;
        let texts = [
            ("Title", layout.title.clone()),
            ("Description", alternatives(&layout.elements)),
        ];
        let language = document.language.as_deref().unwrap_or_default();
        encoded(&picture, texts, language).map_err(|error| refused(&error.to_string()))
    }
}

fn refused(reason: &str) -> ExportError {
    ExportError::NotRepresentable(reason.to_owned())
}

/// What stands for the figures, a line for each.
fn alternatives(elements: &[Element]) -> String {
    let texts = elements.iter().filter_map(|element| {
        let Role::Figure { alternative, .. } = &element.role else {
            return None;
        };
        Some(alternative.as_str())
    });
    texts.collect::<Vec<_>>().join("\n")
}

/// The bytes of the file, with `texts` under their keywords in `language`.
fn encoded(
    picture: &Picture,
    texts: [(&str, String); 2],
    language: &str,
) -> Result<Vec<u8>, EncodingError> {
    let mut file = Vec::new();
    let mut encoder = Encoder::new(&mut file, picture.width, picture.height);
    encoder.set_color(ColorType::Rgb);
    encoder.set_depth(BitDepth::Eight);
    encoder.set_source_srgb(SrgbRenderingIntent::RelativeColorimetric);
    encoder.set_pixel_dims(Some(PixelDimensions {
        xppu: picture.pixels_per_metre,
        yppu: picture.pixels_per_metre,
        unit: Unit::Meter,
    }));
    let mut writer = encoder.write_header()?;
    for (keyword, text) in texts {
        if text.is_empty() {
            continue;
        }
        let mut chunk = ITXtChunk::new(keyword, text);
        chunk.compressed = false;
        language.clone_into(&mut chunk.language_tag);
        writer.write_text_chunk(&chunk)?;
    }
    writer.write_image_data(&picture.pixels)?;
    writer.finish()?;
    Ok(file)
}
