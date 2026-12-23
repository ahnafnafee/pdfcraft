//! Quick Tools ribbon: Mode tabs on top, TOOL_GROUPS as proper ribbon
//! groups (vertical stacks, group label below, horizontal scroll).

use crate::theme::{self, Tokens};
use crate::{Mode, PdfCraftApp, widgets};
use pdfcraft_engine::catalog::TOOL_GROUPS;

pub fn show(app: &mut PdfCraftApp, ui: &mut egui::Ui) {
    let t = Tokens::get(ui.ctx());
    egui::Panel::top("acrobat-ribbon")
        .exact_size(132.0)
        .frame(egui::Frame::NONE.fill(t.chrome).stroke(egui::Stroke::new(1.0, t.divider)))
        .show(ui, |ui| {
            ui.vertical(|ui| {
                ui.horizontal(|ui| {
                    for (mode, label) in [
                        (Mode::AllTools, "Home"),
                        (Mode::Edit, "Edit"),
                        (Mode::Convert, "Convert"),
                        (Mode::Sign, "E-Sign"),
                    ] {
                        if widgets::mode_tab(ui, label, app.mode == mode).clicked() {
                            app.switch_mode(mode, true);
                        }
                    }
                });
                egui::ScrollArea::horizontal().auto_shrink([true, false]).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        for group in TOOL_GROUPS.iter().take(10) {
                            ui.vertical(|ui| {
                                ui.horizontal(|ui| {
                                    for section in group.sections.iter().take(2) {
                                        ui.vertical(|ui| {
                                            for item in section.items.iter().take(4) {
                                                let resp = ui.button(item.label);
                                                if resp.clicked() {
                                                    app.run_command(item.command);
                                                }
                                            }
                                        });
                                    }
                                });
                                ui.label(egui::RichText::new(group.label).font(theme::medium(11.0)).color(t.text_faint));
                            });
                            ui.separator();
                        }
                    });
                });
            });
        });
}
