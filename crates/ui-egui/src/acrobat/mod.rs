//! Adobe Acrobat Pro shell: menu bar + Quick Tools ribbon + page nav/zoom
//! toolbar + left Navigation Pane + status bar, re-hosting the existing
//! `menus`, `panels::right_panel`, `DocView` and `catalog::TOOL_GROUPS`
//! machinery. Central document area is unchanged (`canvas::document_area`).
//!
//! Layout order (egui Panel reservation, top-down):
//!   tab_strip (chrome) -> menu_bar -> ribbon -> toolbar
//!   nav_panes (left) | CentralPanel | status_bar (bottom)
//! The right pane (`right_pane`, Comments / Properties / Tools) is
//! drawn by `app.rs` after `show`, still before `CentralPanel`.

mod ribbon;
mod toolbar;
mod nav_panes;
mod status_bar;
pub mod right_pane;

use crate::PdfCraftApp;

/// Draw the Acrobat shell in place of `chrome::mode_bar` + `side_panels::show`.
/// `chrome::tab_strip` is drawn by the caller (Acrobat file tabs).
pub fn show(app: &mut PdfCraftApp, ui: &mut egui::Ui) {
    menu_bar(app, ui);
    ribbon::show(app, ui);
    toolbar::show(app, ui);
    if app.active.is_some() {
        nav_panes::show(app, ui);
    }
    status_bar::show(app, ui);
}

fn menu_bar(app: &mut PdfCraftApp, ui: &mut egui::Ui) {
    if app.native_menu.is_none() {
        egui::Panel::top("acrobat-menu")
            .exact_size(28.0)
            .show(ui, |ui| {
                ui.horizontal_centered(|ui| app.menu_bar_ui(ui));
            });
    }
}
