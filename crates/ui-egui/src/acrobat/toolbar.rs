//! Page navigation + zoom toolbar (Acrobat PageDisplay toolbar).
//!
//! 36px chrome bar, icon + text, separators between the Acrobat groups:
//! history (Previous/Next view) | First/Previous/Next/Last + editable
//! "Page X of N" | zoom − / slider / + + editable zoom % | Fit Page /
//! Fit Width / Actual Size (100%) | Rotate CCW/CW | Single / Continuous /
//! Two-Up. All state lives in the existing [`DocView`] APIs (`step_page`,
//! `go_to_page`/`go_to_typed`, `zoom_step`, `set_zoom`/`parse_zoom_percent`,
//! `set_fit`, `rotate_view`, `set_display`, `view_history`); the editable
//! fields keep their drafts in egui temp data keyed by document id, so no
//! other module needs a field.

use crate::canvas::{DocView, Fit, PageLayout};
use crate::theme::{Tokens, medium};
use crate::{PdfCraftApp, icons};

/// One toolbar command, collected while drawing and applied after the row,
/// so the `&mut DocView` borrow never fights the UI pass.
enum Action {
    First,
    Prev,
    Next,
    Last,
    Back,
    Forward,
    ZoomIn,
    ZoomOut,
    /// Set an absolute zoom factor (slider, zoom % field, Actual Size).
    Zoom(f32),
    Fit(Fit),
    Rotate(bool),
    /// Base layout + continuous scrolling together.
    Display(PageLayout, bool),
    /// Jump to a typed page number / label (Enter in the page field).
    Page(String),
}

fn apply(view: &mut DocView, action: Action, labels: &[String]) {
    match action {
        Action::First => view.go_to_page(0),
        Action::Prev => view.step_page(false),
        Action::Next => view.step_page(true),
        // go_to_page clamps to the last page, so usize::MAX is "last".
        Action::Last => view.go_to_page(usize::MAX),
        Action::Back => {
            view.view_history(false);
        }
        Action::Forward => {
            view.view_history(true);
        }
        Action::ZoomIn => view.zoom_step(true),
        Action::ZoomOut => view.zoom_step(false),
        Action::Zoom(z) => view.set_zoom(z),
        Action::Fit(f) => view.set_fit(f),
        Action::Rotate(cw) => view.rotate_view(cw),
        Action::Display(layout, continuous) => view.set_display(layout, continuous),
        Action::Page(typed) => {
            view.go_to_typed(&typed, labels);
        }
    }
}

fn enter_pressed(ui: &egui::Ui) -> bool {
    ui.input(|i| i.key_pressed(egui::Key::Enter))
}

fn icon_btn(ui: &mut egui::Ui, icon: &str, enabled: bool, tooltip: &str) -> bool {
    ui.add_enabled_ui(enabled, |ui| icons::button(ui, icon, 28.0, false, tooltip)).inner.clicked()
}

/// Icon + text button, as Acrobat's toolbar uses. Clicking either half fires.
fn icon_text_btn(ui: &mut egui::Ui, icon: &str, label: &str, selected: bool, enabled: bool, tooltip: &str) -> bool {
    let mut clicked = false;
    ui.add_enabled_ui(enabled, |ui| {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            if icons::button(ui, icon, 28.0, selected, tooltip).clicked() {
                clicked = true;
            }
            if ui.selectable_label(selected, label).clicked() {
                clicked = true;
            }
        });
    });
    clicked
}

/// A boxed, centred editable field. While focused its draft is kept in
/// egui temp data; when unfocused it always shows `current`, so navigation
/// and zoom changes elsewhere refresh it. Returns the response and the
/// text as typed this frame.
fn editable_field(ui: &mut egui::Ui, t: &Tokens, id: egui::Id, width: f32, current: &str) -> (egui::Response, String) {
    let mut typed = ui.data(|d| d.get_temp::<String>(id)).unwrap_or_else(|| current.to_owned());
    let edit = egui::TextEdit::singleline(&mut typed)
        .id(id)
        .align(egui::Align2::CENTER_CENTER)
        .font(medium(12.0))
        .text_color(t.text)
        .frame(egui::Frame::NONE)
        .margin(egui::Margin::symmetric(4, 2));
    let resp = egui::Frame::NONE
        .fill(t.field)
        .stroke(egui::Stroke::new(1.0, t.border))
        .corner_radius(egui::CornerRadius::same(4))
        .show(ui, |ui| ui.add_sized(egui::Vec2::new(width, 24.0), edit))
        .inner;
    if resp.has_focus() {
        ui.data_mut(|d| d.insert_temp(id, typed.clone()));
    } else {
        ui.data_mut(|d| d.remove::<String>(id));
    }
    (resp, typed)
}

pub fn show(app: &mut PdfCraftApp, ui: &mut egui::Ui) {
    let t = Tokens::get(ui.ctx());
    let Some(index) = app.active else { return };
    let Some(view) = app.views.get(index) else { return };
    let doc_id = view.id.0;

    // Snapshot everything the row needs before drawing, so the UI pass
    // borrows nothing mutable.
    let (page_count, current, zoom, fit, layout, continuous, rotation, has_back, has_forward, labels) = {
        let view = &app.views[index];
        let doc = app.session.get(view.id);
        let page_count = doc.map_or(0, |d| d.info.pages.len());
        let labels = doc.map_or_else(Vec::new, |d| d.info.pages.iter().map(|p| p.label.clone()).collect());
        (page_count, view.current, view.zoom, view.fit, view.layout, view.continuous, view.rotation, !view.back.is_empty(), !view.forward.is_empty(), labels)
    };
    let has_doc = page_count > 0;
    let page_id = egui::Id::new(format!("acrobat-toolbar-page-{doc_id}"));
    let zoom_id = egui::Id::new(format!("acrobat-toolbar-zoom-{doc_id}"));

    let mut action: Option<Action> = None;

    egui::Panel::top("acrobat-toolbar")
        .exact_size(36.0)
        .frame(egui::Frame::NONE.fill(t.chrome).stroke(egui::Stroke::new(1.0, t.divider)))
        .show(ui, |ui| {
            ui.horizontal_centered(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                ui.add_space(6.0);

                // History: Previous view / Next view (Acrobat's back/forward).
                if icon_btn(ui, "undo-2", has_back, "Previous view") {
                    action = Some(Action::Back);
                }
                if icon_btn(ui, "redo-2", has_forward, "Next view") {
                    action = Some(Action::Forward);
                }
                ui.separator();

                // Page navigation: First / Previous / Next / Last.
                if icon_btn(ui, "chevrons-left", has_doc && current > 0, "First page") {
                    action = Some(Action::First);
                }
                if icon_btn(ui, "chevron-left", has_doc && current > 0, "Previous page") {
                    action = Some(Action::Prev);
                }
                if icon_btn(ui, "chevron-right", has_doc && current + 1 < page_count, "Next page") {
                    action = Some(Action::Next);
                }
                if icon_btn(ui, "chevrons-right", has_doc && current + 1 < page_count, "Last page") {
                    action = Some(Action::Last);
                }
                ui.label(egui::RichText::new("Page").color(t.text_muted));
                let (page_resp, page_typed) = editable_field(ui, &t, page_id, 56.0, &format!("{}", current + 1));
                if page_resp.lost_focus() && enter_pressed(ui) {
                    action = Some(Action::Page(page_typed));
                }
                ui.label(egui::RichText::new(format!("of {}", page_count)).color(t.text_muted));

                ui.separator();

                // Zoom: −, slider, +, editable percentage.
                if icon_btn(ui, "zoom-out", has_doc, "Zoom out") {
                    action = Some(Action::ZoomOut);
                }
                let mut slider_zoom = (zoom * 100.0).clamp(8.0, 6400.0);
                let slider_resp = ui.add_sized(
                    egui::Vec2::new(140.0, 24.0),
                    egui::Slider::new(&mut slider_zoom, 8.0..=6400.0).logarithmic(true).suffix("%").show_value(true),
                );
                if slider_resp.changed() {
                    action = Some(Action::Zoom(slider_zoom / 100.0));
                }
                if icon_btn(ui, "zoom-in", has_doc, "Zoom in") {
                    action = Some(Action::ZoomIn);
                }
                let (zoom_resp, zoom_typed) = editable_field(ui, &t, zoom_id, 68.0, &format!("{:.0}%", zoom * 100.0));
                if zoom_resp.lost_focus() && enter_pressed(ui) && let Some(z) = DocView::parse_zoom_percent(&zoom_typed) {
                    action = Some(Action::Zoom(z));
                }

                ui.separator();

                // Fit Page / Fit Width / Actual Size (100%).
                if icon_text_btn(ui, "maximize", "Fit Page", fit == Fit::Page, has_doc, "Fit page in window") {
                    action = Some(Action::Fit(Fit::Page));
                }
                if icon_text_btn(ui, "maximize-2", "Fit Width", fit == Fit::Width, has_doc, "Fit page width to window") {
                    action = Some(Action::Fit(Fit::Width));
                }
                if icon_text_btn(ui, "square", "100%", fit == Fit::None && (zoom - 1.0).abs() < 0.005, has_doc, "Actual size (100%)") {
                    action = Some(Action::Zoom(1.0));
                }

                ui.separator();

                // Rotate the view (display only, never edits the PDF).
                if icon_text_btn(ui, "rotate-ccw", "Rotate CCW", false, has_doc, &format!("Rotate view counterclockwise (now {rotation}°)")) {
                    action = Some(Action::Rotate(false));
                }
                if icon_text_btn(ui, "rotate-cw", "Rotate CW", false, has_doc, &format!("Rotate view clockwise (now {rotation}°)")) {
                    action = Some(Action::Rotate(true));
                }

                ui.separator();

                // Page display: Single / Continuous / Two-Up.
                if icon_text_btn(ui, "file-text", "Single", layout == PageLayout::Single && !continuous, has_doc, "Single page") {
                    action = Some(Action::Display(PageLayout::Single, false));
                }
                if icon_text_btn(ui, "rows-3", "Continuous", layout == PageLayout::Single && continuous, has_doc, "Single page, continuous scrolling") {
                    action = Some(Action::Display(PageLayout::Single, true));
                }
                if icon_text_btn(ui, "columns-2", "Two-Up", layout == PageLayout::TwoUp, has_doc, "Two-page view") {
                    action = Some(Action::Display(PageLayout::TwoUp, true));
                }

                if rotation != 0 {
                    ui.label(egui::RichText::new(format!("{rotation}°")).color(t.text_faint));
                }
            });
            if let Some(action) = action {
                let view = &mut app.views[index];
                apply(view, action, &labels);
            }
        });
}
