// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! SVG with only the features of SVG 1.1 (04 §6.1).
//!
//! One unit is a millimetre on paper, so that a plan keeps its scale.

use std::fmt;
use std::fmt::Write as _;

use glam::DVec2;
use spwk_document::api::Document;
use spwk_document::api::Path;
use spwk_document::api::Segment;
use spwk_document_layout::api::FilledArea;
use spwk_document_layout::api::Layout;
use spwk_document_layout::api::Line;
use spwk_document_layout::api::Mark;
use spwk_document_layout::api::Owner;
use spwk_document_layout::api::Page;
use spwk_document_layout::api::Role;
use spwk_document_layout::api::TextRun;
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
use spwk_shared_kernel::api::Angle;
use spwk_shared_kernel::api::MessageId;
use spwk_theme::api::Colour;
use spwk_theme::api::PrintColour;
use spwk_theme::api::Typeface;
use spwk_theme::api::Weight;

use crate::setting;
use crate::xml::escaped;

/// Positions are written to a thousandth of a millimetre.
const STEPS_PER_MILLIMETRE: f64 = 1_000.0;

/// Writes plans of one page as SVG files.
#[derive(Clone, Debug)]
pub struct SvgExporter {
    languages: Languages,
}

impl SvgExporter {
    /// An exporter that sets documents in `languages`.
    #[must_use]
    pub const fn new(languages: Languages) -> Self {
        Self { languages }
    }
}

impl DocumentExporter for SvgExporter {
    fn descriptor(&self) -> DocumentExporterDescriptor {
        DocumentExporterDescriptor {
            component: ComponentDescriptor {
                id: ComponentId::new("export-svg"),
                name: MessageId::new("export-svg-name"),
                description: MessageId::new("export-svg-description"),
                extension_point: ExtensionPoint::Exporter,
                origin: Origin::BuiltIn,
            },
            file: FileType {
                name: MessageId::new("file-type-svg"),
                extension: "svg",
                media_type: "image/svg+xml",
            },
            pages: PageCount::One,
            graphics: Graphics::Vector,
            findings: FindingPolicy::Write,
            data: DataPolicy::Refuse,
        }
    }

    fn export(&self, document: &Document) -> Result<Vec<u8>, ExportError> {
        let layout = setting::set(document, &self.languages)?;
        let [page] = layout.pages.as_slice() else {
            let reason = "an SVG file holds only one page".to_owned();
            return Err(ExportError::NotRepresentable(reason));
        };
        if document.data.is_some() {
            let reason = "an SVG file holds no data beside its page".to_owned();
            return Err(ExportError::NotRepresentable(reason));
        }
        if layout.pictures().next().is_some() {
            let reason = "an SVG file holds no image of the user".to_owned();
            return Err(ExportError::NotRepresentable(reason));
        }
        if layout.has_windows() {
            let reason = "an SVG file holds no part of a plan".to_owned();
            return Err(ExportError::NotRepresentable(reason));
        }
        let mut file = String::new();
        write(&mut file, &layout, page, document.language.as_deref())
            .map_err(|error| ExportError::NotRepresentable(error.to_string()))?;
        Ok(file.into_bytes())
    }
}

fn write(out: &mut String, layout: &Layout, page: &Page, language: Option<&str>) -> fmt::Result {
    let DVec2 {
        x: width,
        y: height,
    } = layout.page_size.map(rounded);
    writeln!(out, r#"<?xml version="1.0" encoding="UTF-8"?>"#)?;
    write!(
        out,
        r#"<svg xmlns="http://www.w3.org/2000/svg" version="1.1" width="{width}mm" height="{height}mm" viewBox="0 0 {width} {height}""#
    )?;
    if let Some(language) = language {
        write!(out, r#" xml:lang="{}""#, escaped(language))?;
    }
    writeln!(out, ">\n<title>{}</title>", escaped(&layout.title))?;
    let paper = hex(PrintColour::Paper.colour());
    writeln!(
        out,
        r#"<rect width="{width}" height="{height}" fill="{paper}"/>"#
    )?;
    for items in page.items.chunk_by(|one, other| one.owner == other.owner) {
        let owner = items.first().map(|item| item.owner);
        writeln!(out, "<g>")?;
        if let Some(Owner::Element(element)) = owner
            && let Some(element) = layout.elements.get(element.index())
            && let Role::Figure { alternative, .. } = &element.role
        {
            writeln!(out, "<desc>{}</desc>", escaped(alternative))?;
        }
        for item in items {
            match &item.mark {
                Mark::Text(run) => write_text(out, run)?,
                Mark::Line(line) => write_line(out, line)?,
                Mark::Area(area) => write_area(out, area)?,
                Mark::Picture(_) => {}
            }
        }
        writeln!(out, "</g>")?;
    }
    writeln!(out, "</svg>")
}

fn write_text(out: &mut String, run: &TextRun) -> fmt::Result {
    let DVec2 { x, y } = run.at.map(rounded);
    let (face, weight) = run.style.font();
    let family = match face {
        Typeface::Sans => "Noto Sans, sans-serif",
        Typeface::Mono => "Noto Sans Mono, monospace",
    };
    let weight = match weight {
        Weight::Regular => 400,
        Weight::SemiBold => 600,
    };
    let size = rounded(run.size);
    let fill = hex(run.colour);
    let text = escaped(run.text.trim_end());
    write!(
        out,
        r#"<text x="{x}" y="{y}" font-family="{family}" font-weight="{weight}" font-size="{size}" fill="{fill}""#
    )?;
    if run.turn != Angle::ZERO {
        // SVG turns to the right.
        let turn = rounded(-run.turn.degrees());
        write!(out, r#" transform="rotate({turn} {x} {y})""#)?;
    }
    writeln!(out, ">{text}</text>")
}

fn write_line(out: &mut String, line: &Line) -> fmt::Result {
    let width = rounded(line.width);
    let stroke = hex(line.colour);
    write!(out, r#"<path d=""#)?;
    write_course(out, &line.path)?;
    write!(
        out,
        r#"" fill="none" stroke="{stroke}" stroke-width="{width}" stroke-linejoin="round""#
    )?;
    if let [first, rest @ ..] = line.pattern.dashes() {
        write!(out, r#" stroke-dasharray="{}"#, rounded(first * line.width))?;
        for share in rest {
            write!(out, ",{}", rounded(share * line.width))?;
        }
        write!(out, "\"")?;
    }
    writeln!(out, "/>")
}

fn write_area(out: &mut String, area: &FilledArea) -> fmt::Result {
    write!(out, r#"<path d=""#)?;
    write_course(out, &area.edge)?;
    writeln!(out, r#"Z" fill="{}"/>"#, hex(area.colour))
}

fn write_course(out: &mut String, path: &Path) -> fmt::Result {
    let DVec2 { x, y } = path.start.map(rounded);
    write!(out, "M{x} {y}")?;
    for segment in &path.segments {
        match segment {
            Segment::Line(end) => {
                let DVec2 { x, y } = end.map(rounded);
                write!(out, "L{x} {y}")?;
            }
            Segment::Cubic(controls) => {
                let [first, second, end] = controls.map(|point| point.map(rounded));
                write!(
                    out,
                    "C{} {} {} {} {} {}",
                    first.x, first.y, second.x, second.y, end.x, end.y
                )?;
            }
        }
    }
    Ok(())
}

fn rounded(millimetres: f64) -> f64 {
    (millimetres * STEPS_PER_MILLIMETRE).round() / STEPS_PER_MILLIMETRE
}

fn hex(colour: Colour) -> String {
    format!("#{:02x}{:02x}{:02x}", colour.red, colour.green, colour.blue)
}
