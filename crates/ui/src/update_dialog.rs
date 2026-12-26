// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The dialog that takes other versions of placed articles from the Catalogue (R-LIB-6).

use std::borrow::Cow;
use std::sync::Arc;

use eframe::egui::Ui;
use spwk_catalogue::api::Article;
use spwk_catalogue::api::ArticleId;
use spwk_l10n::api::Arguments;
use spwk_l10n::api::Number;
use spwk_l10n::api::Translator;
use spwk_project::api::ArticleUpdate;
use spwk_project::api::Command as Edit;
use spwk_project::api::Project;
use spwk_shared_kernel::api::MessageId;
use spwk_track::api::Connection;
use spwk_ui_canvas::api::object_name;
use spwk_ui_kit::api::ActionKind;
use spwk_ui_kit::api::Dialog;
use spwk_ui_kit::api::DialogKind;
use spwk_ui_kit::api::DialogOutcome;
use spwk_ui_kit::api::Paragraph;
use spwk_ui_kit::api::TableRows;

use crate::article_differences;
use crate::article_differences::Difference;
use crate::article_facts::FactContext;
use crate::choice::Choice;
use crate::dialog_table::DialogColumn;
use crate::dialog_table::DialogTable;
use crate::dialog_table::RowRequest;

const COLUMNS: [DialogColumn; 4] = [
    DialogColumn::text(MessageId::new("update-article"), 2.0),
    DialogColumn::text(MessageId::new("article-property"), 1.2),
    DialogColumn::text(MessageId::new("update-in-project"), 1.2),
    DialogColumn::text(MessageId::new("update-in-catalogue"), 1.2),
];

/// What the user has chosen so far.
#[derive(Debug)]
pub(crate) struct UpdateDialog {
    updates: Vec<ArticleUpdate>,
    /// The article to update, or `None` for all of them.
    chosen: Option<ArticleId>,
    /// What the choice changes; `None` until it is known.
    consequences: Option<Consequences>,
    current: usize,
}

/// What an update changes.
#[derive(Debug)]
struct Consequences {
    /// The number of joints that come apart, which the lines name first.
    lost_joints: usize,
    lines: Vec<Line>,
}

/// A row of the table.
#[derive(Debug)]
struct Line {
    /// The article, or the two pieces of a joint.
    subject: String,
    difference: Difference,
}

struct Rows<'a> {
    lines: &'a [Line],
    current: usize,
}

impl TableRows for Rows<'_> {
    fn count(&self) -> usize {
        self.lines.len()
    }

    fn id(&self, row: usize) -> u64 {
        u64::try_from(row).unwrap_or(u64::MAX)
    }

    fn text(&self, row: usize, column: usize) -> Cow<'_, str> {
        let Some(line) = self.lines.get(row) else {
            return Cow::default();
        };
        let text = match column {
            0 => &line.subject,
            1 => &line.difference.property,
            2 => &line.difference.used,
            _ => &line.difference.offered,
        };
        Cow::Borrowed(text)
    }

    fn is_selected(&self, row: usize) -> bool {
        row == self.current
    }
}

impl UpdateDialog {
    pub(crate) const fn new(updates: Vec<ArticleUpdate>) -> Self {
        Self {
            updates,
            chosen: None,
            consequences: None,
            current: 0,
        }
    }

    /// Shows the dialog until the user updates articles or keeps what is there.
    pub(crate) fn show(
        &mut self,
        ui: &Ui,
        context: FactContext<'_>,
        project: &Project,
    ) -> DialogOutcome<Edit> {
        let translator = context.translator;
        let title = translator.text(MessageId::new("update-title"));
        let (cancel, update) = if self.updates.is_empty() {
            (MessageId::new("dialog-close"), None)
        } else {
            let update = translator.text(MessageId::new("update-apply"));
            (MessageId::new("dialog-cancel"), Some(update))
        };
        let cancel = translator.text(cancel);
        let mut dialog = Dialog::new("update", &title, &cancel).kind(DialogKind::Preview);
        if let Some(update) = &update {
            dialog = dialog.action(ActionKind::Default, update, ());
        }
        let outcome = dialog.show(ui, context.kit, |ui| self.content(ui, context, project));
        match outcome {
            DialogOutcome::Open => DialogOutcome::Open,
            DialogOutcome::Cancelled => DialogOutcome::Cancelled,
            DialogOutcome::Chosen(()) => {
                let articles = self.articles().cloned().collect();
                DialogOutcome::Chosen(Edit::UpdateArticles(articles))
            }
        }
    }

    /// The chosen updates.
    fn chosen(&self) -> impl Iterator<Item = &ArticleUpdate> {
        self.updates.iter().filter(|update| {
            self.chosen
                .is_none_or(|article| article == update.offered.id)
        })
    }

    /// The articles that the Project would use after the update.
    fn articles(&self) -> impl Iterator<Item = &Arc<Article>> {
        self.chosen().map(|update| &update.offered)
    }

    fn content(&mut self, ui: &mut Ui, context: FactContext<'_>, project: &Project) {
        let (kit, translator) = (context.kit, context.translator);
        if self.updates.is_empty() {
            let text = translator.text(MessageId::new("update-nothing"));
            Paragraph::new("nothing", &text).show(ui, kit);
            return;
        }
        if self.updates.len() > 1 {
            let all = translator.text(MessageId::new("update-all")).into_owned();
            let articles = self.updates.iter().map(|update| {
                let article = &update.offered;
                (article_name(article, translator), Some(article.id))
            });
            let options = [(all, None)].into_iter().chain(articles);
            let field = Choice::new(MessageId::new("update-choice"));
            if let Some(chosen) = field.show(ui, (kit, translator), options, self.chosen) {
                self.chosen = chosen;
                self.consequences = None;
                self.current = 0;
            }
        }
        let consequences = self.consequences.take();
        let consequences = consequences.unwrap_or_else(|| self.consequences(context, project));
        let summary = match consequences.lost_joints {
            0 => translator
                .text(MessageId::new("update-no-joints"))
                .into_owned(),
            count => {
                let count = Arguments::new().number("count", Number::whole(count));
                translator.text_with(MessageId::new("update-joints"), &count)
            }
        };
        Paragraph::new("joints", &summary).show(ui, kit);
        let rows = Rows {
            lines: &consequences.lines,
            current: self.current,
        };
        let table = DialogTable {
            id: "update",
            label: MessageId::new("update-list"),
            columns: &COLUMNS,
        };
        let asked = table.show(ui, (kit, translator), &rows, self.current);
        if let Some(RowRequest::Select(row) | RowRequest::Open(row)) = asked {
            self.current = row;
        }
        self.consequences = Some(consequences);
    }

    fn consequences(&self, context: FactContext<'_>, project: &Project) -> Consequences {
        let translator = context.translator;
        let joints = project.joints_lost_to(self.articles());
        let lost = joints
            .iter()
            .map(|joint| lost_joint(*joint, project, translator));
        let values = self.chosen().flat_map(|update| {
            let subject = article_name(&update.offered, translator);
            let differences = article_differences::of(update, context).into_iter();
            differences.map(move |difference| Line {
                subject: subject.clone(),
                difference,
            })
        });
        Consequences {
            lost_joints: joints.len(),
            lines: lost.chain(values).collect(),
        }
    }
}

/// The number of `article`, or its name if it has none.
fn article_name(article: &Article, translator: &Translator) -> String {
    let number = article.number().map(|number| number.number.as_str());
    let name = number.or_else(|| article.name(translator.tag()));
    name.unwrap_or_default().to_owned()
}

fn lost_joint(joint: Connection, project: &Project, translator: &Translator) -> Line {
    let text = |id| translator.text(id).into_owned();
    let [one, other] = joint.ends().map(|end| {
        let piece = project.track().object(end.piece);
        piece.map_or_else(String::new, |piece| object_name(project, piece, translator))
    });
    let names = Arguments::new().text("one", &one).text("other", &other);
    Line {
        subject: translator.text_with(MessageId::new("update-pieces"), &names),
        difference: Difference {
            property: text(MessageId::new("update-joint")),
            used: text(MessageId::new("update-joined")),
            offered: text(MessageId::new("update-parted")),
        },
    }
}
