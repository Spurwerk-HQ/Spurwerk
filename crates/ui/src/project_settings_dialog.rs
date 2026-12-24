// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The dialog with the settings of the open Project.

use std::ops::RangeInclusive;

use eframe::egui::Ui;
use spwk_catalogue::api::LineKind;
use spwk_catalogue::api::NominalSize;
use spwk_catalogue::api::StandardGauge;
use spwk_l10n::api::Arguments;
use spwk_l10n::api::Number;
use spwk_l10n::api::Translator;
use spwk_ports_platform::api::Marked;
use spwk_project::api::GREATEST_KINK;
use spwk_project::api::ProjectSettings;
use spwk_shared_kernel::api::Angle;
use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::MessageId;
use spwk_shared_kernel::api::Scale;
use spwk_track::api::Tolerance;
use spwk_ui_kit::api::CheckBox;
use spwk_ui_kit::api::Dialog;
use spwk_ui_kit::api::DialogOutcome;
use spwk_ui_kit::api::DropDown;
use spwk_ui_kit::api::FieldAccess;
use spwk_ui_kit::api::LabelPlace;
use spwk_ui_kit::api::Section;
use spwk_ui_kit::api::TextField;

use crate::catalogue_text::scale_name;
use crate::measure_text::MeasureForm;
use crate::standard_text;
use crate::track_command::ADDED_RADIUS;

/// Models from full size down to the smallest that anyone builds.
const SCALE_RATIOS: (f64, f64) = (1.0, 1000.0);
const GAUGES: RangeInclusive<Length> =
    Length::from_millimetres(1.0)..=Length::from_millimetres(1000.0);
const RADII: RangeInclusive<Length> =
    Length::from_millimetres(1.0)..=Length::from_millimetres(100_000.0);
const JOINT_GAPS: RangeInclusive<Length> =
    Length::from_millimetres(0.01)..=Length::from_millimetres(10.0);
const LEAST_KINK: Angle = Angle::from_degrees(0.01);
const GRID_SPACINGS: RangeInclusive<Length> =
    Length::from_millimetres(1.0)..=Length::from_millimetres(1000.0);

/// Shows the dialog with `settings`; returns whether it stays open, and the settings with what the
/// user changed.
pub(crate) fn show(
    ui: &Ui,
    form: MeasureForm<'_>,
    settings: &ProjectSettings,
) -> (DialogOutcome<()>, Option<ProjectSettings>) {
    let translator = form.translator;
    let title = translator.text(MessageId::new("project-settings-title"));
    let close = translator.text(MessageId::new("dialog-close"));
    let mut changed = None;
    let outcome = Dialog::new("project-settings", &title, &close).show(ui, form.kit, |ui| {
        let page = Page { form, settings };
        let layout = page.layout(ui);
        let track = page.section(ui, MessageId::new("project-settings-track"), Page::track);
        let joints = MessageId::new("project-settings-joints");
        let joints = page.section(ui, joints, Page::joints);
        let plan = page.section(ui, MessageId::new("project-settings-plan"), Page::plan);
        changed = layout.or(track).or(joints).or(plan);
    });
    (outcome, changed)
}

/// The settings and how their fields show them.
struct Page<'a> {
    form: MeasureForm<'a>,
    settings: &'a ProjectSettings,
}

impl Page<'_> {
    fn section(
        &self,
        ui: &mut Ui,
        title: MessageId,
        content: impl FnOnce(&Self, &mut Ui) -> Option<ProjectSettings>,
    ) -> Option<ProjectSettings> {
        let text = self.form.translator.text(title);
        Section::new(title.as_str(), &text).show(ui, self.form.kit, |ui| content(self, ui))
    }

    /// What documents call the layout.
    fn layout(&self, ui: &mut Ui) -> Option<ProjectSettings> {
        let label = self
            .form
            .translator
            .text(MessageId::new("project-settings-name"));
        let hint = MessageId::new("project-settings-name-hint");
        let hint = self.form.translator.text(hint);
        let field = TextField::new("title", &label)
            .hint(&hint)
            .access(self.form.access);
        let title = field.show(ui, self.form.kit, self.settings.title())?;
        self.settings.clone().with_title(title).ok()
    }

    /// Scale and gauge, by their usual names and as numbers.
    fn track(&self, ui: &mut Ui) -> Option<ProjectSettings> {
        let size = self.settings.scale().and_then(NominalSize::of);
        let chosen_size = self.size(ui, size);
        let chosen_kind = self.kind(ui, size);

        let (least, most) = SCALE_RATIOS;
        let range = Scale::new(least)?..=Scale::new(most)?;
        let label = MessageId::new("project-settings-scale");
        let scale = self.form.show(ui, label, self.settings.scale(), range);
        let label = MessageId::new("project-settings-gauge");
        let gauge = self.form.show(ui, label, self.settings.gauge(), GAUGES);
        let radius = self.minimum_radius(ui);

        let settings = self.settings.clone();
        if let Some(scale) = scale {
            return Some(settings.with_scale(Some(scale)));
        }
        let gauge = gauge.map(Some).or(chosen_kind.map(Some));
        chosen_size
            .or_else(|| settings.with_gauge(gauge?).ok())
            .or(radius)
    }

    /// The usual names of the scales; one of them brings its standard gauge.
    fn size(&self, ui: &mut Ui, shown: Option<NominalSize>) -> Option<ProjectSettings> {
        let translator = self.form.translator;
        let label = translator.text(MessageId::new("project-settings-size"));
        let not_set = translator.text(self.form.no_value);
        let own = translator.text(MessageId::new("project-settings-own-value"));
        let sizes: Vec<_> = NominalSize::all().collect();
        let names = sizes.iter().filter_map(|size| size.scale());
        let names: Vec<_> = names.map(|scale| scale_name(scale, translator)).collect();
        let names = names.iter().map(String::as_str);
        let names: Vec<_> = [not_set.as_ref()].into_iter().chain(names).collect();
        let place = sizes.iter().position(|size| Some(*size) == shown);
        let place = match (place, self.settings.scale()) {
            (Some(place), _) => place + 1,
            (None, None) => 0,
            (None, Some(_)) => names.len(),
        };
        let field = DropDown::new("size", &label, &names)
            .label_place(LabelPlace::Beside)
            .no_choice(&own);
        let chosen = self.enabled(ui, |ui| field.show(ui, self.form.kit, place))?;
        let size = chosen.checked_sub(1).and_then(|place| sizes.get(place));
        let settings = self.settings.clone();
        let settings = settings.with_scale(size.and_then(|size| size.scale()));
        let gauge = size.and_then(|size| Some(size.gauges().first()?.gauge));
        settings.with_gauge(gauge).ok()
    }

    /// The gauges that a scale has for lines of standard and narrow gauge.
    fn kind(&self, ui: &mut Ui, size: Option<NominalSize>) -> Option<Length> {
        let size = size?;
        let translator = self.form.translator;
        let label = translator.text(MessageId::new("project-settings-line"));
        let own = translator.text(MessageId::new("project-settings-own-value"));
        let known = size.gauges();
        let names: Vec<_> = known.iter().map(|one| line_name(one, translator)).collect();
        let names: Vec<_> = names.iter().map(String::as_str).collect();
        let gauge = self.settings.gauge();
        let shown = known.iter().position(|one| Some(one.gauge) == gauge);
        let hint = shown.and_then(|place| known.get(place));
        let hint = hint.map(|one| standard_text::origin(one.standard, translator));
        let mut field = DropDown::new("line", &label, &names)
            .label_place(LabelPlace::Beside)
            .no_choice(&own);
        if let Some(hint) = &hint {
            field = field.hint(hint);
        }
        let shown = shown.unwrap_or(names.len());
        let chosen = self.enabled(ui, |ui| field.show(ui, self.form.kit, shown))?;
        known.get(chosen).map(|one| one.gauge)
    }

    /// Whether curves have a smallest radius, and which.
    fn minimum_radius(&self, ui: &mut Ui) -> Option<ProjectSettings> {
        let minimum = self.settings.minimum_radius();
        let translator = self.form.translator;
        let label = translator.text(MessageId::new("project-settings-limit-radius"));
        let hint = translator.text(MessageId::new("project-settings-limit-radius-hint"));
        let marked = match minimum {
            Some(_) => Marked::Yes,
            None => Marked::No,
        };
        let field = CheckBox::new("limit-radius", &label).hint(&hint);
        let switched = self.enabled(ui, |ui| field.show(ui, self.form.kit, marked));
        let switched = switched.map(|marked| match marked {
            Marked::Yes => Some(ADDED_RADIUS),
            Marked::No => None,
        });
        let mut typed = None;
        if minimum.is_some() {
            let label = MessageId::new("project-settings-minimum-radius");
            typed = self.form.show(ui, label, minimum, RADII);
        }
        let radius = switched.or(typed.map(Some))?;
        self.settings.clone().with_minimum_radius(radius).ok()
    }

    /// How far two ends may differ to be joined as they are, or by moving track.
    fn joints(&self, ui: &mut Ui) -> Option<ProjectSettings> {
        let labels = [
            MessageId::new("project-settings-joint-gap"),
            MessageId::new("project-settings-joint-kink"),
        ];
        let joined = self.tolerance(ui, labels, self.settings.tolerance());
        let labels = [
            MessageId::new("project-settings-closing-gap"),
            MessageId::new("project-settings-closing-kink"),
        ];
        let closed = self.tolerance(ui, labels, self.settings.closing());
        let settings = self.settings.clone();
        if let Some(joined) = joined {
            return settings.with_tolerance(joined).ok();
        }
        settings.with_closing(closed?).ok()
    }

    /// The fields for a gap and a kink.
    fn tolerance(
        &self,
        ui: &mut Ui,
        [gap_label, kink_label]: [MessageId; 2],
        shown: Tolerance,
    ) -> Option<Tolerance> {
        let gap = self.form.show(ui, gap_label, Some(shown.gap), JOINT_GAPS);
        let kinks = LEAST_KINK..=GREATEST_KINK;
        let kink = self.form.show(ui, kink_label, Some(shown.kink), kinks);
        match (gap, kink) {
            (Some(gap), _) => Some(Tolerance { gap, ..shown }),
            (None, Some(kink)) => Some(Tolerance { kink, ..shown }),
            (None, None) => None,
        }
    }

    /// What helps to draw.
    fn plan(&self, ui: &mut Ui) -> Option<ProjectSettings> {
        let label = MessageId::new("project-settings-grid");
        let spacing = Some(self.settings.grid_spacing());
        let spacing = self.form.show(ui, label, spacing, GRID_SPACINGS)?;
        self.settings.clone().with_grid_spacing(spacing).ok()
    }

    /// Adds a field that a Project that can only be looked at does not let the user change.
    fn enabled<T>(&self, ui: &mut Ui, field: impl FnOnce(&mut Ui) -> T) -> T {
        let can_edit = self.form.access == FieldAccess::Editable;
        ui.add_enabled_ui(can_edit, field).inner
    }
}

/// The name of the track that a standard has for a scale, such as "H0m, metre gauge (NEM 010)".
fn line_name(gauge: &StandardGauge, translator: &Translator) -> String {
    let arguments = Arguments::new()
        .text("name", &gauge.name)
        .text("standard", gauge.standard.name);
    let id = match gauge.line {
        LineKind::Standard => MessageId::new("line-standard-gauge"),
        LineKind::Metre => MessageId::new("line-metre-gauge"),
        LineKind::Narrow => MessageId::new("line-narrow-gauge"),
        LineKind::Industrial => MessageId::new("line-industrial-railway"),
        LineKind::Park => MessageId::new("line-park-railway"),
        LineKind::Inches(inches) => {
            let inches = Number::whole(usize::from(inches));
            let arguments = arguments.number("inches", inches);
            return translator.text_with(MessageId::new("line-inch-gauge"), &arguments);
        }
        LineKind::Any | _ => MessageId::new("line-any-gauge"),
    };
    translator.text_with(id, &arguments)
}
