//! Page navigation + zoom toolbar (Acrobat PageDisplay toolbar).

use crate::theme::Tokens;
use crate::{PdfCraftApp, icons};

pub fn show(app: &mut PdfCraftApp, ui: &mut egui::Ui) {
    let t = Tokens::get(ui.ctx());
    let Some(index) = app.active else { return };
    let (page_count, current, zoom) = {
        let view = &app.views[index];
        (app.session.get(app.views[index].id).map(|d| d.info.pages.len()).unwrap_or(0), view.current, view.zoom)
    };
    egui::Panel::top("acrobat-toolbar")
        .exact_size(36.0)
        .frame(egui::Frame::NONE.fill(t.chrome).stroke(egui::Stroke::new(1.0, t.divider)))
        .show(ui, |ui| {
            ui.horizontal_centered(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                let mut prev = false;
                let mut next = false;
                let mut zoom_in = false;
                let mut zoom_out = false;
                let mut fit = false;
                if icons::button(ui, "chevron-left", 28.0, false, "Previous page").clicked() { prev = true; }
                ui.label(format!("Page {} of {}", current + 1, page_count));
                if icons::button(ui, "chevron-right", 28.0, false, "Next page").clicked() { next = true; }
                ui.separator();
                if icons::button(ui, "zoom-out", 28.0, false, "Zoom out").clicked() { zoom_out = true; }
                ui.label(format!("{:.0}%", zoom * 100.0));
                if icons::button(ui, "zoom-in", 28.0, false, "Zoom in").clicked() { zoom_in = true; }
                if icons::button(ui, "maximize", 28.0, false, "Fit page").clicked() { fit = true; }
                let view = &mut app.views[index];
                if prev { view.step_page(false); }
                if next { view.step_page(true); }
                if zoom_in { view.zoom_step(true); }
                if zoom_out { view.zoom_step(false); }
                if fit { view.set_zoom(1.0); }
            });
        });
}
