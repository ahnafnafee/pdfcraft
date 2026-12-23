//! Left Navigation Pane: Thumbnails / Bookmarks / Comments / Layers /
//! Pages / Attachments, as in Acrobat.
//!
//! Re-hosts `panels::right_panel` bodies on the left, as in Acrobat. The
//! body is `right_panel` itself — it already draws its own panel header
//! (title, count, tools, close) and its own vertical `ScrollArea`, so this
//! module must not wrap it in a second scroll area or invent a second body
//! header. This module only supplies:
//!
//! * the resizable left `Panel` (default 300 px, 200–520 px),
//! * a roomy navigation header (title + close) and a horizontally
//!   scrolling tab strip,
//! * the mapping from a navigation tab to the `RightPanel` that
//!   `panels::right_panel` renders for it, via `app.choose_right_panel`.
//!
//! State that is not `app.right` lives in egui persistent data under
//! `acrobat-nav-*` ids, so `show` can tell "the user closed the pane"
//! (e.g. with `right_panel`'s own close button) from "nothing was chosen
//! yet" (default to Thumbnails) and from "something else opened a panel"
//! (ribbon / menus / commands setting `app.right`).

use crate::theme::{self, Tokens};
use crate::{PdfCraftApp, RightPanel};

const DEFAULT_WIDTH: f32 = 300.0;
const MIN_WIDTH: f32 = 200.0;
const MAX_WIDTH: f32 = 520.0;
const HEADER_HEIGHT: f32 = 42.0;
const TAB_HEIGHT: f32 = 36.0;
const TAB_MIN_WIDTH: f32 = 104.0;

/// One navigation tab. `Thumbnails` and `Pages` are distinct Acrobat
/// tabs that both re-host the same `RightPanel::Pages` body (thumbnails
/// with a size control); the local tab index, not `app.right` alone,
/// decides which of the two is highlighted.
#[derive(Clone, Copy, PartialEq, Eq)]
struct NavTab {
    panel: RightPanel,
    label: &'static str,
}

const TABS: [NavTab; 6] = [
    NavTab { panel: RightPanel::Pages, label: "Thumbnails" },
    NavTab { panel: RightPanel::Bookmarks, label: "Bookmarks" },
    NavTab { panel: RightPanel::Comments, label: "Comments" },
    NavTab { panel: RightPanel::Layers, label: "Layers" },
    NavTab { panel: RightPanel::Pages, label: "Pages" },
    NavTab { panel: RightPanel::Attachments, label: "Attachments" },
];

fn disc(panel: RightPanel) -> usize {
    match panel {
        RightPanel::Comments => 0,
        RightPanel::Bookmarks => 1,
        RightPanel::Pages => 2,
        RightPanel::Fields => 3,
        RightPanel::Layers => 4,
        RightPanel::Attachments => 5,
        RightPanel::Signatures => 6,
        RightPanel::Accessibility => 7,
        RightPanel::Tags => 8,
        RightPanel::Search => 9,
        RightPanel::Compare => 10,
    }
}

#[allow(deprecated)]
fn get_bool(ctx: &egui::Context, id: &str, default: bool) -> bool {
    ctx.data(|d| d.get_temp::<bool>(egui::Id::new(id))).unwrap_or(default)
}

#[allow(deprecated)]
fn set_bool(ctx: &egui::Context, id: &str, value: bool) {
    ctx.data_mut(|d| d.insert_temp(egui::Id::new(id), value));
}

#[allow(deprecated)]
fn get_usize(ctx: &egui::Context, id: &str, default: usize) -> usize {
    ctx.data(|d| d.get_temp::<usize>(egui::Id::new(id))).unwrap_or(default)
}

#[allow(deprecated)]
fn set_usize(ctx: &egui::Context, id: &str, value: usize) {
    ctx.data_mut(|d| d.insert_temp(egui::Id::new(id), value));
}

pub fn show(app: &mut PdfCraftApp, ui: &mut egui::Ui) {
    let ctx = ui.ctx().clone();
    let t = Tokens::get(&ctx);

    // --- open / closed, tracked across frames -------------------------------
    // `app.right` going Some -> None means the pane was closed (our header
    // close, or `right_panel`'s own close); None -> Some means something
    // opened a panel (a tab, or ribbon/menus/commands). Remember both so a
    // closed pane stays closed instead of being re-defaulted every frame.
    let mut open = get_bool(&ctx, "acrobat-nav-open", true);
    let prev_right_some = get_bool(&ctx, "acrobat-nav-prev-right-some", false);
    let now_right_some = app.right.is_some();
    if now_right_some && !prev_right_some {
        open = true;
    } else if !now_right_some && prev_right_some {
        open = false;
    }
    if !open {
        set_bool(&ctx, "acrobat-nav-prev-right-some", now_right_some);
        return;
    }

    // --- default tab ---------------------------------------------------------
    // Acrobat's Navigation Pane is up when a document is open. Default to
    // Thumbnails only when nothing has chosen a panel yet; `choose_right_panel`
    // is the one entry point every other caller uses too.
    if app.right.is_none() {
        set_usize(&ctx, "acrobat-nav-tab", 0);
        app.choose_right_panel(Some(RightPanel::Pages));
    }

    // Local tab, synced when `app.right` changes from outside this module.
    let mut local_tab = get_usize(&ctx, "acrobat-nav-tab", 0).min(TABS.len() - 1);
    if let Some(panel) = app.right {
        let prev_disc = get_usize(&ctx, "acrobat-nav-prev-disc", usize::MAX);
        if disc(panel) != prev_disc {
            if let Some(i) = TABS.iter().position(|tab| tab.panel == panel) {
                local_tab = i;
            }
        }
    }

    // --- pane ----------------------------------------------------------------
    let (header_tab, header_close) = egui::Panel::left("acrobat-nav")
        .resizable(true)
        .default_size(DEFAULT_WIDTH)
        .min_size(MIN_WIDTH)
        .max_size(MAX_WIDTH)
        .frame(egui::Frame::NONE.fill(t.panel).stroke(egui::Stroke::new(1.0, t.divider)))
        .show(ui, |ui| {
            let mut clicked: Option<usize> = None;
            let mut close = false;
            // Panel::left's inner Ui is already top-down; do NOT wrap in
            // ui.vertical (a scope whose child min_rects collapse the
            // header/body to zero height in testing).
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("Navigation Pane").font(theme::semibold(14.0)));
                ui.add_space((ui.available_width() - 36.0).max(0.0));
                if crate::icons::button(ui, "x", 28.0, false, "Close Navigation Pane").clicked() {
                    close = true;
                }
            });
            ui.add_space(HEADER_HEIGHT - 28.0);
            ui.separator();
            // Tab strip: horizontally scrollable so all six tabs fit
            // at the 300 px default without shrinking into a cramped row.
            egui::ScrollArea::horizontal()
                .id_salt("acrobat-nav-tabs")
                .auto_shrink([true, true])
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 4.0;
                        ui.add_space(4.0);
                        for (i, tab) in TABS.iter().enumerate() {
                            let selected = local_tab == i && app.right == Some(tab.panel);
                            if nav_tab(ui, &t, tab.label, selected).clicked() {
                                clicked = Some(i);
                            }
                        }
                        ui.add_space(4.0);
                    });
                });
            ui.separator();
            // Body: exactly one scroll area — `right_panel`'s own. No
            // wrapping ScrollArea here (that was the double-scroll), and
            // no second body header: `right_panel` draws its title,
            // count, tools and close itself. Give it the full remaining
            // height explicitly.
            crate::panels::right_panel(app, ui);
            (clicked, close)
        })
        .inner;

    // --- apply header actions (after `right_panel` has borrowed `app`) ------
    if let Some(i) = header_tab {
        set_usize(&ctx, "acrobat-nav-tab", i);
        app.choose_right_panel(Some(TABS[i].panel));
    } else if header_close {
        app.choose_right_panel(None);
    }
    if let Some(panel) = app.right {
        set_usize(&ctx, "acrobat-nav-prev-disc", disc(panel));
    } else {
        set_usize(&ctx, "acrobat-nav-prev-disc", usize::MAX);
    }
    set_bool(&ctx, "acrobat-nav-prev-right-some", app.right.is_some());
    if header_close {
        set_bool(&ctx, "acrobat-nav-open", false);
    }
}

fn nav_tab(ui: &mut egui::Ui, t: &Tokens, label: &'static str, selected: bool) -> egui::Response {
    let font = if selected { theme::semibold(13.0) } else { theme::medium(13.0) };
    let text_color = if selected { t.accent_text } else { t.text };
    let mut button = egui::Button::new(egui::RichText::new(label).font(font).color(text_color))
        .min_size(egui::vec2(TAB_MIN_WIDTH, TAB_HEIGHT));
    if selected {
        button = button.fill(t.accent_soft).stroke(egui::Stroke::new(1.0, t.accent));
    }
    ui.add(button)
}
