// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The articles that can be placed, with search and filters (R-TRK-1, design system 14 §3).

use std::borrow::Cow;
use std::sync::Arc;

use eframe::egui::Ui;
use spwk_catalogue::api::Article;
use spwk_catalogue::api::Catalogue;
use spwk_l10n::api::Arguments;
use spwk_l10n::api::Number;
use spwk_l10n::api::Translator;
use spwk_project::api::ProjectSettings;
use spwk_shared_kernel::api::MessageId;
use spwk_shared_kernel::api::ObjectId;
use spwk_theme::api::LengthToken;
use spwk_ui_kit::api::Button;
use spwk_ui_kit::api::Column;
use spwk_ui_kit::api::ColumnKind;
use spwk_ui_kit::api::DropDown;
use spwk_ui_kit::api::LabelPlace;
use spwk_ui_kit::api::Paragraph;
use spwk_ui_kit::api::ParagraphKind;
use spwk_ui_kit::api::SearchField;
use spwk_ui_kit::api::SearchRequest;
use spwk_ui_kit::api::Table;
use spwk_ui_kit::api::TableRequest;
use spwk_ui_kit::api::TableRows;

use crate::catalogue_filter::Filter;
use crate::catalogue_filter::FilterChoices;
use crate::catalogue_filter::TrackSize;
use crate::catalogue_text;
use crate::layout_views::ViewContext;
use crate::project_desk::ProjectAccess;

/// What a column of the table tells.
#[derive(Clone, Copy, Debug)]
enum Property {
    Number,
    Name,
    Brand,
}

impl Property {
    const ALL: [Self; 3] = [Self::Number, Self::Name, Self::Brand];

    const fn title(self) -> MessageId {
        match self {
            Self::Number => MessageId::new("catalogue-number"),
            Self::Name => MessageId::new("catalogue-name"),
            Self::Brand => MessageId::new("catalogue-brand"),
        }
    }

    /// The width compared with the other columns.
    const fn share(self) -> f32 {
        match self {
            Self::Number | Self::Brand => 3.0,
            Self::Name => 4.0,
        }
    }
}

/// What the user wants with the Catalogue.
#[derive(Clone, Debug)]
pub(crate) enum CatalogueRequest {
    /// Takes a piece of this article in hand.
    Take(Arc<Article>),
    /// Shows everything that is known about this article.
    Describe(Arc<Article>),
    /// Goes to the imported data sets.
    ShowDataSets,
}

/// Which size of track the user wants to see.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum SizeChoice {
    /// That of the Project, as long as there are articles in it.
    #[default]
    OfProject,
    /// This one, or every size.
    Chosen(Option<TrackSize>),
}

/// The panel with the filter that the user set.
#[derive(Debug, Default)]
pub(crate) struct CataloguePanel {
    text: String,
    size: SizeChoice,
    brand: Option<String>,
    choices: Option<(Arc<Catalogue>, FilterChoices)>,
    found: Option<Found>,
    /// The current row; at first the first one.
    focused: Option<usize>,
    /// The article that could not be taken, because the Project uses another version of it.
    refused: Option<Arc<Article>>,
    focus: ResultFocus,
}

/// Whether the table takes the focus in the next frame.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum ResultFocus {
    #[default]
    Left,
    Taken,
}

/// The articles that a filter found, kept until either changes.
#[derive(Debug)]
struct Found {
    catalogue: Arc<Catalogue>,
    filter: Filter,
    articles: Vec<Arc<Article>>,
}

impl CataloguePanel {
    /// Fills `ui` with the panel; `layer` takes new track.
    pub(crate) fn show(
        &mut self,
        ui: &mut Ui,
        context: ViewContext<'_>,
        layer: Option<ObjectId>,
    ) -> Option<CatalogueRequest> {
        let ViewContext {
            kit,
            translator,
            state,
            ..
        } = context;
        let text = |id| translator.text(id);
        let catalogue = &state.catalogue;
        if catalogue.articles().next().is_none() {
            let empty = text(MessageId::new("catalogue-empty"));
            Paragraph::new("empty", &empty).show(ui, kit);
            ui.add_space(kit.length(LengthToken::Space2));
            let import = text(MessageId::new("command-data-sets"));
            let button = Button::new("import", &import).show(ui, kit);
            return button.clicked().then_some(CatalogueRequest::ShowDataSets);
        }
        let choices = self.choices.take();
        let choices = choices.filter(|(of, _)| Arc::ptr_eq(of, catalogue));
        let (of, choices) =
            choices.unwrap_or_else(|| (Arc::clone(catalogue), FilterChoices::of(catalogue)));
        let filter = self.filter(&choices, state.project.settings());
        let found = self.found.take();
        let found = found
            .filter(|found| Arc::ptr_eq(&found.catalogue, catalogue) && found.filter == filter);
        let found = found.unwrap_or_else(|| {
            self.focused = None;
            Found {
                catalogue: Arc::clone(catalogue),
                articles: filter.find(catalogue),
                filter,
            }
        });
        ui.spacing_mut().item_spacing.y = kit.length(LengthToken::Space2);
        self.show_filter(ui, context, &choices, &found);
        self.choices = Some((of, choices));

        let hindrance = if state.access != ProjectAccess::Editable {
            Some(MessageId::new("catalogue-read-only"))
        } else if layer.is_none() {
            Some(MessageId::new("catalogue-no-layer"))
        } else {
            None
        };
        if let Some(hindrance) = hindrance {
            let kind = ParagraphKind::Hint;
            Paragraph::new("hindrance", &text(hindrance))
                .kind(kind)
                .show(ui, kit);
        } else if self.refused.is_some() {
            let refusal = text(MessageId::new("catalogue-other-version"));
            let kind = ParagraphKind::Error;
            Paragraph::new("refusal", &refusal).kind(kind).show(ui, kit);
        }
        let current = found.articles.get(self.focused.unwrap_or_default());
        let described = describe(ui, context, current);
        let chosen = self.show_articles(ui, context, &found.articles);
        self.found = Some(found);
        if let Some(article) = described {
            return Some(CatalogueRequest::Describe(article));
        }
        let article = chosen.filter(|_| hindrance.is_none())?;
        let version = state.project.version_to_place(&article, catalogue);
        self.refused = if version.is_none() {
            Some(article)
        } else {
            None
        };
        version.map(CatalogueRequest::Take)
    }

    fn filter(&self, choices: &FilterChoices, settings: &ProjectSettings) -> Filter {
        let size = match self.size {
            SizeChoice::OfProject => {
                let size = TrackSize::of_project(settings);
                size.and_then(|size| size.nearest(&choices.sizes))
            }
            SizeChoice::Chosen(size) => size.filter(|size| choices.sizes.contains(size)),
        };
        let brand = self.brand.clone();
        Filter {
            text: self.text.clone(),
            size,
            brand: brand.filter(|brand| choices.brands.contains(brand)),
        }
    }

    /// Shows the search and the filters.
    fn show_filter(
        &mut self,
        ui: &mut Ui,
        context: ViewContext<'_>,
        choices: &FilterChoices,
        found: &Found,
    ) {
        let ViewContext {
            kit, translator, ..
        } = context;
        let text = |id| translator.text(id);
        let name = text(MessageId::new("catalogue-search"));
        let clear = text(MessageId::new("catalogue-clear-search"));
        let count = Number::whole(found.articles.len());
        let count = Arguments::new().number("count", count);
        let count = translator.text_with(MessageId::new("catalogue-results"), &count);
        let search = SearchField::new("search", &name, &clear);
        let asked = ui.scope(|ui| search.show(ui, kit, &self.text, &count));
        match asked.inner {
            Some(SearchRequest::Filter(text)) => self.text = text,
            Some(SearchRequest::EnterResults) => {
                self.focus = ResultFocus::Taken;
                ui.request_repaint();
            }
            None => {}
        }

        let names = choices
            .sizes
            .iter()
            .map(|size| catalogue_text::size_name(*size, translator, context.lengths));
        let place = choices.sizes.iter();
        let place = place
            .clone()
            .position(|size| Some(*size) == found.filter.size);
        let field = Field {
            id: "size",
            label: MessageId::new("catalogue-size"),
            all: MessageId::new("catalogue-size-all"),
        };
        if let Some(chosen) = field.show(ui, context, names, place) {
            self.size = SizeChoice::Chosen(chosen.of(&choices.sizes).copied());
        }
        let names = choices.brands.iter().cloned();
        let mut places = choices.brands.iter();
        let place = places.position(|brand| Some(brand) == found.filter.brand.as_ref());
        let field = Field {
            id: "brand",
            label: MessageId::new("catalogue-brand"),
            all: MessageId::new("catalogue-brand-all"),
        };
        if let Some(chosen) = field.show(ui, context, names, place) {
            self.brand = chosen.of(&choices.brands).cloned();
        }
    }

    /// Shows the table; returns the article that the user chooses.
    fn show_articles(
        &mut self,
        ui: &mut Ui,
        context: ViewContext<'_>,
        articles: &[Arc<Article>],
    ) -> Option<Arc<Article>> {
        let translator = context.translator;
        let titles = Property::ALL.map(|property| translator.text(property.title()));
        let columns: Vec<_> = Property::ALL
            .iter()
            .zip(&titles)
            .map(|(property, title)| Column {
                title,
                kind: ColumnKind::Text,
                share: property.share(),
            })
            .collect();
        let label = translator.text(MessageId::new("catalogue-articles"));
        let selected = translator.text(MessageId::new("piece-selected"));
        let mut table = Table::new("articles", &label, &columns, &selected);
        if std::mem::take(&mut self.focus) == ResultFocus::Taken {
            table = table.focused();
        }
        let rows = ShownRows {
            articles,
            translator,
        };
        let show = |ui: &mut Ui| table.show(ui, context.kit, &rows, self.focused);
        match context.table_space(ui, show)? {
            TableRequest::Focus(row) | TableRequest::Extend { focused: row, .. } => {
                self.focused = Some(row);
                None
            }
            TableRequest::Choose(row) | TableRequest::Toggle(row) | TableRequest::Open(row) => {
                self.focused = Some(row);
                articles.get(row).map(Arc::clone)
            }
            TableRequest::Remove | TableRequest::Sort(_) | _ => None,
        }
    }
}

/// The button to the details of the current article; returns the article once it is pressed.
fn describe(
    ui: &mut Ui,
    context: ViewContext<'_>,
    article: Option<&Arc<Article>>,
) -> Option<Arc<Article>> {
    let label = context.translator.text(MessageId::new("article-details"));
    let button = ui.add_enabled_ui(article.is_some(), |ui| {
        Button::new("details", &label).show(ui, context.kit)
    });
    article.filter(|_| button.inner.clicked()).map(Arc::clone)
}

/// What the user chooses in a `Field`.
#[derive(Clone, Copy, Debug)]
enum Limit {
    /// Everything is shown.
    None,
    /// Only what has the value at this place.
    To(usize),
}

impl Limit {
    fn of<T>(self, values: &[T]) -> Option<&T> {
        match self {
            Self::None => None,
            Self::To(place) => values.get(place),
        }
    }
}

/// A drop-down list whose first option takes everything.
struct Field {
    id: &'static str,
    label: MessageId,
    all: MessageId,
}

impl Field {
    /// Shows `names` with that at `place` chosen; returns another choice once the user makes it.
    fn show(
        self,
        ui: &mut Ui,
        context: ViewContext<'_>,
        names: impl Iterator<Item = String>,
        place: Option<usize>,
    ) -> Option<Limit> {
        let label = context.translator.text(self.label);
        let all = context.translator.text(self.all).into_owned();
        let names: Vec<_> = [all].into_iter().chain(names).collect();
        let names: Vec<_> = names.iter().map(String::as_str).collect();
        let place = place.map_or(0, |place| place + 1);
        let field = DropDown::new(self.id, &label, &names).label_place(LabelPlace::Beside);
        let chosen = field.show(ui, context.kit, place)?;
        ui.request_repaint();
        Some(chosen.checked_sub(1).map_or(Limit::None, Limit::To))
    }
}

struct ShownRows<'a> {
    articles: &'a [Arc<Article>],
    translator: &'a Translator,
}

impl TableRows for ShownRows<'_> {
    fn count(&self) -> usize {
        self.articles.len()
    }

    fn id(&self, row: usize) -> u64 {
        u64::try_from(row).unwrap_or(u64::MAX)
    }

    fn text(&self, row: usize, column: usize) -> Cow<'_, str> {
        let article = self.articles.get(row);
        let (Some(article), Some(property)) = (article, Property::ALL.get(column)) else {
            return Cow::default();
        };
        let number = article.number();
        let text = match property {
            Property::Number => number.map(|number| number.number.as_str()),
            Property::Name => article.name(self.translator.tag()),
            Property::Brand => number.map(|number| number.brand.as_str()),
        };
        text.unwrap_or_default().into()
    }

    fn is_selected(&self, _row: usize) -> bool {
        false
    }
}
