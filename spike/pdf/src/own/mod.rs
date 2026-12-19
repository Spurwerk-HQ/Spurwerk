// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The test page written by a writer of our own on pdf-writer 0.16.0: PDF 2.0 claiming a
//! PDF/A-4 profile, PDF/UA-2 and WTPDF 1.0 at both levels in one file.

mod attachment;
mod font;
mod tags;
mod xmp;

use std::num::NonZeroU16;

use pdf_writer::types::{ArtifactSubtype, ArtifactType, OutputIntentSubtype, TabOrder};
use pdf_writer::{Content, Finish, Name, Pdf, Rect, Ref, Str, TextStr};

use crate::sample::{self, Block};
use font::{EmbeddedFont, FontRefs};
use tags::{Role, Tree};

/// The sRGB v4 profile of Compact-ICC-Profiles (CC0), as krilla 0.8.2 ships it.
const SRGB_ICC: &[u8] = include_bytes!("../../assets/sRGB-v4.icc");
/// The resource name of the font on the page.
const FONT_NAME: Name<'static> = Name(b"F1");
/// A fixed date keeps the file reproducible.
const DATE: &str = "2026-12-19T12:00:00Z";
/// A fixed file identifier (ISO 32000-2 §14.4) keeps the file reproducible.
const FILE_ID: &[u8; 16] = b"spwk-spike-pdf-1";

/// The PDF/A-4 profile a file claims (ISO 19005-4 §6.6.4).
#[derive(Clone, Copy)]
pub enum Profile {
    /// PDF/A-4 without embedded files.
    A4,
    /// PDF/A-4f with the table's data embedded as CSV.
    A4F,
    /// PDF/A-4e, claimed only: the file holds no 3D or rich media.
    A4E,
}

impl Profile {
    fn conformance(self) -> Option<&'static str> {
        match self {
            Self::A4 => None,
            Self::A4F => Some("F"),
            Self::A4E => Some("E"),
        }
    }
}

/// Writes the test page claiming `profile` and returns the PDF bytes.
///
/// # Errors
///
/// Returns a message when the font cannot be used.
pub fn write(profile: Profile) -> Result<Vec<u8>, String> {
    let mut next = Ref::new(1);
    let catalog = next.bump();
    let pages = next.bump();
    let page = next.bump();
    let contents = next.bump();
    let struct_root = next.bump();
    let metadata = next.bump();
    let icc = next.bump();
    let font_refs = FontRefs {
        type0: next.bump(),
        cid: next.bump(),
        descriptor: next.bump(),
        file: next.bump(),
        cmap: next.bump(),
    };

    let mut font = EmbeddedFont::new(epaint_default_fonts::UBUNTU_LIGHT)?;
    let mut tree = Tree::new();
    let mut content = Content::new();
    for block in sample::blocks() {
        draw_block(&mut content, &mut font, &mut tree, &block)?;
    }
    {
        let mut marked = content.begin_marked_content_with_properties(Name(b"Artifact"));
        marked.properties().artifact().kind(ArtifactType::Pagination).subtype(ArtifactSubtype::Footer);
    }
    draw_text(&mut content, &mut font, sample::MARGIN, sample::FOOTER_Y, sample::BODY_SIZE, sample::FOOTER)?;
    content.end_marked_content();
    let content = content.finish();

    let mut pdf = Pdf::new();
    pdf.set_version(2, 0);
    pdf.set_file_id((FILE_ID.to_vec(), FILE_ID.to_vec()));

    let attachment_refs = matches!(profile, Profile::A4F).then(|| attachment::Refs::new(&mut next));
    let xmp = xmp::packet(sample::TITLE, sample::LANG, DATE, profile.conformance());
    let mut catalog_writer = pdf.catalog(catalog);
    catalog_writer.pages(pages).lang(TextStr(sample::LANG)).metadata(metadata);
    catalog_writer.pair(Name(b"StructTreeRoot"), struct_root);
    catalog_writer.mark_info().marked(true);
    catalog_writer.viewer_preferences().display_doc_title(true);
    catalog_writer
        .output_intents()
        .push()
        .subtype(OutputIntentSubtype::PDFA)
        .output_condition_identifier(TextStr("sRGB"))
        .info(TextStr("sRGB IEC61966-2.1"))
        .dest_output_profile(icc);
    if let Some(refs) = &attachment_refs {
        attachment::link_from_catalog(&mut catalog_writer, refs);
    }
    catalog_writer.finish();

    pdf.pages(pages).kids([page]).count(1);
    let mut page_writer = pdf.page(page);
    page_writer
        .parent(pages)
        .media_box(Rect::new(0.0, 0.0, sample::PAGE_WIDTH, sample::PAGE_HEIGHT))
        .contents(contents)
        .struct_parents(0)
        .tab_order(TabOrder::StructureOrder);
    page_writer.resources().fonts().pair(FONT_NAME, font_refs.type0);
    page_writer.finish();
    pdf.stream(contents, &content);

    pdf.metadata(metadata, xmp.as_bytes());
    pdf.icc_profile(icc, SRGB_ICC).n(3);
    font.write(&mut pdf, &font_refs);
    if let Some(refs) = &attachment_refs {
        attachment::write(&mut pdf, refs);
    }
    tree.write(&mut pdf, &mut next, struct_root, page);
    Ok(pdf.finish())
}

fn draw_block(
    content: &mut Content,
    font: &mut EmbeddedFont<'_>,
    tree: &mut Tree,
    block: &Block,
) -> Result<(), String> {
    let x = sample::MARGIN;
    match *block {
        Block::Heading { level, size, text, y } => {
            let level = NonZeroU16::new(level).unwrap_or(NonZeroU16::MIN);
            let heading = tree.add(tags::ROOT, Role::Heading(level));
            tagged_text(content, font, tree, heading, x, y, size, text)?;
        }
        Block::Paragraph { text, y } => {
            let paragraph = tree.add(tags::ROOT, Role::P);
            tagged_text(content, font, tree, paragraph, x, y, sample::BODY_SIZE, text)?;
        }
        Block::List { items, y } => {
            let list = tree.add(tags::ROOT, Role::OrderedList);
            for (index, item) in items.iter().enumerate() {
                let line_y = y + sample::LINE_PITCH * index as f32;
                let entry = tree.add(list, Role::LI);
                let label = tree.add(entry, Role::Lbl);
                let number = format!("{}.", index + 1);
                tagged_text(content, font, tree, label, x, line_y, sample::BODY_SIZE, &number)?;
                let body = tree.add(entry, Role::LBody);
                tagged_text(content, font, tree, body, x + 20.0, line_y, sample::BODY_SIZE, item)?;
            }
        }
        Block::Table { columns, header, rows, y } => {
            let table = tree.add(tags::ROOT, Role::Table);
            let head_row = tree.add(table, Role::TR);
            for (cell, column) in header.iter().zip(columns) {
                let th = tree.add(head_row, Role::THColumn);
                tagged_text(content, font, tree, th, *column, y, sample::BODY_SIZE, cell)?;
            }
            for (index, row) in rows.iter().enumerate() {
                let row_y = y + sample::LINE_PITCH * (index + 1) as f32;
                let tr = tree.add(table, Role::TR);
                for (cell, column) in row.iter().zip(columns) {
                    let td = tree.add(tr, Role::TD);
                    tagged_text(content, font, tree, td, *column, row_y, sample::BODY_SIZE, cell)?;
                }
            }
            {
                let mut marked = content.begin_marked_content_with_properties(Name(b"Artifact"));
                marked.properties().artifact().kind(ArtifactType::Layout);
            }
            line(content, x, y + 5.0, sample::PAGE_WIDTH - x, y + 5.0, sample::RULE_WIDTH);
            content.end_marked_content();
        }
        Block::Figure { alt, width, height, y } => {
            let top = sample::PAGE_HEIGHT - y;
            let bbox = Rect::new(x, top - height, x + width, top);
            let figure = tree.add(tags::ROOT, Role::Figure { alt, bbox });
            let mcid = tree.mark(figure);
            content.begin_marked_content_with_properties(Name(b"Figure")).properties().identify(mcid);
            for (x1, y1, x2, y2) in sample::figure_tracks(width, height) {
                line(content, x + x1, y + y1, x + x2, y + y2, sample::TRACK_WIDTH);
            }
            content.end_marked_content();
        }
    }
    Ok(())
}

#[expect(clippy::too_many_arguments, reason = "throwaway spike code")]
fn tagged_text(
    content: &mut Content,
    font: &mut EmbeddedFont<'_>,
    tree: &mut Tree,
    element: usize,
    x: f32,
    y: f32,
    size: f32,
    text: &str,
) -> Result<(), String> {
    let mcid = tree.mark(element);
    content.begin_marked_content_with_properties(Name(b"Span")).properties().identify(mcid);
    draw_text(content, font, x, y, size, text)?;
    content.end_marked_content();
    Ok(())
}

/// Draws one line of text with its baseline at `y` from the top of the page.
fn draw_text(
    content: &mut Content,
    font: &mut EmbeddedFont<'_>,
    x: f32,
    y: f32,
    size: f32,
    text: &str,
) -> Result<(), String> {
    let codes = font.encode(text)?;
    content
        .begin_text()
        .set_font(FONT_NAME, size)
        .next_line(x, sample::PAGE_HEIGHT - y)
        .show(Str(&codes))
        .end_text();
    Ok(())
}

/// Strokes a line between two points given from the top of the page.
fn line(content: &mut Content, x1: f32, y1: f32, x2: f32, y2: f32, width: f32) {
    content
        .set_line_width(width)
        .move_to(x1, sample::PAGE_HEIGHT - y1)
        .line_to(x2, sample::PAGE_HEIGHT - y2)
        .stroke();
}
