// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The workbench around the canvas, built from egui's own widgets: menu bar, toolbar, notice
//! band, object table, layer tree, inspector, status bar and a modal dialog.

use eframe::egui::{self, Color32, Id, Ui, accesskit};
use egui_extras::{Column, TableBuilder};

use crate::app::{ARTICLES, Dialog, NOTICE, SpikeApp, Tool};
use crate::combo::{ComboList, OPTION_KEYS, OptionSelected};
use crate::tour::Tour;

impl SpikeApp {
    pub(crate) fn menu_bar(&mut self, ui: &mut Ui) {
        egui::MenuBar::new().ui(ui, |ui| {
            let file = ui.menu_button("File", |ui| {
                let _ = ui.button("New project");
                let _ = ui.button("Open…");
                if ui.button("Quit").clicked() {
                    ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
                }
            });
            self.ids.insert("menu.file", file.response.id);
            ui.menu_button("Edit", |ui| {
                let _ = ui.button("Undo");
                let _ = ui.button("Redo");
                if ui.button("Delete…").clicked() {
                    self.dialog = Dialog::Opening;
                }
            });
            ui.menu_button("View", |ui| {
                if ui
                    .checkbox(&mut self.fallback_roles, "Fallback roles on the canvas")
                    .changed()
                {
                    self.log
                        .line(format!("canvas roles: fallback {}", self.fallback_roles));
                }
            });
        });
    }

    pub(crate) fn toolbar(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            let r = ui
                .selectable_value(&mut self.tool, Tool::Select, "Select")
                .on_hover_text("Select and move objects");
            self.ids.insert("tool.select", r.id);
            let r = ui
                .selectable_value(&mut self.tool, Tool::DrawTrack, "Draw track")
                .on_hover_text("Draw flex track");
            self.ids.insert("tool.draw", r.id);
            ui.separator();
            let r = ui
                .add(egui::Button::new("Emergency stop").fill(Color32::from_rgb(170, 20, 20)))
                .on_hover_text("Stops every train at once");
            self.ids.insert("tool.estop", r.id);
            if r.clicked() {
                self.emergency_stop();
            }
            ui.separator();
            if self.tour.is_none() && ui.button("Start tour").clicked() {
                self.log.line("tour started from the toolbar");
                self.tour = Some(Tour::new(self.pace, self.tour_from));
            }
        });
    }

    pub(crate) fn notice(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            let r = ui.colored_label(Color32::from_rgb(255, 130, 110), NOTICE);
            ui.ctx()
                .accesskit_node_builder(r.id, |n| n.set_live(accesskit::Live::Assertive));
            if ui.button("Release stop").clicked() {
                self.release_stop();
            }
        });
    }

    pub(crate) fn status_bar(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            let shown = ui.label(&self.status);
            let r = if self.stable_live_ids {
                // An explicit id: auto ids inside a panel change when another panel appears above it.
                let live = ui.interact(shown.rect, Id::unique("live-status"), egui::Sense::hover());
                let text = self.status.clone();
                ui.ctx().accesskit_node_builder(live.id, |n| {
                    n.set_role(egui::Role::Label);
                    n.set_value(text);
                });
                live
            } else {
                shown
            };
            ui.ctx()
                .accesskit_node_builder(r.id, |n| n.set_live(accesskit::Live::Polite));
            if self.status_id != Some(r.id) {
                self.log.line(format!("status live region id {:?}", r.id));
                self.status_id = Some(r.id);
            }
            ui.separator();
            ui.weak(&self.tour_text);
        });
    }

    pub(crate) fn object_panel(&mut self, ui: &mut Ui) {
        ui.heading("Objects");
        let mut clicked = None;
        let mut row_ids = Vec::new();
        TableBuilder::new(ui)
            .id_salt("object-table")
            .striped(true)
            .sense(egui::Sense::click())
            .column(Column::auto())
            .column(Column::remainder())
            .column(Column::auto())
            .header(20.0, |mut h| {
                h.col(|ui| {
                    ui.strong("Kind");
                });
                h.col(|ui| {
                    ui.strong("Name");
                });
                h.col(|ui| {
                    ui.strong("State");
                });
            })
            .body(|mut body| {
                for (i, o) in self.objects.iter().enumerate() {
                    body.row(22.0, |mut row| {
                        row.set_selected(o.selected);
                        row.col(|ui| {
                            ui.label(o.kind.label());
                        });
                        row.col(|ui| {
                            ui.label(&o.name);
                        });
                        row.col(|ui| {
                            ui.label(o.state);
                        });
                        let r = row.response();
                        row_ids.push(r.id);
                        if r.clicked() {
                            clicked = Some(i);
                        }
                    });
                }
            });
        if let Some(id) = row_ids.get(1) {
            self.ids.insert("table.row1", *id);
        }
        if let Some(i) = clicked {
            self.toggle_selection(i);
        }
        ui.add_space(8.0);
        egui::CollapsingHeader::new("Layers")
            .default_open(true)
            .show(ui, |ui| {
                let r = ui.checkbox(&mut self.layers[0], "Station");
                self.ids.insert("layers.station", r.id);
                ui.checkbox(&mut self.layers[1], "Yard");
            });
    }

    pub(crate) fn inspector_panel(&mut self, ui: &mut Ui) {
        ui.heading("Inspector");
        let current = self.canvas.current;
        egui::Grid::new("inspector-grid")
            .num_columns(2)
            .show(ui, |ui| {
                let l = ui.label("Name");
                if let Some(o) = self.objects.get_mut(current) {
                    let r = ui.text_edit_singleline(&mut o.name).labelled_by(l.id);
                    self.ids.insert("insp.name", r.id);
                }
                ui.end_row();
                let l = ui.label("Radius");
                let r = ui
                    .add(
                        egui::DragValue::new(&mut self.inspector.radius_mm)
                            .range(100.0..=2000.0)
                            .suffix(" mm"),
                    )
                    .labelled_by(l.id);
                self.ids.insert("insp.radius", r.id);
                ui.end_row();
                ui.label("");
                let r = ui.checkbox(&mut self.inspector.locked, "Locked");
                self.ids.insert("insp.locked", r.id);
                ui.end_row();
                ui.label("");
                let before = self.inspector.article;
                let selected = ARTICLES.get(before).copied().unwrap_or_default();
                let ui_kit = self.combo_list == ComboList::UiKit;
                let focused = ui.ctx().memory(|m| m.focused());
                let marked = match self.combo_selected {
                    OptionSelected::Focus => OPTION_KEYS
                        .iter()
                        .position(|k| focused.is_some() && self.ids.get(k).copied() == focused)
                        .unwrap_or(before),
                    OptionSelected::Choice => before,
                };
                let mut options = Vec::new();
                let r = egui::ComboBox::from_label("Article")
                    .selected_text(selected)
                    .show_ui(ui, |ui| {
                        for (i, a) in ARTICLES.iter().enumerate() {
                            let o = ui.selectable_value(&mut self.inspector.article, i, *a);
                            if ui_kit {
                                crate::combo::mark_option(ui.ctx(), o.id, i == marked);
                                // egui closes the list only on a pointer click.
                                if o.clicked() {
                                    ui.close();
                                }
                            }
                            options.push(o.id);
                        }
                    });
                let shown = ARTICLES
                    .get(self.inspector.article)
                    .copied()
                    .unwrap_or_default();
                crate::combo::expose(ui, &r.response, shown, self.combo_choice);
                self.ids.insert("insp.article", r.response.id);
                if ui_kit {
                    let open = r.inner.is_some();
                    self.follow_article_list(ui.ctx(), r.response.id, open, options, before);
                }
                ui.end_row();
                ui.label("");
                let r = ui.add(
                    egui::Slider::new(&mut self.inspector.speed, 0.0..=120.0)
                        .text("Speed limit")
                        .suffix(" km/h"),
                );
                self.ids.insert("insp.speed", r.id);
                ui.end_row();
            });
        ui.add_space(8.0);
        if ui.button("Delete…").clicked() {
            self.dialog = Dialog::Opening;
        }
    }

    pub(crate) fn dialog(&mut self, ctx: &egui::Context) {
        if self.dialog == Dialog::Closed {
            return;
        }
        let name = self
            .objects
            .get(self.canvas.current)
            .map(|o| o.name.clone())
            .unwrap_or_default();
        let resp = egui::Modal::new(Id::unique("delete-dialog")).show(ctx, |ui| {
            ui.heading("Delete object?");
            ui.label(format!("{name} will be removed from the plan."));
            ui.horizontal(|ui| {
                let delete = ui.button("Delete");
                let cancel = ui.button("Cancel");
                self.ids.insert("dialog.cancel", cancel.id);
                if self.dialog == Dialog::Opening {
                    cancel.request_focus();
                    self.dialog = Dialog::Open;
                    self.log.line("dialog opened");
                }
                delete.clicked() || cancel.clicked()
            })
            .inner
        });
        if resp.inner || resp.should_close() {
            self.close_dialog();
        }
    }
}
