//! Quick Tools ribbon: mode tabs on top, `TOOL_GROUPS` as proper ribbon
//! groups below — icon-over-label big buttons in a horizontal row, a group
//! label under each group, group separators, and one horizontal
//! `ScrollArea` so nothing is vertically crammed or truncated.
//!
//! Height budget (Acrobat Quick Tools): 144 px total = 32 px tab row +
//! 112 px ribbon body. Every group is exactly one body tall: the button
//! row (86 px) plus its 15 px group label. Sections flow horizontally
//! inside a group; groups flow horizontally inside the ScrollArea.
//!
//! Home and Tools are both `Mode::AllTools` (there is no separate Home
//! workspace in `app::Mode`); which of the two is highlighted when the
//! mode is AllTools is remembered in egui memory, set by the tab click.
//! Clicks are collected during the panel pass and dispatched after it,
//! so `app.switch_mode` / `app.run_command` never mutate `app` while a
//! nested `ui` closure borrows it.

use egui::{Align, Align2, Color32, CornerRadius, Layout, Rect, Sense, Stroke, UiBuilder, Vec2, vec2};
use pdfcraft_engine::catalog::{Availability, ToolGroup, ToolItem, TOOL_GROUPS};

use crate::theme::{self, Tokens};
use crate::{Mode, PdfCraftApp, icons};

const PANEL_H: f32 = 160.0;
const TAB_H: f32 = 32.0;
const BODY_H: f32 = 124.0;
/// Big ribbon button: icon on top, label under it (Acrobat style).
const BIG: Vec2 = vec2(96.0, 80.0);
fn active_tab_id() -> egui::Id {
    egui::Id::unique("acrobat-ribbon-active-tab")
}

const TABS: [(Mode, &str); 5] = [
    (Mode::AllTools, "Home"),
    (Mode::AllTools, "Tools"),
    (Mode::Edit, "Edit"),
    (Mode::Convert, "Convert"),
    (Mode::Sign, "E-Sign"),
];

pub fn show(app: &mut PdfCraftApp, ui: &mut egui::Ui) {
    let t = Tokens::get(ui.ctx());
    let active_tab = active_tab_index(ui, app);
    let mut clicked_tab: Option<usize> = None;
    let mut clicked_command: Option<&'static str> = None;

    egui::Panel::top("acrobat-ribbon")
        .exact_size(PANEL_H)
        .frame(egui::Frame::NONE.fill(t.chrome).stroke(egui::Stroke::new(1.0, t.divider)))
        .show(ui, |ui| {
            ui.vertical(|ui| {
                tab_row(ui, &t, active_tab, &mut clicked_tab);
                ui.separator();
                egui::ScrollArea::horizontal()
                    .id_salt("acrobat-ribbon-groups")
                    .auto_shrink([false, false])
                    .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysVisible)
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 2.0;
                            for group in TOOL_GROUPS {
                                ribbon_group(ui, &t, group, &mut clicked_command);
                            }
                        });
                    });
            });
        });

    if let Some(index) = clicked_tab {
        ui.ctx().data_mut(|d| d.insert_temp(active_tab_id(), index));
        app.switch_mode(TABS[index].0, true);
    } else if let Some(command) = clicked_command {
        app.run_command(command);
    }
}

/// Which tab is lit. Outside AllTools the mode decides; inside AllTools
/// the last Home/Tools click decides (default Home).
fn active_tab_index(ui: &egui::Ui, app: &PdfCraftApp) -> usize {
    match app.mode {
        Mode::Edit => 2,
        Mode::Convert => 3,
        Mode::Sign => 4,
        Mode::Read => 0,
        Mode::AllTools => ui.ctx().data(|d| d.get_temp::<usize>(active_tab_id())).unwrap_or(0).min(1),
    }
}

fn tab_row(ui: &mut egui::Ui, t: &Tokens, active: usize, clicked: &mut Option<usize>) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 2.0;
        for (index, (_, label)) in TABS.iter().enumerate() {
            let is_active = index == active;
            let font = if is_active { theme::semibold(13.5) } else { theme::medium(13.5) };
            let w = ui.fonts_mut(|f| f.layout_no_wrap((*label).to_owned(), font.clone(), t.text).size().x);
            let (rect, resp) = ui.allocate_exact_size(vec2(w + 22.0, TAB_H), Sense::click());
            resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Tab, ui.is_enabled(), is_active, label));
            if is_active {
                ui.painter().rect_filled(rect, CornerRadius::same(4), t.selected);
                let bar = Rect::from_min_max(rect.left_bottom() + vec2(8.0, -2.0), rect.right_bottom() - vec2(8.0, 0.0));
                ui.painter().rect_filled(bar, CornerRadius::same(1), t.accent);
            } else if resp.hovered() {
                ui.painter().rect_filled(rect, CornerRadius::same(4), t.hover);
            }
            ui.painter().text(
                rect.center(),
                Align2::CENTER_CENTER,
                label,
                font,
                if is_active { t.text } else { t.text_muted },
            );
            if theme::hand(resp).clicked() {
                *clicked = Some(index);
            }
        }
    });
}

fn group_bg(t: &Tokens) -> Color32 {
    t.chrome.lerp_to_gamma(t.pressed, 0.45)
}

fn group_width(group: &ToolGroup) -> f32 {
    let mut w = 12.0; // horizontal inner margin (6 + 6)
    for (i, section) in group.sections.iter().enumerate() {
        if i > 0 {
            w += 9.0; // add_space(4) + separator(1) + add_space(4)
        }
        let n = section.items.len() as f32;
        w += n * BIG.x + (n - 1.0).max(0.0) * 2.0;
    }
    w
}

fn ribbon_group(ui: &mut egui::Ui, t: &Tokens, group: &ToolGroup, clicked: &mut Option<&'static str>) {
    let (rect, _) = ui.allocate_exact_size(vec2(group_width(group), BODY_H), Sense::hover());
    ui.painter().rect(rect, CornerRadius::same(2), group_bg(t), Stroke::new(1.0, t.divider), egui::StrokeKind::Inside);
    ui.scope_builder(UiBuilder::new().max_rect(rect.shrink2(vec2(6.0, 4.0))).layout(Layout::top_down(Align::Center)), |ui| {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            for (i, section) in group.sections.iter().enumerate() {
                if i > 0 {
                    ui.add_space(4.0);
                    ui.separator();
                    ui.add_space(4.0);
                }
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 2.0;
                    for item in section.items {
                        big_button(ui, t, group, item, clicked);
                    }
                });
            }
        });
    });
    // Group label at the bottom of the group rect, painted directly so the
    // nested horizontal row can never push it under the toolbar below.
    ui.painter().text(
        rect.center_bottom() - vec2(0.0, 12.0),
        Align2::CENTER_CENTER,
        group.label,
        theme::semibold(12.0),
        t.text_muted,
    );
}

fn big_button(ui: &mut egui::Ui, t: &Tokens, group: &ToolGroup, item: &ToolItem, clicked: &mut Option<&'static str>) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(BIG, Sense::click());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, ui.is_enabled(), item.label));
    if resp.is_pointer_button_down_on() {
        ui.painter().rect_filled(rect, CornerRadius::same(6), t.pressed);
    } else if resp.hovered() {
        ui.painter().rect_filled(rect, CornerRadius::same(6), t.hover);
    }

    let ready = item.availability == Availability::Ready;
    let hue = Color32::from_rgb(group.hue[0], group.hue[1], group.hue[2]);
    let tint = if ready { hue } else { hue.lerp_to_gamma(t.text_faint, 0.45) };
    icons::paint(ui, Rect::from_center_size(rect.center_top() + vec2(0.0, 26.0), Vec2::splat(28.0)), item.icon, 28.0, tint);

    let mut job = egui::text::LayoutJob::simple(
        item.label.to_owned(),
        theme::medium(11.0),
        if ready { t.text } else { t.text_faint },
        BIG.x - 8.0,
    );
    job.halign = Align::Center;
    job.wrap.max_rows = 2;
    let galley = ui.fonts_mut(|f| f.layout_job(job));
    ui.painter().galley(rect.left_top() + vec2(4.0, 42.0), galley, if ready { t.text } else { t.text_faint });

    let note = match item.availability {
        Availability::Ready => String::new(),
        Availability::Planned(m) => format!("\nPlanned ({m})"),
        Availability::Provider => "\nProvider (off by default)".to_owned(),
    };
    let resp = theme::hand(resp).on_hover_text(format!("{}{}\n{}", item.label, note, item.command));
    if resp.clicked() {
        *clicked = Some(item.command);
    }
    resp
}
