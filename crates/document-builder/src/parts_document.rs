// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The parts list on paper (R-BLD-1).

use spwk_catalogue::api::Catalogue;
use spwk_document::api::Block;
use spwk_document::api::Document;
use spwk_document::api::Table;
use spwk_document::api::TableColumn;
use spwk_document::api::Text;
use spwk_prices::api::PriceList;
use spwk_project::api::Part;
use spwk_project::api::Project;
use spwk_shared_kernel::api::MessageId;

use crate::part_costs::PartCosts;
use crate::part_text::part_name;
use crate::part_text::part_number;
use crate::part_text::part_quantity;
use crate::request::DocumentRequest;

/// The parts that the layout of `project` needs, with joiners as the `catalogue` knows them, and
/// what they cost if any of them has one of the `prices`.
#[must_use]
pub fn parts_list(
    project: &Project,
    (catalogue, prices): (&Catalogue, &PriceList),
    request: &DocumentRequest,
) -> Document {
    let parts = project.parts(catalogue, |_| true);
    let costs = PartCosts::of(&parts, prices);
    let list = if parts.is_empty() {
        Block::Paragraph(MessageId::new("parts-empty").into())
    } else {
        Block::Table(table(&parts, &costs, &request.language))
    };
    let sums = costs.sums().into_iter().map(Block::Paragraph);
    let blocks = [list].into_iter().chain(sums).collect();
    let kind = MessageId::new("print-parts-list").into();
    request.document(project, kind, None, blocks)
}

fn table(parts: &[Part], costs: &PartCosts, language: &str) -> Table {
    let mut columns = vec![
        TableColumn::Number(MessageId::new("parts-quantity").into()),
        TableColumn::Text(MessageId::new("parts-name").into()),
        TableColumn::Text(MessageId::new("parts-number").into()),
        TableColumn::Text(MessageId::new("parts-brand").into()),
        TableColumn::Number(MessageId::new("parts-length").into()),
    ];
    if costs.has_any() {
        columns.push(TableColumn::Number(MessageId::new("parts-price").into()));
        columns.push(TableColumn::Number(MessageId::new("parts-cost").into()));
    }
    let rows = parts.iter().enumerate().map(|(place, part)| {
        let brand = part.kind.brand().unwrap_or_default();
        let mut row = vec![
            part_quantity(part),
            part_name(&part.kind, language),
            part_number(&part.kind),
            Text::Plain(brand.to_owned()),
            part.length.map_or(Text::EMPTY, Text::Length),
        ];
        if costs.has_any() {
            row.push(costs.unit_price(place, part));
            row.push(costs.total_price(place, part));
        }
        row
    });
    let rows = rows.collect();
    Table::new(columns, rows)
}
#[cfg(test)]
mod tests {
    use spwk_document::api::Argument;
    use spwk_prices::api::Amount;
    use spwk_prices::api::Price;
    use spwk_prices::api::PriceEntry;
    use spwk_shared_kernel::api::Length;
    use spwk_testkit::api::sample_project;

    use super::*;
    use crate::test_project;

    #[test]
    fn a_plan_without_track_needs_no_parts() {
        let document = parts_list(
            &Project::default(),
            (&Catalogue::default(), &PriceList::default()),
            &test_project::request(),
        );
        let expected = Block::Paragraph(MessageId::new("parts-empty").into());
        assert_eq!(document.blocks, [expected]);
    }

    #[test]
    fn every_part_has_its_row() {
        let project = sample_project();
        let catalogue = Catalogue::default();
        let parts = project.parts(&catalogue, |_| true);
        let document = parts_list(
            &project,
            (&catalogue, &PriceList::default()),
            &test_project::request(),
        );
        let [Block::Table(table)] = document.blocks.as_slice() else {
            panic!("no table: {:?}", document.blocks);
        };
        assert_eq!(table.rows().len(), parts.len());
        let first = table.rows().first().unwrap();
        let plain = |text: &str| Text::Plain(text.to_owned());
        assert_eq!(first.get(1), Some(&plain("Example straight")));
        assert_eq!(first.get(2), Some(&plain("G1")));
        let free = parts.into_iter().find_map(|part| part.length);
        let free = Text::Length(free.unwrap_or(Length::ZERO));
        assert!(table.rows().iter().any(|row| row.get(4) == Some(&free)));
    }

    #[test]
    fn prices_add_columns_and_the_sum_tells_what_it_leaves_out() {
        let project = sample_project();
        let catalogue = Catalogue::default();
        let price = |amount: &str| Price {
            amount: Amount::from_decimal(amount).unwrap(),
            currency: "EUR".parse().unwrap(),
        };
        let entry = PriceEntry::new("Example", "G1", price("2.5")).unwrap();
        let prices = PriceList::default().with([entry]).unwrap();
        let document = parts_list(&project, (&catalogue, &prices), &test_project::request());
        let [
            Block::Table(table),
            Block::Paragraph(sum),
            Block::Paragraph(gaps),
        ] = document.blocks.as_slice()
        else {
            panic!("not a table with two lines below: {:?}", document.blocks);
        };
        let quantity = project
            .parts(&catalogue, |_| true)
            .first()
            .unwrap()
            .quantity;
        let cost = price("2.5").times(quantity.unwrap());
        let first = table.rows().first().unwrap();
        assert_eq!(first.get(5), Some(&Text::Price(price("2.5"))));
        assert_eq!(first.get(6), Some(&Text::Price(cost)));
        let second = table.rows().get(1).unwrap();
        assert_eq!(second.get(6), Some(&Text::EMPTY));
        let argument = vec![("price", Argument::Price(cost))];
        let expected = Text::Message(MessageId::new("parts-sum"), argument);
        assert_eq!(*sum, expected);
        let count = vec![("count", Argument::Count(table.rows().len() - 1))];
        let expected = Text::Message(MessageId::new("parts-sum-gaps"), count);
        assert_eq!(*gaps, expected);
    }
}
