// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The test page written with krilla 0.8.2 in PDF 2.0 with its PDF/A-4 validator and tagging on.

use std::num::NonZeroU16;

use krilla::color::rgb;
use krilla::configure::{Archival, ConfigurationBuilder, PdfVersion};
use krilla::geom::{PathBuilder, Point};
use krilla::metadata::{DateTime, Metadata};
use krilla::page::PageSettings;
use krilla::paint::{Fill, Stroke};
use krilla::surface::Surface;
use krilla::tagging::{
    Artifact, ArtifactType, ContentTag, ListNumbering, Node, SpanTag, TableHeaderScope, Tag,
    TagGroup, TagTree,
};
use krilla::text::{Font, TextDirection};
use krilla::{Document, SerializeSettings};

use crate::sample::{self, Block};

/// Writes the test page and returns the PDF bytes.
///
/// # Errors
///
/// Returns krilla's message when the configuration or a validation check fails.
pub fn write() -> Result<Vec<u8>, String> {
    let configuration = ConfigurationBuilder::new()
        .with_version(PdfVersion::Pdf20)
        .with_archival_validator(Archival::A4)
        .finish()
        .map_err(|e| format!("{e:?}"))?;
    let settings = SerializeSettings { configuration, enable_tagging: true, ..Default::default() };
    let mut document = Document::new_with(settings);
    let font = Font::new(epaint_default_fonts::UBUNTU_LIGHT.into(), 0).ok_or("font not readable")?;
    let page_settings = PageSettings::from_wh(sample::PAGE_WIDTH, sample::PAGE_HEIGHT)
        .ok_or("page size invalid")?;

    let mut children: Vec<Node> = Vec::new();
    {
        let mut page = document.start_page_with(page_settings);
        let mut surface = page.surface();
        for block in sample::blocks() {
            children.push(draw_block(&mut surface, &font, &block).into());
        }
        surface.start_tagged(ContentTag::Artifact(Artifact::with_kind(ArtifactType::Footer)));
        text(&mut surface, &font, sample::MARGIN, sample::FOOTER_Y, sample::BODY_SIZE, sample::FOOTER);
        surface.end_tagged();
        surface.finish();
        page.finish();
    }

    let mut tree = TagTree::from(children);
    tree.lang = Some(sample::LANG.to_owned());
    document.set_tag_tree(tree);
    document.set_metadata(
        Metadata::new()
            .title(sample::TITLE.to_owned())
            .language(sample::LANG.to_owned())
            .creator("spwk-spike-pdf".to_owned())
            .creation_date(DateTime::new(2026).month(12).day(19).hour(12)),
    );
    document.finish().map_err(|e| format!("{e:?}"))
}

fn draw_block(surface: &mut Surface<'_>, font: &Font, block: &Block) -> TagGroup {
    let x = sample::MARGIN;
    match *block {
        Block::Heading { level, size, text: content, y } => {
            let level = NonZeroU16::new(level).unwrap_or(NonZeroU16::MIN);
            let mut group = TagGroup::new(Tag::Hn(level, Some(content.to_owned())));
            group.push(tagged_text(surface, font, x, y, size, content));
            group
        }
        Block::Paragraph { text: content, y } => {
            let mut group = TagGroup::new(Tag::P);
            group.push(tagged_text(surface, font, x, y, sample::BODY_SIZE, content));
            group
        }
        Block::List { items, y } => {
            let mut list = TagGroup::new(Tag::L(ListNumbering::Decimal));
            for (index, item) in items.iter().enumerate() {
                let line_y = y + sample::LINE_PITCH * index as f32;
                let mut label = TagGroup::new(Tag::Lbl);
                let number = format!("{}.", index + 1);
                label.push(tagged_text(surface, font, x, line_y, sample::BODY_SIZE, &number));
                let mut body = TagGroup::new(Tag::LBody);
                body.push(tagged_text(surface, font, x + 20.0, line_y, sample::BODY_SIZE, item));
                list.push(TagGroup::with_children(Tag::LI, vec![label.into(), body.into()]));
            }
            list
        }
        Block::Table { columns, header, rows, y } => {
            let mut table = TagGroup::new(Tag::Table);
            let mut head_row = TagGroup::new(Tag::TR);
            for (cell, column) in header.iter().zip(columns) {
                let mut th = TagGroup::new(Tag::TH(TableHeaderScope::Column));
                th.push(tagged_text(surface, font, *column, y, sample::BODY_SIZE, cell));
                head_row.push(th);
            }
            table.push(head_row);
            for (index, row) in rows.iter().enumerate() {
                let row_y = y + sample::LINE_PITCH * (index + 1) as f32;
                let mut tr = TagGroup::new(Tag::TR);
                for (cell, column) in row.iter().zip(columns) {
                    let mut td = TagGroup::new(Tag::TD);
                    td.push(tagged_text(surface, font, *column, row_y, sample::BODY_SIZE, cell));
                    tr.push(td);
                }
                table.push(tr);
            }
            surface.start_tagged(ContentTag::Artifact(Artifact::with_kind(ArtifactType::Other)));
            line(surface, x, y + 5.0, sample::PAGE_WIDTH - x, y + 5.0, sample::RULE_WIDTH);
            surface.end_tagged();
            table
        }
        Block::Figure { alt, width, height, y } => {
            let mut figure = TagGroup::new(Tag::Figure(Some(alt.to_owned())));
            let id = surface.start_tagged(ContentTag::Other);
            for (x1, y1, x2, y2) in sample::figure_tracks(width, height) {
                line(surface, x + x1, y + y1, x + x2, y + y2, sample::TRACK_WIDTH);
            }
            surface.end_tagged();
            figure.push(id);
            figure
        }
    }
}

fn tagged_text(
    surface: &mut Surface<'_>,
    font: &Font,
    x: f32,
    y: f32,
    size: f32,
    content: &str,
) -> Node {
    let id = surface.start_tagged(ContentTag::Span(SpanTag::empty()));
    text(surface, font, x, y, size, content);
    surface.end_tagged();
    id.into()
}

fn text(surface: &mut Surface<'_>, font: &Font, x: f32, y: f32, size: f32, content: &str) {
    surface.draw_text(Point::from_xy(x, y), font.clone(), size, content, false, TextDirection::Auto);
}

fn line(surface: &mut Surface<'_>, x1: f32, y1: f32, x2: f32, y2: f32, width: f32) {
    let mut builder = PathBuilder::new();
    builder.move_to(x1, y1);
    builder.line_to(x2, y2);
    let Some(path) = builder.finish() else { return };
    surface.set_fill(None);
    surface.set_stroke(Some(Stroke {
        paint: rgb::Color::new(0, 0, 0).into(),
        width,
        ..Default::default()
    }));
    surface.draw_path(&path);
    surface.set_stroke(None);
    surface.set_fill(Some(Fill::default()));
}
