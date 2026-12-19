// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The structure tree: every element in the PDF 2.0 namespace, marked content by MCID.

use std::num::NonZeroU16;

use pdf_writer::types::{ListNumbering, StructRole2, TableHeaderScope};
use pdf_writer::writers::StructTreeRoot;
use pdf_writer::{Finish, Pdf, Rect, Ref, TextStr};

/// The namespace name of the PDF 2.0 standard structure types (ISO 32000-2 §14.8.6).
const PDF2_NAMESPACE: &str = "http://iso.org/pdf2/ssn";

/// The role of a structure element with the attributes it carries.
pub enum Role {
    Document,
    Heading(NonZeroU16),
    P,
    /// A list; PDF 2.0's `Ordered` numbering (ISO 32000-2 Table 383).
    OrderedList,
    LI,
    Lbl,
    LBody,
    Table,
    TR,
    /// A header cell with `Scope Column`.
    THColumn,
    TD,
    /// A figure with its alternative text and bounding box in PDF coordinates.
    Figure { alt: &'static str, bbox: Rect },
}

enum Kid {
    Element(usize),
    Mcid(i32),
}

struct Element {
    role: Role,
    parent: Option<usize>,
    kids: Vec<Kid>,
}

/// A structure tree for one page, built in reading order.
pub struct Tree {
    elements: Vec<Element>,
    mcid_owners: Vec<usize>,
}

/// The index of the root `Document` element.
pub const ROOT: usize = 0;

impl Tree {
    /// Starts a tree with its `Document` root.
    pub fn new() -> Self {
        let root = Element { role: Role::Document, parent: None, kids: Vec::new() };
        Self { elements: vec![root], mcid_owners: Vec::new() }
    }

    /// Adds an element as the last child of `parent` and returns its index.
    pub fn add(&mut self, parent: usize, role: Role) -> usize {
        let index = self.elements.len();
        self.elements.push(Element { role, parent: Some(parent), kids: Vec::new() });
        if let Some(element) = self.elements.get_mut(parent) {
            element.kids.push(Kid::Element(index));
        }
        index
    }

    /// Gives `element` the next marked-content ID as its last child and returns the ID.
    pub fn mark(&mut self, element: usize) -> i32 {
        let mcid = i32::try_from(self.mcid_owners.len()).unwrap_or(i32::MAX);
        self.mcid_owners.push(element);
        if let Some(owner) = self.elements.get_mut(element) {
            owner.kids.push(Kid::Mcid(mcid));
        }
        mcid
    }

    /// Writes the namespace, the root, every element and the parent tree; `next` hands out
    /// object numbers. The page's `StructParents` key is 0.
    pub fn write(&self, pdf: &mut Pdf, next: &mut Ref, root_ref: Ref, page: Ref) {
        let namespace = next.bump();
        let parent_tree = next.bump();
        let refs: Vec<Ref> = self.elements.iter().map(|_| next.bump()).collect();

        pdf.namespace(namespace).ns(TextStr(PDF2_NAMESPACE));

        let mut root = pdf.indirect(root_ref).start::<StructTreeRoot>();
        root.children().item(refs[ROOT]);
        root.parent_tree().nums().insert(0, parent_tree);
        root.pair(pdf_writer::Name(b"ParentTreeNextKey"), 1);
        root.namespaces().item(namespace);
        root.finish();

        for (index, element) in self.elements.iter().enumerate() {
            let mut writer = pdf.struct_element(refs[index]);
            writer.kind_2(role_2(&element.role), namespace);
            writer.parent(element.parent.map_or(root_ref, |p| refs[p]));
            writer.page(page);
            match element.role {
                Role::OrderedList => {
                    writer.attributes().push().list().list_numbering(ListNumbering::Ordered);
                }
                Role::THColumn => {
                    writer.attributes().push().table().scope(TableHeaderScope::Column);
                }
                Role::Figure { alt, bbox } => {
                    writer.alt(TextStr(alt));
                    writer.attributes().push().layout().bbox(bbox);
                }
                _ => {}
            }
            let mut kids = writer.children();
            for kid in &element.kids {
                match kid {
                    Kid::Element(child) => {
                        kids.struct_element(refs[*child]);
                    }
                    Kid::Mcid(mcid) => {
                        kids.marked_content_id(*mcid);
                    }
                }
            }
        }

        pdf.indirect(parent_tree)
            .array()
            .items(self.mcid_owners.iter().map(|owner| refs[*owner]));
    }
}

fn role_2(role: &Role) -> StructRole2 {
    match role {
        Role::Document => StructRole2::Document,
        Role::Heading(level) => StructRole2::Heading(*level),
        Role::P => StructRole2::P,
        Role::OrderedList => StructRole2::L,
        Role::LI => StructRole2::LI,
        Role::Lbl => StructRole2::Lbl,
        Role::LBody => StructRole2::LBody,
        Role::Table => StructRole2::Table,
        Role::TR => StructRole2::TR,
        Role::THColumn => StructRole2::TH,
        Role::TD => StructRole2::TD,
        Role::Figure { .. } => StructRole2::Figure,
    }
}
