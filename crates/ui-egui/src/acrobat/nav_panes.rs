//! Left Navigation Pane: Thumbnails / Bookmarks / Comments / Layers.
//! Re-hosts `panels::right_panel` bodies on the left, as in Acrobat.

use crate::theme::Tokens;
use crate::{PdfCraftApp, RightPanel};

pub fn show(app: &mut PdfCraftApp, ui: &mut egui::Ui) {
    let t = Tokens::get(ui.ctx());
    egui::Panel::left("acrobat-nav")
        .resizable(true)
        .default_size(320.0)
        .frame(egui::Frame::NONE.fill(t.panel).stroke(egui::Stroke::new(1.0, t.divider)))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                for (panel, label) in [
                    (RightPanel::Pages, "Thumbnails"),
                    (RightPanel::Bookmarks, "Bookmarks"),
                    (RightPanel::Comments, "Comments"),
                    (RightPanel::Layers, "Layers"),
                ] {
                    if ui.selectable_label(app.right == Some(panel), label).clicked() {
                        app.choose_right_panel(Some(panel));
                    }
                }
            });
            ui.separator();
            egui::ScrollArea::vertical().show(ui, |ui| {
                crate::panels::right_panel(app, ui);
            });
        });
}
