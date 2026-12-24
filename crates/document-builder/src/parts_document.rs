// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The parts list on paper (R-BLD-1).

use spwk_document::api::Block;
use spwk_document::api::Document;
use spwk_document::api::Table;
use spwk_document::api::TableColumn;
use spwk_document::api::Text;
use spwk_project::api::ArticleUse;
use spwk_project::api::Part;
use spwk_project::api::Project;
use spwk_shared_kernel::api::MessageId;

use crate::part_text::part_name;
use crate::part_text::part_quantity;
use crate::request::DocumentRequest;

/// The parts that the layout of `project` needs.
#[must_use]
pub fn parts_list(project: &Project, request: &DocumentRequest) -> Document {
    let parts = project.parts();
    let block = if parts.is_empty() {
        Block::Paragraph(MessageId::new("parts-empty").into())
    } else {
        Block::Table(table(&parts, &request.language))
    };
    let kind = MessageId::new("print-parts-list").into();
    request.document(project, kind, None, vec![block])
}

fn table(parts: &[Part], language: &str) -> Table {
    let columns = vec![
        TableColumn::Number(MessageId::new("parts-quantity").into()),
        TableColumn::Text(MessageId::new("parts-name").into()),
        TableColumn::Text(MessageId::new("parts-number").into()),
        TableColumn::Text(MessageId::new("parts-brand").into()),
        TableColumn::Number(MessageId::new("parts-length").into()),
    ];
    let rows = parts.iter().map(|part| {
        let number = part.kind.article().and_then(ArticleUse::number);
        let plain = |text: Option<&String>| Text::Plain(text.cloned().unwrap_or_default());
        vec![
            part_quantity(part),
            part_name(&part.kind, language),
            plain(number.map(|number| &number.number)),
            plain(number.map(|number| &number.brand)),
            part.length.map_or(Text::EMPTY, Text::Length),
        ]
    });
    Table::new(columns, rows.collect())
}

#[cfg(test)]
mod tests {
    use spwk_shared_kernel::api::Length;

    use spwk_testkit::api::sample_project;

    use super::*;
    use crate::test_project;

    #[test]
    fn a_plan_without_track_needs_no_parts() {
        let document = parts_list(&Project::default(), &test_project::request());
        let expected = Block::Paragraph(MessageId::new("parts-empty").into());
        assert_eq!(document.blocks, [expected]);
    }

    #[test]
    fn every_part_has_its_row() {
        let project = sample_project();
        let document = parts_list(&project, &test_project::request());
        let [Block::Table(table)] = document.blocks.as_slice() else {
            panic!("no table: {:?}", document.blocks);
        };
        assert_eq!(table.rows().len(), project.parts().len());
        let first = table.rows().first().unwrap();
        let plain = |text: &str| Text::Plain(text.to_owned());
        assert_eq!(first.get(1), Some(&plain("Example straight")));
        assert_eq!(first.get(2), Some(&plain("G1")));
        let free = project.parts().into_iter().find_map(|part| part.length);
        let free = Text::Length(free.unwrap_or(Length::ZERO));
        assert!(table.rows().iter().any(|row| row.get(4) == Some(&free)));
    }
}
