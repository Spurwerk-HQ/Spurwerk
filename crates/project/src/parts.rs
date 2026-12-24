// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The parts that a layout needs (R-BLD-1).

use std::collections::BTreeMap;

use spwk_catalogue::api::ArticleId;
use spwk_catalogue::api::ArticleNumber;
use spwk_catalogue::api::Measures;
use spwk_shared_kernel::api::Length;
use spwk_track::api::Piece;
use spwk_track::api::Source;

use crate::article_use::ArticleUse;
use crate::project::Project;

/// How many rails a joint joins.
const RAILS: usize = 2;

const MICROMETRES_PER_MILLIMETRE: f64 = 1000.0;

/// What a part is.
#[derive(Clone, Debug, PartialEq)]
pub enum PartKind {
    /// Track that is laid as it is sold, or as parts cut from it.
    Article(ArticleUse),
    /// Track that is bent and cut on the layout.
    Flex(ArticleUse),
    /// Track that no article is chosen for.
    FreeTrack,
    /// A joiner that connects two rails.
    RailJoiner,
    /// A joiner that keeps two rails apart electrically.
    InsulatedRailJoiner,
}

impl PartKind {
    /// The article, if the part is one.
    #[must_use]
    pub const fn article(&self) -> Option<&ArticleUse> {
        match self {
            Self::Article(article) | Self::Flex(article) => Some(article),
            Self::FreeTrack | Self::RailJoiner | Self::InsulatedRailJoiner => None,
        }
    }
}

/// One line of a parts list.
#[derive(Clone, Debug, PartialEq)]
pub struct Part {
    /// What it is.
    pub kind: PartKind,
    /// How many the layout needs, or `None` if that cannot be told.
    pub quantity: Option<usize>,
    /// How much track is laid of it, for track that is cut to length.
    pub length: Option<Length>,
}

/// The pieces of one article.
#[derive(Debug, Default)]
struct Laid<'a> {
    whole: usize,
    flex: Vec<&'a Piece>,
    cut: Vec<&'a Piece>,
}

impl Project {
    /// The parts that the layout needs on all its layers: the articles by brand and number, track
    /// without an article, and the joiners of all joints.
    #[must_use]
    pub fn parts(&self) -> Vec<Part> {
        let mut by_article: BTreeMap<ArticleId, Laid<'_>> = BTreeMap::new();
        let mut free = Vec::new();
        for piece in self.track().pieces() {
            let Some(article) = piece.source.article() else {
                free.push(piece.as_ref());
                continue;
            };
            let laid = by_article.entry(article).or_default();
            match piece.source {
                Source::Flex(_) => laid.flex.push(piece),
                Source::Cut(_) => laid.cut.push(piece),
                Source::Article(_) | Source::Free => laid.whole += 1,
            }
        }
        let articles = by_article.into_iter();
        let articles = articles.map(|(id, laid)| {
            let article = self.article(id).cloned();
            article_part(article.unwrap_or(ArticleUse::Lost(id)), &laid)
        });
        let mut parts: Vec<_> = articles.collect();
        parts.sort_by(|one, other| sort_key(one).cmp(&sort_key(other)));
        parts.extend((!free.is_empty()).then(|| Part {
            kind: PartKind::FreeTrack,
            quantity: None,
            length: total_length(&free),
        }));
        parts.extend(self.joiners());
        parts
    }

    fn joiners(&self) -> impl Iterator<Item = Part> {
        let (mut conducting, mut insulated) = (0, 0);
        for connection in self.track().connections() {
            let insulation = connection.insulation();
            let interrupted = [insulation.interrupts_left(), insulation.interrupts_right()];
            let interrupted = interrupted.into_iter().filter(|rail| *rail).count();
            insulated += interrupted;
            conducting += RAILS - interrupted;
        }
        let part = |(kind, quantity)| Part {
            kind,
            quantity: Some(quantity),
            length: None,
        };
        [
            (PartKind::RailJoiner, conducting),
            (PartKind::InsulatedRailJoiner, insulated),
        ]
        .into_iter()
        .filter(|(_, quantity)| *quantity > 0)
        .map(part)
    }
}

fn article_part(article: ArticleUse, laid: &Laid<'_>) -> Part {
    let sold = sold_length(&article);
    if laid.flex.is_empty() {
        let quantity = pieces_to_buy(&laid.cut, sold).map(|cut| laid.whole + cut);
        return Part {
            kind: PartKind::Article(article),
            quantity,
            length: None,
        };
    }
    let length = total_length(&laid.flex);
    let quantity = pieces_to_buy(&laid.flex, sold);
    Part {
        kind: PartKind::Flex(article),
        quantity,
        length,
    }
}

/// How many pieces of the length `sold` the `cuts` are made of, or `None` if that cannot be told.
fn pieces_to_buy(cuts: &[&Piece], sold: Option<Length>) -> Option<usize> {
    if cuts.is_empty() {
        return Some(0);
    }
    total_length(cuts)?;
    stock_count(cuts.iter().map(|piece| piece.length()), sold?)
}

/// The length of all `pieces`, or `None` if the shape of one is missing.
fn total_length(pieces: &[&Piece]) -> Option<Length> {
    let is_known = pieces.iter().all(|piece| piece.geometry.is_some());
    is_known.then(|| pieces.iter().map(|piece| piece.length()).sum())
}

fn sold_length(article: &ArticleUse) -> Option<Length> {
    let ArticleUse::Embedded(article) = article else {
        return None;
    };
    match &article.track.measures {
        Measures::Flex { length } => length.known().copied(),
        Measures::Straight { .. } | _ => Some(article.track.geometry.length()),
    }
}

/// How many pieces of the length `sold` the `cuts` are made of.
///
/// The longest cuts come first, and each is made from the shortest rest that it fits. That is close
/// to the fewest pieces, though not always the fewest.
fn stock_count(cuts: impl Iterator<Item = Length>, sold: Length) -> Option<usize> {
    let sold = micrometres(sold);
    if sold == 0 {
        return None;
    }
    let mut cuts: Vec<_> = cuts.map(micrometres).collect();
    cuts.sort_unstable_by(|one, other| other.cmp(one));
    let mut rests: BTreeMap<u64, usize> = BTreeMap::new();
    let mut count = 0;
    for cut in cuts {
        count += usize::try_from(cut / sold).ok()?;
        let cut = cut % sold;
        if cut == 0 {
            continue;
        }
        let rest = rests.range(cut..).next().map(|(rest, _)| *rest);
        let rest = if let Some(rest) = rest {
            take(&mut rests, rest);
            rest
        } else {
            count += 1;
            sold
        };
        *rests.entry(rest - cut).or_default() += 1;
    }
    Some(count)
}

/// Takes one rest of the length `rest` away.
fn take(rests: &mut BTreeMap<u64, usize>, rest: u64) {
    if let Some(number) = rests.get_mut(&rest) {
        *number -= 1;
        if *number == 0 {
            rests.remove(&rest);
        }
    }
}

/// `length` in whole micrometres, which add up without errors.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a cast of a float ends at the limits of the integer"
)]
fn micrometres(length: Length) -> u64 {
    (length.millimetres() * MICROMETRES_PER_MILLIMETRE).round() as u64
}

/// Sorts articles by brand and number, those without a number last.
fn sort_key(part: &Part) -> (bool, Option<(&str, &str)>, Option<ArticleId>) {
    let article = part.kind.article();
    let number = article.and_then(ArticleUse::number);
    let number =
        number.map(|ArticleNumber { brand, number, .. }| (brand.as_str(), number.as_str()));
    (number.is_none(), number, article.map(ArticleUse::id))
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::sync::Arc;

    use glam::DVec2;
    use spwk_catalogue::api::Article;
    use spwk_catalogue::api::EndpointIndex;
    use spwk_catalogue::api::GeometryOrigin;
    use spwk_catalogue::api::NumberStatus;
    use spwk_catalogue::api::Origin;
    use spwk_catalogue::api::TrackArticle;
    use spwk_catalogue::api::TrackGeometry;
    use spwk_catalogue::api::Value;
    use spwk_geometry::api::Curve;
    use spwk_geometry::api::Placement;
    use spwk_shared_kernel::api::Angle;
    use spwk_shared_kernel::api::ObjectId;
    use spwk_shared_kernel::api::Scale;
    use spwk_track::api::Cutting;
    use spwk_track::api::EndpointRef;
    use spwk_track::api::Insulation;

    use super::*;
    use crate::command::Command;
    use crate::editor::Editor;

    const fn mm(value: f64) -> Length {
        Length::from_millimetres(value)
    }

    fn article(key: u8, number: &str, measures: Measures) -> Arc<Article> {
        let geometry = Curve::between(DVec2::ZERO, DVec2::new(100.0, 0.0)).unwrap();
        Arc::new(Article {
            id: ArticleId::from_random([key; 16]),
            numbers: vec![ArticleNumber {
                brand: "Example".to_owned(),
                number: number.to_owned(),
                status: NumberStatus::Current,
            }],
            names: BTreeMap::new(),
            origin: Origin::Own,
            replaced_by: None,
            sources: Vec::new(),
            track: TrackArticle {
                scale: Scale::new(87.0).unwrap(),
                gauge: mm(16.5),
                systems: Vec::new(),
                measures,
                geometry: TrackGeometry::of_curve(geometry),
                geometry_origin: GeometryOrigin::Stated(None),
            },
        })
    }

    fn straight(key: u8, number: &str) -> Arc<Article> {
        let length = Value::plain(mm(100.0));
        article(key, number, Measures::Straight { length })
    }

    fn place(editor: &mut Editor, article: &Arc<Article>, row: f64) {
        let command = Command::PlaceArticle {
            article: Arc::clone(article),
            placement: Placement::new(DVec2::new(0.0, row), Angle::ZERO),
            layer: ObjectId::FIRST,
        };
        editor.execute(command).unwrap();
    }

    /// The numbers and quantities of the articles of `project`.
    fn articles(project: &Project) -> Vec<(String, Option<usize>)> {
        let parts = project.parts().into_iter();
        let articles = parts.filter_map(|part| {
            let number = part.kind.article()?.number()?.number.clone();
            Some((number, part.quantity))
        });
        articles.collect()
    }

    #[test]
    fn an_empty_plan_needs_nothing() {
        assert_eq!(Project::default().parts(), []);
    }

    #[test]
    fn articles_are_counted_and_sorted_by_number() {
        let mut editor = Editor::new(Project::default());
        let (one, other) = (straight(1, "B2"), straight(2, "A1"));
        for (row, article) in [(0.0, &one), (50.0, &other), (100.0, &one)] {
            place(&mut editor, article, row);
        }
        let expected = [("A1".to_owned(), Some(1)), ("B2".to_owned(), Some(2))];
        assert_eq!(articles(editor.project()), expected);
    }

    #[test]
    fn flex_track_is_counted_as_it_is_sold() {
        let mut editor = Editor::new(Project::default());
        let length = Value::plain(mm(250.0));
        let flex = article(1, "F", Measures::Flex { length });
        for row in 0..5 {
            place(&mut editor, &flex, f64::from(row) * 50.0);
        }
        let parts = editor.project().parts();
        let [part] = parts.as_slice() else {
            panic!("one article gives one part: {parts:?}");
        };
        assert_eq!((part.quantity, part.length), (Some(3), Some(mm(500.0))));
        assert!(matches!(part.kind, PartKind::Flex(_)));
    }

    #[test]
    fn one_run_of_flex_track_may_take_several_pieces() {
        let mut editor = Editor::new(Project::default());
        let length = Value::plain(mm(250.0));
        let article = article(1, "F", Measures::Flex { length });
        let curve = Curve::between(DVec2::ZERO, DVec2::new(600.0, 0.0)).unwrap();
        let layer = editor.project().track().layers()[0].id;
        let command = Command::PlaceFlex {
            article,
            curve,
            layer,
        };
        editor.execute(command).unwrap();
        let parts = editor.project().parts();
        assert_eq!(
            (parts[0].quantity, parts[0].length),
            (Some(3), Some(mm(600.0)))
        );
        editor.undo().unwrap();
        assert_eq!(editor.project().parts(), []);
    }

    #[test]
    fn parts_of_a_cut_article_count_as_one() {
        let mut editor = Editor::new(Project::default());
        let article = straight(1, "A1");
        place(&mut editor, &article, 0.0);
        place(&mut editor, &article, 50.0);
        let split = Command::Split {
            piece: editor.project().last_id(),
            point: (30.0, 50.0),
            cutting: Cutting::AnyTrack,
        };
        editor.execute(split).unwrap();
        let expected = [("A1".to_owned(), Some(2))];
        assert_eq!(articles(editor.project()), expected);
    }

    #[test]
    fn a_length_as_sold_that_nobody_knows_gives_no_number() {
        let mut editor = Editor::new(Project::default());
        let length = Value::Unknown;
        place(
            &mut editor,
            &article(1, "F", Measures::Flex { length }),
            0.0,
        );
        let parts = editor.project().parts();
        let quantities: Vec<_> = parts.iter().map(|one| (one.quantity, one.length)).collect();
        assert_eq!(quantities, [(None, Some(mm(100.0)))]);
    }

    #[test]
    fn joints_need_a_joiner_for_each_rail() {
        let mut editor = Editor::new(Project::default());
        let layer = ObjectId::FIRST;
        let curve = |from: f64| {
            let end = DVec2::new(from + 100.0, 0.0);
            Curve::between(DVec2::new(from, 0.0), end).unwrap()
        };
        let curves = vec![curve(0.0), curve(100.0), curve(200.0)];
        editor
            .execute(Command::PlaceFree { curves, layer })
            .unwrap();
        let pieces: Vec<_> = editor
            .project()
            .track()
            .pieces()
            .map(|one| one.id)
            .collect();
        let end = |piece: usize, index| EndpointRef {
            piece: pieces[piece],
            index: EndpointIndex(index),
        };
        let insulate = Command::Insulate(end(0, 1), Insulation::Left);
        editor.execute(insulate).unwrap();
        let part = |kind, quantity, length| Part {
            kind,
            quantity,
            length,
        };
        let expected = [
            part(PartKind::FreeTrack, None, Some(mm(300.0))),
            part(PartKind::RailJoiner, Some(3), None),
            part(PartKind::InsulatedRailJoiner, Some(1), None),
        ];
        assert_eq!(editor.project().parts(), expected);
    }

    #[test]
    fn rests_are_used_before_another_piece_is_cut() {
        for (cuts, sold, count) in [
            (vec![], 100.0, Some(0)),
            (vec![100.0], 100.0, Some(1)),
            (vec![60.0, 60.0, 40.0, 40.0], 100.0, Some(2)),
            (vec![250.0, 50.0], 100.0, Some(3)),
            (vec![33.333_333, 33.333_333, 33.333_333], 100.0, Some(1)),
            (vec![10.0], 0.0, None),
        ] {
            let lengths = cuts.iter().map(|cut| mm(*cut));
            assert_eq!(stock_count(lengths, mm(sold)), count, "{cuts:?} of {sold}");
        }
    }
}
