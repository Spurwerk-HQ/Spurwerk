// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The interface of this crate.

pub use crate::document::Alternative;
pub use crate::document::Block;
pub use crate::document::DataFile;
pub use crate::document::Document;
pub use crate::document::Figure;
pub use crate::document::FigureContent;
pub use crate::document::List;
pub use crate::document::ListKind;
pub use crate::document::Section;
pub use crate::drawing::Anchor;
pub use crate::drawing::Area;
pub use crate::drawing::Cutout;
pub use crate::drawing::Drawing;
pub use crate::drawing::Ink;
pub use crate::drawing::LABEL_SIZE;
pub use crate::drawing::Label;
pub use crate::drawing::LineKind;
pub use crate::drawing::LineWeight;
pub use crate::drawing::Path;
pub use crate::drawing::Segment;
pub use crate::drawing::Shape;
pub use crate::drawing::Stroke;
pub use crate::export_check::ExportFinding;
pub use crate::legend::LegendEntry;
pub use crate::legend::LegendWidth;
pub use crate::page::Edition;
pub use crate::page::LEGEND_COLUMN;
pub use crate::page::LEGEND_ROW;
pub use crate::page::LEGEND_SAMPLE;
pub use crate::page::Orientation;
pub use crate::page::PageFormat;
pub use crate::page::Paper;
pub use crate::picture::Picture;
pub use crate::pixel_density::PixelDensity;
pub use crate::table::Table;
pub use crate::table::TableColumn;
pub use crate::text::Argument;
pub use crate::text::Date;
pub use crate::text::Text;
