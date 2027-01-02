// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The structure tree, all in the namespace of PDF 2.0 (ISO 32000-2 §14.8.6).

use std::num::NonZeroU16;

use pdf_writer::Finish as _;
use pdf_writer::Name;
use pdf_writer::Pdf;
use pdf_writer::Rect;
use pdf_writer::Ref;
use pdf_writer::TextStr;
use pdf_writer::types::ListNumbering;
use pdf_writer::types::StructRole2;
use pdf_writer::types::TableHeaderScope;
use pdf_writer::writers::StructElement;
use pdf_writer::writers::StructTreeRoot;
use spwk_document::api::ListKind;
use spwk_document_layout::api::ElementId;
use spwk_document_layout::api::Layout;
use spwk_document_layout::api::Role;

use super::PdfError;
use super::content::PageContent;
use super::points;

const NAMESPACE: &str = "http://iso.org/pdf2/ssn";

/// What lies in an element: other elements, or content on pages.
#[derive(Clone, Debug, Default)]
struct Children {
    elements: Vec<Ref>,
    /// The object of the page and the identifier of the content on it.
    contents: Vec<(Ref, i32)>,
}

/// Writes the elements of `layout` with what `pages` say about their content.
pub(super) fn write(
    pdf: &mut Pdf,
    next: &mut Ref,
    root: Ref,
    layout: &Layout,
    pages: &[PageContent],
    page_refs: &[Ref],
) -> Result<(), PdfError> {
    let namespace = next.bump();
    pdf.namespace(namespace).ns(TextStr(NAMESPACE));
    let refs: Vec<Ref> = layout.elements.iter().map(|_| next.bump()).collect();
    let reference = |element: ElementId| refs.get(element.index()).copied().unwrap_or(root);

    let mut children = vec![Children::default(); refs.len()];
    for (element, id) in layout.elements.iter().zip(&refs) {
        let parent = element
            .parent
            .and_then(|parent| children.get_mut(parent.index()));
        if let Some(parent) = parent {
            parent.elements.push(*id);
        }
    }
    for (page, id) in pages.iter().zip(page_refs) {
        for (owner, mark) in page.owners.iter().zip(0..) {
            if let Some(owner) = children.get_mut(owner.index()) {
                owner.contents.push((*id, mark));
            }
        }
    }

    let parents: Vec<Ref> = pages.iter().map(|_| next.bump()).collect();
    let count = i32::try_from(pages.len()).map_err(|_too_many| PdfError::TooLarge)?;
    let mut writer = pdf.indirect(root).start::<StructTreeRoot<'_>>();
    writer.children().item(reference(ElementId::ROOT));
    let mut tree = writer.parent_tree();
    let mut numbers = tree.nums();
    for (page, parents) in parents.iter().zip(0..) {
        numbers.insert(parents, *page);
    }
    numbers.finish();
    tree.finish();
    writer.pair(Name(b"ParentTreeNextKey"), count);
    writer.namespaces().item(namespace);
    writer.finish();
    for (page, id) in pages.iter().zip(&parents) {
        let owners = page.owners.iter().map(|owner| reference(*owner));
        pdf.indirect(*id).array().items(owners);
    }

    for ((element, id), children) in layout.elements.iter().zip(&refs).zip(&children) {
        let mut writer = pdf.struct_element(*id);
        writer.kind_2(kind(&element.role), namespace);
        writer.parent(element.parent.map_or(root, reference));
        if let Some((page, _)) = children.contents.first() {
            writer.page(*page);
        }
        write_attributes(&mut writer, &element.role, layout.page_size.y);
        let mut kids = writer.children();
        for child in &children.elements {
            kids.struct_element(*child);
        }
        for (page, mark) in &children.contents {
            kids.marked_content_ref()
                .page(*page)
                .marked_content_id(*mark);
        }
    }
    Ok(())
}

const fn kind(role: &Role) -> StructRole2 {
    match role {
        Role::Document => StructRole2::Document,
        Role::Heading(level) => StructRole2::Heading(match NonZeroU16::new(*level) {
            Some(level) => level,
            None => NonZeroU16::MIN,
        }),
        Role::Paragraph => StructRole2::P,
        Role::List(_) => StructRole2::L,
        Role::ListItem => StructRole2::LI,
        Role::ListLabel => StructRole2::Lbl,
        Role::ListBody => StructRole2::LBody,
        Role::Table => StructRole2::Table,
        Role::TableRow => StructRole2::TR,
        Role::TableHeading => StructRole2::TH,
        Role::TableCell => StructRole2::TD,
        Role::Figure { .. } => StructRole2::Figure,
    }
}

/// Writes what the type of an element does not say by itself.
fn write_attributes(writer: &mut StructElement<'_>, role: &Role, page_height: f64) {
    match role {
        Role::List(kind) => {
            let numbering = match kind {
                ListKind::Numbered => ListNumbering::Ordered,
                ListKind::Marked => ListNumbering::Unordered,
            };
            writer.attributes().push().list().list_numbering(numbering);
        }
        Role::TableHeading => {
            writer
                .attributes()
                .push()
                .table()
                .scope(TableHeaderScope::Column);
        }
        Role::Figure {
            alternative,
            at,
            size,
        } => {
            writer.alt(TextStr(alternative));
            let end = *at + *size;
            let [left, right] = [at.x, end.x].map(points);
            let [bottom, top] = [end.y, at.y].map(|y| points(page_height - y));
            let area = Rect::new(left, bottom, right, top);
            writer.attributes().push().layout().bbox(area);
        }
        Role::Document
        | Role::Heading(_)
        | Role::Paragraph
        | Role::ListItem
        | Role::ListLabel
        | Role::ListBody
        | Role::Table
        | Role::TableRow
        | Role::TableCell => {}
    }
}
