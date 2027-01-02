// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! A list of parts from a file on paper, alone and beside what the layout needs (R-IO-7).

use spwk_catalogue::api::Catalogue;
use spwk_document::api::Argument;
use spwk_document::api::Block;
use spwk_document::api::Document;
use spwk_document::api::Table;
use spwk_document::api::TableColumn;
use spwk_document::api::Text;
use spwk_project::api::ListedParts;
use spwk_project::api::PartComparison;
use spwk_project::api::Project;
use spwk_shared_kernel::api::MessageId;

use crate::part_text::balance_text;
use crate::part_text::compared_name;
use crate::part_text::listed_name;
use crate::part_text::quantity_text;
use crate::request::DocumentRequest;

/// The parts of the list, whose file stands in the title so that nobody takes it for that of the
/// `project`.
#[must_use]
pub fn listed_parts(
    project: &Project,
    listed: &ListedParts,
    request: &DocumentRequest,
) -> Document {
    let columns = vec![
        TableColumn::Number(MessageId::new("parts-quantity").into()),
        TableColumn::Text(MessageId::new("parts-name").into()),
        TableColumn::Text(MessageId::new("parts-number").into()),
        TableColumn::Text(MessageId::new("parts-brand").into()),
    ];
    let rows = listed.parts.iter().map(|part| {
        vec![
            quantity_text(part.quantity),
            listed_name(part, &request.language),
            Text::Plain(part.number.clone()),
            Text::Plain(part.brand.clone()),
        ]
    });
    let table = Block::Table(Table::new(columns, rows.collect()));
    let kind = of_file(MessageId::new("print-listed-parts"), listed);
    request.document(project, kind, None, vec![table])
}

/// What the layout of `project` needs per article, what the list holds and the difference.
#[must_use]
pub fn parts_comparison(
    project: &Project,
    (catalogue, listed): (&Catalogue, &ListedParts),
    request: &DocumentRequest,
) -> Document {
    let needed = project.parts(catalogue, |_| true);
    let comparison = PartComparison::new(&needed, listed);
    let columns = vec![
        TableColumn::Text(MessageId::new("parts-name").into()),
        TableColumn::Text(MessageId::new("parts-number").into()),
        TableColumn::Text(MessageId::new("parts-brand").into()),
        TableColumn::Number(MessageId::new("parts-needed").into()),
        TableColumn::Number(MessageId::new("parts-held").into()),
        TableColumn::Text(MessageId::new("parts-balance").into()),
    ];
    let rows = comparison.parts.iter().map(|part| {
        let (brand, number) = part.article();
        vec![
            compared_name(part, &request.language),
            Text::Plain(number.to_owned()),
            Text::Plain(brand.to_owned()),
            quantity_text(part.needed),
            quantity_text(part.held),
            balance_text(part.balance()),
        ]
    });
    let table = Block::Table(Table::new(columns, rows.collect()));
    let left_out = uncompared(&comparison).map(Block::Paragraph);
    let blocks = [table].into_iter().chain(left_out).collect();
    let kind = of_file(MessageId::new("print-parts-comparison"), listed);
    request.document(project, kind, None, blocks)
}

/// Says how many parts of the layout have no number to compare, if there are any.
#[must_use]
pub fn uncompared(comparison: &PartComparison) -> Option<Text> {
    let count = comparison.without_number;
    let arguments = vec![("count", Argument::Count(count))];
    (count > 0).then(|| Text::Message(MessageId::new("comparison-gaps"), arguments))
}

fn of_file(kind: MessageId, listed: &ListedParts) -> Text {
    Text::Message(kind, vec![("file", Argument::Text(listed.file.clone()))])
}

#[cfg(test)]
mod tests {
    use spwk_project::api::Balance;
    use spwk_project::api::ListedPart;
    use spwk_shared_kernel::api::ArticleKey;
    use spwk_testkit::api::sample_project;

    use super::*;
    use crate::test_project;

    fn listed() -> ListedParts {
        let part = |number: &str, name: &str, quantity| ListedPart {
            brand: "Example".to_owned(),
            number: number.to_owned(),
            name: name.to_owned(),
            quantity,
            keys: vec![ArticleKey::new("Example", number)],
            article: None,
        };
        ListedParts {
            file: "own.csv".to_owned(),
            parts: vec![part("X7", "Station", Some(2)), part("G1", "", None)],
        }
    }

    fn plain(text: &str) -> Text {
        Text::Plain(text.to_owned())
    }

    fn table(document: &Document) -> &Table {
        let Some(Block::Table(table)) = document.blocks.first() else {
            panic!("no table: {:?}", document.blocks);
        };
        table
    }

    #[test]
    fn the_list_names_its_file_and_its_parts() {
        let project = sample_project();
        let document = listed_parts(&project, &listed(), &test_project::request());
        let file = vec![("file", Argument::Text("own.csv".to_owned()))];
        let kind = Text::Message(MessageId::new("print-listed-parts"), file);
        assert_eq!(document.kind, kind);
        let rows = [
            vec![
                quantity_text(Some(2)),
                plain("Station"),
                plain("X7"),
                plain("Example"),
            ],
            vec![
                MessageId::new("part-quantity-unknown").into(),
                Text::EMPTY,
                plain("G1"),
                plain("Example"),
            ],
        ];
        assert_eq!(table(&document).rows(), rows);
    }

    #[test]
    fn the_comparison_says_in_words_what_differs() {
        let project = sample_project();
        let source = (&Catalogue::default(), &listed());
        let document = parts_comparison(&project, source, &test_project::request());
        let rows = table(&document).rows();
        let first = rows.first().unwrap();
        assert_eq!(first.first(), Some(&plain("Example straight")));
        assert_eq!(first.get(1), Some(&plain("G1")));
        let unknown = Text::from(MessageId::new("part-quantity-unknown"));
        assert_eq!(first.get(5), Some(&unknown));
        let last = vec![
            plain("Station"),
            plain("X7"),
            plain("Example"),
            quantity_text(Some(0)),
            quantity_text(Some(2)),
            balance_text(Balance::Spare(2)),
        ];
        assert_eq!(rows.last(), Some(&last));
        let gaps = document.blocks.get(1);
        assert!(matches!(gaps, Some(Block::Paragraph(_))), "{gaps:?}");
    }
}
