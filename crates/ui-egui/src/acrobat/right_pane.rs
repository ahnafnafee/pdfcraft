//! Right Pane: Comments / Properties / Tools.
//!
//! Acrobat's right-hand docked pane. Drawn with `Panel::right`
//! (default 340 px, resizable) after the left Navigation Pane and
//! before `CentralPanel` (see the `acrobat::right_pane::show` call in
//! `app.rs`), so it reserves its own column and never overlaps the
//! nav pane or the status bar (which reserves the bottom strip after
//! it in `acrobat::show`).
//!
//! Each tab re-hosts an existing body, unchanged:
//! - Comments: `panels::right_panel` with `RightPanel::Comments`
//!   (its own header, ScrollArea and action handling). `app.right`
//!   is set to `Comments` only for the duration of that call and
//!   restored afterwards, so `nav_panes` (drawn first) keeps its own
//!   selection and the two panes never draw the same panel twice.
//! - Properties: `dialogs::properties_panel` — the
//!   `Dialog::Properties(PropsTab)` body extracted in `dialogs.rs`.
//! - Tools: `panels::left_panel` (All tools / tool detail), which
//!   reads `app.left` / `app.left_open`; a Close there closes this
//!   pane and re-arms `left_open` for the next opening.
//!
//! State lives in egui's `temp` store (like `dialog_about`'s tab),
//! not on `PdfCraftApp`, so no other workstream's struct layout
//! changes.

use crate::theme::Tokens;
use crate::{PdfCraftApp, PropsTab, RightPanel};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tab {
    #[default]
    Comments,
    Properties,
    Tools,
}

impl Tab {
    fn label(self) -> &'static str {
        match self {
            Self::Comments => "Comments",
            Self::Properties => "Properties",
            Self::Tools => "Tools",
        }
    }
}

/// Right-pane state, persisted per frame in egui's temp store.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct State {
    open: bool,
    tab: Tab,
    props_tab: PropsTab,
}

impl Default for State {
    fn default() -> Self {
        Self { open: true, tab: Tab::Comments, props_tab: PropsTab::Description }
    }
}

fn state_id() -> egui::Id {
    egui::Id::unique("acrobat-rightpane-state")
}

fn load(ui: &egui::Ui) -> State {
    ui.data_mut(|d| d.get_temp::<State>(state_id())).unwrap_or_default()
}

fn store(ui: &egui::Ui, state: State) {
    ui.data_mut(|d| d.insert_temp(state_id(), state));
}

pub fn show(app: &mut PdfCraftApp, ui: &mut egui::Ui) {
    if app.active.is_none() {
        return;
    }
    let mut state = load(ui);
    if !state.open {
        // Collapsed: a slim right-hand strip to reopen it. Still a
        // `Panel::right`, so the document area keeps its layout.
        let t = Tokens::get(ui.ctx());
        egui::Panel::right("acrobat-rightpane-toggle")
            .exact_size(36.0)
            .frame(egui::Frame::NONE.fill(t.chrome).stroke(egui::Stroke::new(1.0, t.divider)))
            .show(ui, |ui| {
                ui.vertical_centered(|ui| {
                    if ui.button("«").on_hover_text("Show Right Pane (Comments / Properties / Tools)").clicked() {
                        state.open = true;
                    }
                });
            });
        store(ui, state);
        return;
    }

    let t = Tokens::get(ui.ctx());
    let mut close = false;
    egui::Panel::right("acrobat-rightpane")
        .resizable(true)
        .default_size(340.0)
        .frame(egui::Frame::NONE.fill(t.panel).stroke(egui::Stroke::new(1.0, t.divider)))
        .show(ui, |ui| {
            // Header: tab strip + close.
            ui.horizontal(|ui| {
                for tab in [Tab::Comments, Tab::Properties, Tab::Tools] {
                    if crate::widgets::mode_tab(ui, tab.label(), state.tab == tab).clicked() {
                        state.tab = tab;
                    }
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("✕").on_hover_text("Close Right Pane").clicked() {
                        close = true;
                    }
                });
            });
            ui.separator();
            match state.tab {
                Tab::Comments => close = comments(app, ui),
                Tab::Properties => crate::dialogs::properties_panel(app, ui, &mut state.props_tab),
                Tab::Tools => close = tools(app, ui),
            }
        });
    if close {
        state.open = false;
    }
    store(ui, state);
}

/// Comments tab: `panels::right_panel` as `RightPanel::Comments`.
///
/// `right_panel` reads `app.right` and applies its own Close via
/// `choose_right_panel`. Save whatever `nav_panes` set this frame,
/// draw the Comments body, then restore — a Close inside the body
/// (detected as `app.right != Some(Comments)` afterwards) closes
/// this pane instead of stealing the nav pane's selection.
/// Returns whether the body's own Close was clicked.
fn comments(app: &mut PdfCraftApp, ui: &mut egui::Ui) -> bool {
    let previous = app.right;
    app.right = Some(RightPanel::Comments);
    crate::panels::right_panel(app, ui);
    let body_closed = app.right != Some(RightPanel::Comments);
    app.right = previous;
    body_closed
}

/// Tools tab: `panels::left_panel` (All tools / `tool_detail`).
/// Its header Close sets `app.left_open = false`; translate that
/// into closing this pane and re-arm `left_open` so the next
/// opening draws again.
/// Returns whether the body's own Close was clicked.
fn tools(app: &mut PdfCraftApp, ui: &mut egui::Ui) -> bool {
    app.left_open = true;
    crate::panels::left_panel(app, ui);
    if !app.left_open {
        app.left_open = true;
        true
    } else {
        false
    }
}
