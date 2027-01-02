// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! PDF 2.0 that conforms to PDF/A-4, PDF/UA-2 and both levels of WTPDF 1.0.

mod content;
mod data_file;
mod font;
mod icc_profile;
mod image;
mod metadata;
mod structure;

use pdf_writer::Filter;
use pdf_writer::Finish as _;
use pdf_writer::Name;
use pdf_writer::Pdf;
use pdf_writer::Rect;
use pdf_writer::Ref;
use pdf_writer::Str;
use pdf_writer::TextStr;
use pdf_writer::types::OutputIntentSubtype;
use pdf_writer::types::TabOrder;
use spwk_document::api::DataFile;
use spwk_document::api::Document;
use spwk_document_layout::api::Layout;
use spwk_l10n::api::Languages;
use spwk_l10n::api::Translator;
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

use self::content::PageContent;
use self::content::Resources;
use self::data_file::Embedded;
use self::metadata::Metadata;
use self::metadata::Profile;
use crate::setting;

/// The sRGB v4 profile of Compact-ICC-Profiles.
const SRGB_PROFILE: &[u8] = include_bytes!("../assets/sRGB-v4.icc");
const SRGB_COMPONENTS: i32 = 3;

const POINTS_PER_MILLIMETRE: f64 = 72.0 / 25.4;
/// Positions are written to a thousandth of a point.
const STEPS_PER_POINT: f64 = 1_000.0;

/// Between the speed and the size of zlib's levels 0 to 9.
const COMPRESSION: u8 = 6;

/// Writes documents as accessible PDF files.
#[derive(Clone, Debug)]
pub struct PdfExporter {
    languages: Languages,
}

/// Why a layout does not become a PDF.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
enum PdfError {
    #[error("a bundled font cannot be embedded")]
    Font,
    #[error("the document is too large for a PDF")]
    TooLarge,
    #[error("an image is damaged")]
    Image,
}

impl PdfExporter {
    /// An exporter that sets documents in `languages`.
    #[must_use]
    pub const fn new(languages: Languages) -> Self {
        Self { languages }
    }

    /// The data of `document` with their description in its language.
    fn data<'a>(
        &self,
        document: &'a Document,
    ) -> Result<Option<(&'a DataFile, String)>, ExportError> {
        let Some(data) = &document.data else {
            return Ok(None);
        };
        let language = document.language.as_deref().unwrap_or_default();
        let translator = Translator::new(&self.languages, language)
            .map_err(|error| ExportError::NotRepresentable(error.to_string()))?;
        Ok(Some((data, translator.text(data.description).into_owned())))
    }
}

/// Everything that a file holds.
struct Contents<'a> {
    layout: &'a Layout,
    metadata: Metadata<'a>,
    data: Option<(&'a DataFile, String)>,
}

impl DocumentExporter for PdfExporter {
    fn descriptor(&self) -> DocumentExporterDescriptor {
        DocumentExporterDescriptor {
            component: ComponentDescriptor {
                id: ComponentId::new("export-pdf"),
                name: MessageId::new("export-pdf-name"),
                description: MessageId::new("export-pdf-description"),
                extension_point: ExtensionPoint::Exporter,
                origin: Origin::BuiltIn,
            },
            file: FileType {
                name: MessageId::new("file-type-pdf"),
                extension: "pdf",
                media_type: "application/pdf",
            },
            pages: PageCount::Any,
            graphics: Graphics::Vector,
            findings: FindingPolicy::Refuse,
            data: DataPolicy::Embed,
        }
    }

    fn export(&self, document: &Document) -> Result<Vec<u8>, ExportError> {
        let findings = document.check();
        if !findings.is_empty() {
            return Err(ExportError::OpenFindings(findings));
        }
        let layout = setting::set(document, &self.languages)?;
        let metadata = Metadata {
            title: &layout.title,
            language: document.language.as_deref().unwrap_or_default(),
            date: document.date,
            profile: match document.data {
                Some(_) => Profile::WithFiles,
                None => Profile::Plain,
            },
        };
        let file = Contents {
            layout: &layout,
            metadata,
            data: self.data(document)?,
        };
        write(&file).map_err(|error| ExportError::NotRepresentable(error.to_string()))
    }
}

fn write(file: &Contents<'_>) -> Result<Vec<u8>, PdfError> {
    let Contents {
        layout,
        metadata,
        data,
    } = file;
    let mut resources = Resources::default();
    let pages = layout.pages.iter();
    let pages = pages.map(|page| content::draw(page, layout.page_size.y, &mut resources));
    let pages = pages.collect::<Result<Vec<PageContent>, _>>()?;
    let packet = metadata::packet(*metadata);

    let mut next = Ref::new(1);
    let mut pdf = Pdf::new();
    pdf.set_version(2, 0);
    let contents = pages.iter().map(|page| page.operators.as_slice());
    let images = resources.images.hashes();
    let images = images.iter().map(String::as_bytes);
    let parts = std::iter::once(packet.as_bytes())
        .chain(contents)
        .chain(images)
        .chain(data.iter().map(|(data, _)| data.content.as_slice()));
    let id = fingerprint(parts).to_vec();
    pdf.set_file_id((id.clone(), id));

    let objects = Objects {
        page_tree: next.bump(),
        structure: next.bump(),
        metadata: next.bump(),
        profile: next.bump(),
    };
    let catalogue = next.bump();
    let embedded = match data {
        Some((data, description)) => {
            let changed = metadata.date;
            Some(data_file::write(
                &mut pdf,
                &mut next,
                data,
                description,
                changed,
            )?)
        }
        None => None,
    };
    write_catalogue(&mut pdf, catalogue, &objects, metadata.language, embedded);
    pdf.metadata(objects.metadata, packet.as_bytes());
    let profile = compressed(SRGB_PROFILE)?;
    pdf.icc_profile(objects.profile, &profile)
        .n(SRGB_COMPONENTS)
        .filter(Filter::FlateDecode);

    let fonts = resources.fonts.write(&mut pdf, &mut next)?;
    let images = resources.images.write(&mut pdf, &mut next)?;
    let size = Rect::new(
        0.0,
        0.0,
        points(layout.page_size.x),
        points(layout.page_size.y),
    );
    let page_refs: Vec<Ref> = pages.iter().map(|_| next.bump()).collect();
    let count = i32::try_from(pages.len()).map_err(|_too_many| PdfError::TooLarge)?;
    let mut tree = pdf.pages(objects.page_tree);
    tree.kids(page_refs.iter().copied()).count(count);
    tree.finish();
    for ((page, id), key) in pages.iter().zip(&page_refs).zip(0..) {
        let operators = next.bump();
        let mut writer = pdf.page(*id);
        writer
            .parent(objects.page_tree)
            .media_box(size)
            .contents(operators)
            .struct_parents(key)
            .tab_order(TabOrder::StructureOrder);
        let mut resources = writer.resources();
        let mut names = resources.fonts();
        for (font, id) in fonts.iter().enumerate() {
            names.pair(Name(font::resource_name(font).as_bytes()), *id);
        }
        names.finish();
        let mut names = resources.x_objects();
        for (image, id) in images.iter().enumerate() {
            names.pair(Name(image::resource_name(image).as_bytes()), *id);
        }
        names.finish();
        resources.finish();
        writer.finish();
        pdf.stream(operators, &compressed(&page.operators)?)
            .filter(Filter::FlateDecode);
    }
    structure::write(
        &mut pdf,
        &mut next,
        objects.structure,
        layout,
        &pages,
        &page_refs,
    )?;
    Ok(pdf.finish())
}

/// The objects that the catalogue names.
struct Objects {
    page_tree: Ref,
    structure: Ref,
    metadata: Ref,
    profile: Ref,
}

fn write_catalogue(
    pdf: &mut Pdf,
    id: Ref,
    objects: &Objects,
    language: &str,
    embedded: Option<Embedded<'_>>,
) {
    let mut catalogue = pdf.catalog(id);
    catalogue
        .pages(objects.page_tree)
        .lang(TextStr(language))
        .metadata(objects.metadata)
        .pair(Name(b"StructTreeRoot"), objects.structure);
    if let Some(file) = embedded {
        let mut names = catalogue.names();
        names
            .embedded_files()
            .names()
            .insert(Str(file.name.as_bytes()), file.specification);
        names.finish();
        let mut files = catalogue.insert(Name(b"AF")).array();
        files.item(file.specification);
    }
    catalogue.mark_info().marked(true);
    catalogue.viewer_preferences().display_doc_title(true);
    catalogue
        .output_intents()
        .push()
        .subtype(OutputIntentSubtype::PDFA)
        .output_condition_identifier(TextStr("sRGB"))
        .info(TextStr("sRGB IEC61966-2.1"))
        .dest_output_profile(objects.profile);
}

/// `data` for a stream with the filter `FlateDecode`, no longer than a stream can be.
fn compressed(data: &[u8]) -> Result<Vec<u8>, PdfError> {
    let compressed = miniz_oxide::deflate::compress_to_vec_zlib(data, COMPRESSION);
    match i32::try_from(compressed.len()) {
        Ok(_) => Ok(compressed),
        Err(_too_long) => Err(PdfError::TooLarge),
    }
}

/// A length on paper in the unit of PDF.
fn points(millimetres: f64) -> f32 {
    let steps = (millimetres * POINTS_PER_MILLIMETRE * STEPS_PER_POINT).round();
    #[expect(
        clippy::cast_possible_truncation,
        reason = "a position on a page needs no more digits"
    )]
    let points = (steps / STEPS_PER_POINT) as f32;
    points
}

/// The 128-bit FNV-1a hash of `parts`, which names a file by its content (ISO 32000-2 §14.4).
fn fingerprint<'a>(parts: impl Iterator<Item = &'a [u8]>) -> [u8; 16] {
    const OFFSET: u128 = 0x6c62_272e_07bb_0142_62b8_2175_6295_c58d;
    const PRIME: u128 = 0x0000_0000_0100_0000_0000_0000_0000_013b;
    let hash = parts.flatten().fold(OFFSET, |hash, byte| {
        (hash ^ u128::from(*byte)).wrapping_mul(PRIME)
    });
    hash.to_be_bytes()
}
