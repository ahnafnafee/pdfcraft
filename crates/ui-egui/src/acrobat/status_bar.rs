//! Status bar (Acrobat bottom status bar): page / zoom / doc / dirty / security.

use crate::theme::Tokens;
use crate::PdfCraftApp;

pub fn show(app: &mut PdfCraftApp, ui: &mut egui::Ui) {
    let t = Tokens::get(ui.ctx());
    egui::Panel::bottom("acrobat-status")
        .exact_size(26.0)
        .frame(egui::Frame::NONE.fill(t.chrome).stroke(egui::Stroke::new(1.0, t.divider)))
        .show(ui, |ui| {
            ui.horizontal_centered(|ui| {
                if let Some(i) = app.active {
                    let view = &app.views[i];
                    let name = crate::canvas::tab_label(app, i).unwrap_or_else(|| "Untitled".into());
                    ui.label(format!("{}  |  Page {}  |  {:.0}%", name, view.current + 1, view.zoom * 100.0));
                } else {
                    ui.label("PdfCraft");
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let dirty = app.active.is_some_and(|i| app.has_unsaved_work(i));
                    ui.label(if dirty { "Modified" } else { "Saved" });
                });
            });
        });
}
