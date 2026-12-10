use egui::{
    pos2, vec2, Align, Align2, Button, Color32, CornerRadius, FontId, Frame, Layout, Margin, Rect,
    RichText, Sense, Stroke, StrokeKind, TextEdit, Ui, ViewportCommand,
};
use std::path::PathBuf;

use crate::fs_engine::SortField;
use crate::i18n::tr;
use crate::state::{ActiveDialog, AetherApp, PaneLayout, ViewMode};
use crate::theme::MacPalette;

pub fn render_unified_header(app: &mut AetherApp, ctx: &egui::Context, p: &MacPalette) {
    let header_frame = Frame::NONE
        .fill(p.bg_titlebar)
        .inner_margin(Margin::symmetric(14, 8));

    egui::TopBottomPanel::top("macos_unified_header")
        .show_separator_line(false)
        .frame(header_frame)
        .show(ctx, |ui| {
            ui.spacing_mut().item_spacing.y = 6.0;

            // =================================================================
            // ROW 1: Draggable Toolbar (exact 28px height matching all pills!)
            // =================================================================
            let row1_rect = Rect::from_min_size(ui.cursor().min, vec2(ui.available_width(), 28.0));
            let drag_resp = ui.interact(
                row1_rect,
                egui::Id::new("titlebar_drag"),
                Sense::click_and_drag(),
            );
            if drag_resp.drag_started_by(egui::PointerButton::Primary) {
                ctx.send_viewport_cmd(ViewportCommand::StartDrag);
            }
            if drag_resp.double_clicked() {
                app.is_maximized = !app.is_maximized;
                ctx.send_viewport_cmd(ViewportCommand::Maximized(app.is_maximized));
            }

            ui.allocate_ui_with_layout(
                vec2(ui.available_width(), 28.0),
                Layout::left_to_right(Align::Center),
                |ui| {
                // 1. Back / Forward circular glass pill (Back exits active tool if open!)
                let tool_open = app.any_tool_open();
                let can_back = tool_open || app.current_tab().can_go_back();
                let can_fwd = !tool_open && app.current_tab().can_go_forward();

                Frame::NONE
                    .fill(p.bg_card)
                    .corner_radius(CornerRadius::same(14))
                    .inner_margin(Margin::symmetric(5, 3))
                    .stroke(Stroke::new(1.0_f32, p.border_subtle))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 2.0;
                            if nav_chevron_btn(ui, true, can_back, "Voltar (Alt+←)", p).clicked() {
                                if tool_open {
                                    app.close_all_tools();
                                } else {
                                    let h = app.show_hidden;
                                    app.current_tab_mut().go_back(h);
                                }
                            }
                            if nav_chevron_btn(ui, false, can_fwd, "Avançar (Alt+→)", p).clicked() {
                                let h = app.show_hidden;
                                app.current_tab_mut().go_forward(h);
                            }
                        });
                    });

                ui.add_space(10.0);

                let lang = app.lang();
                // 2. Current Folder Title (or Tool Name when a tool is open!)
                if app.smart_clean_open {
                    ui.label(
                        RichText::new(tr(lang, "Limpeza Inteligente", "Smart Clean"))
                            .strong()
                            .size(14.5)
                            .color(p.text_primary),
                    );
                } else if app.installed_open {
                    ui.label(
                        RichText::new(tr(lang, "Pacotes e Apps Instalados", "Installed Packages"))
                            .strong()
                            .size(14.5)
                            .color(p.text_primary),
                    );
                } else if app.disks_open {
                    ui.label(
                        RichText::new(tr(lang, "Utilitário de Disco", "Disk Utility"))
                            .strong()
                            .size(14.5)
                            .color(p.text_primary),
                    );
                } else if app.recovery_open {
                    ui.label(
                        RichText::new(tr(lang, "Recuperar Arquivos Apagados", "File Recovery"))
                            .strong()
                            .size(14.5)
                            .color(p.text_primary),
                    );
                } else {
                    let title = app.current_tab().title_with_config(&app.config);
                    let title_btn = ui
                        .add(
                            Button::new(
                                RichText::new(title)
                                    .strong()
                                    .size(14.5)
                                    .color(p.text_primary),
                            )
                            .fill(Color32::TRANSPARENT)
                            .stroke(Stroke::NONE),
                        )
                        .on_hover_text("Clique para digitar um caminho (Ctrl+L)");
                    if title_btn.clicked() {
                        let cur = app.current_tab().current_dir.to_string_lossy().to_string();
                        app.dialog = ActiveDialog::EditPath { input: cur };
                    }
                }

                // Right-aligned controls (hidden in Smart Clean / Installed for a clean header!)
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;

                    if !tool_open {
                        // Search pill ("Filtrar esta pasta") with drawn magnifying glass
                        let search_frame = Frame::NONE
                            .fill(p.bg_input)
                            .corner_radius(CornerRadius::same(14))
                            .inner_margin(Margin::symmetric(10, 4))
                            .stroke(Stroke::new(1.0_f32, p.border_subtle));

                        search_frame.show(ui, |ui| {
                            ui.set_height(20.0);
                            ui.horizontal_centered(|ui| {
                                let is_searching = app.current_tab().search_rx.is_some();
                                let query_non_empty = !app.current_tab().search_query.is_empty();

                                if query_non_empty {
                                    if ui
                                        .add(
                                            Button::new(
                                                RichText::new("×").size(13.0).color(p.text_muted),
                                            )
                                            .fill(Color32::TRANSPARENT)
                                            .frame(false),
                                        )
                                        .clicked()
                                    {
                                        app.current_tab_mut().clear_search();
                                    }
                                }

                                let show_hidden = app.show_hidden;
                                let should_focus = app.focus_search;
                                if should_focus {
                                    app.focus_search = false;
                                }
                                let tab = app.current_tab_mut();
                                let te = TextEdit::singleline(&mut tab.search_query)
                                    .id(egui::Id::new("aether_search_input"))
                                    .desired_width(150.0)
                                    .frame(false)
                                    .hint_text(if is_searching {
                                        tr(lang, "Buscando...", "Searching...")
                                    } else {
                                        tr(lang, "Filtrar esta pasta", "Filter this folder")
                                    });
                                let resp = ui.add(te);
                                if should_focus {
                                    resp.request_focus();
                                }
                                if resp.changed() {
                                    if tab.search_query.trim().is_empty() {
                                        tab.clear_search();
                                    } else if tab.search_query.trim().len() >= 2 {
                                        tab.trigger_deep_search(show_hidden, ctx);
                                    }
                                }

                                // Drawn magnifying glass icon
                                let (mr, _) =
                                    ui.allocate_exact_size(vec2(13.0, 13.0), Sense::hover());
                                let mc = mr.center() + vec2(-1.0, -1.0);
                                ui.painter()
                                    .circle_stroke(mc, 4.2, Stroke::new(1.3_f32, p.text_muted));
                                ui.painter().line_segment(
                                    [mc + vec2(3.0, 3.0), mc + vec2(6.0, 6.0)],
                                    Stroke::new(1.4_f32, p.text_muted),
                                );
                            });
                        });

                        // Layout Switcher segmented pill (1 | 2 | 3 | 4 panes)
                        draw_layout_switcher(app, ui, p);

                        // View Switcher segmented pill (Lista | Grade | Colunas)
                        draw_view_switcher(app, ui, p);

                        // Sort segmented pill (Nome | Tipo | Data)
                        draw_sort_switcher(app, ui, p);

                        // New folder pill (exact same Frame geometry -> 100% aligned!)
                        if toolbar_btn(
                            ui,
                            tr(lang, "+ Pasta", "+ Folder"),
                            false,
                            tr(lang, "Nova Pasta (Ctrl+Shift+N)", "New Folder (Ctrl+Shift+N)"),
                            68.0,
                            p,
                        )
                            .clicked()
                        {
                            let parent = app.current_tab().active_folder_for_actions();
                            app.dialog = ActiveDialog::NewFolder {
                                parent,
                                name: "Nova Pasta".into(),
                            };
                        }
                    }
                });
                },
            );

            // =================================================================
            // ROW 2: Multi-Tab Bar (only in Single layout with 2+ tabs, not in a tool view)
            // =================================================================
            let any_tool = app.any_tool_open();
            if !any_tool && app.layout == PaneLayout::Single && app.tabs.len() > 1 {
                ui.allocate_ui_with_layout(
                    vec2(ui.available_width(), 24.0),
                    Layout::left_to_right(Align::Center),
                    |ui| {
                        let mut switch_to = None;
                        let mut close_idx = None;
                        let tab_count = app.tabs.len();
                        let avail_w = (ui.available_width() - 34.0).max(120.0);
                        let each_w = (avail_w / tab_count as f32 - 4.0).max(90.0);

                        for idx in 0..tab_count {
                            let is_active = idx == app.active_tab;
                            let title = app.tabs[idx].title();
                            let fill = if is_active { p.bg_card } else { p.bg_content_alt };
                            let stroke = if is_active {
                                Stroke::new(1.0_f32, p.border_strong)
                            } else {
                                Stroke::new(1.0_f32, p.border_subtle)
                            };

                            let (rect, resp) =
                                ui.allocate_exact_size(vec2(each_w, 23.0), Sense::click());
                            ui.painter()
                                .rect_filled(rect, CornerRadius::same(11), fill);
                            ui.painter().rect_stroke(
                                rect,
                                CornerRadius::same(11),
                                stroke,
                                StrokeKind::Inside,
                            );
                            ui.painter().text(
                                rect.center(),
                                Align2::CENTER_CENTER,
                                title,
                                FontId::proportional(11.5),
                                if is_active {
                                    p.text_primary
                                } else {
                                    p.text_secondary
                                },
                            );
                            if resp.clicked() {
                                switch_to = Some(idx);
                            }
                            if resp.middle_clicked() {
                                close_idx = Some(idx);
                            }
                            if resp.hovered() || is_active {
                                let x_rect = Rect::from_center_size(
                                    pos2(rect.max.x - 13.0, rect.center().y),
                                    vec2(16.0, 16.0),
                                );
                                let x_resp = ui.interact(
                                    x_rect,
                                    egui::Id::new(("tab_x", idx)),
                                    Sense::click(),
                                );
                                ui.painter().text(
                                    x_rect.center(),
                                    Align2::CENTER_CENTER,
                                    "×",
                                    FontId::proportional(12.0),
                                    if x_resp.hovered() {
                                        p.text_primary
                                    } else {
                                        p.text_muted
                                    },
                                );
                                if x_resp.clicked() {
                                    close_idx = Some(idx);
                                }
                            }
                        }

                        // "+" circular button on far right
                        let (plus_rect, plus_resp) =
                            ui.allocate_exact_size(vec2(23.0, 23.0), Sense::click());
                        ui.painter().rect_filled(
                            plus_rect,
                            CornerRadius::same(11),
                            if plus_resp.hovered() {
                                p.bg_hover
                            } else {
                                p.bg_card
                            },
                        );
                        ui.painter().rect_stroke(
                            plus_rect,
                            CornerRadius::same(11),
                            Stroke::new(1.0_f32, p.border_subtle),
                            StrokeKind::Inside,
                        );
                        ui.painter().text(
                            pos2(plus_rect.center().x, plus_rect.center().y - 0.5),
                            Align2::CENTER_CENTER,
                            "+",
                            FontId::proportional(14.0),
                            p.text_secondary,
                        );
                        if plus_resp.on_hover_text("Nova Aba (Ctrl+T)").clicked() {
                            let dir = app.current_tab().current_dir.clone();
                            app.add_tab(dir);
                        }

                        if let Some(idx) = switch_to {
                            app.active_tab = idx;
                        }
                        if let Some(idx) = close_idx {
                            app.close_tab(idx);
                        }
                    },
                );
            }

            // =================================================================
            // ROW 3: Clean Full Path Breadcrumb Bar (hidden in tool views & Multi-Pane!)
            // =================================================================
            let mut nav_target: Option<PathBuf> = None;
            if !any_tool && app.layout == PaneLayout::Single {
                let cur_dir = app.current_tab().current_dir.clone();
                ui.allocate_ui_with_layout(
                    vec2(ui.available_width(), 22.0),
                    Layout::left_to_right(Align::Center),
                    |ui| {
                        let mut accum = PathBuf::new();
                        let mut crumbs: Vec<(String, PathBuf)> = Vec::new();
                        for comp in cur_dir.components() {
                            accum.push(comp.as_os_str());
                            let raw = comp.as_os_str().to_string_lossy().to_string();
                            if raw == "\\" || raw == "/" {
                                if let Some(last) = crumbs.last_mut() {
                                    last.1 = accum.clone();
                                }
                                continue;
                            }
                            crumbs.push((raw.trim_end_matches('\\').to_string(), accum.clone()));
                        }

                        let total = crumbs.len();
                        for (idx, (display, target)) in crumbs.into_iter().enumerate() {
                            let is_last = idx + 1 == total;
                            let text = if is_last {
                                RichText::new(display)
                                    .strong()
                                    .size(12.0)
                                    .color(p.text_primary)
                            } else {
                                RichText::new(display).size(12.0).color(p.text_muted)
                            };

                            if ui
                                .add(Button::new(text).fill(Color32::TRANSPARENT).frame(false))
                                .clicked()
                            {
                                nav_target = Some(target);
                            }
                            if !is_last {
                                ui.label(RichText::new("›").size(12.0).color(p.text_muted));
                            }
                        }

                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if ui
                                .add(
                                    Button::new(
                                        RichText::new(tr(
                                            app.lang(),
                                            "Ctrl+L para digitar caminho",
                                            "Ctrl+L to type path",
                                        ))
                                            .size(11.0)
                                            .color(p.text_muted),
                                    )
                                    .fill(Color32::TRANSPARENT)
                                    .frame(false),
                                )
                                .clicked()
                            {
                                let cur =
                                    app.current_tab().current_dir.to_string_lossy().to_string();
                                app.dialog = ActiveDialog::EditPath { input: cur };
                            }
                        });
                    },
                );
            }

            if let Some(target) = nav_target {
                let h = app.show_hidden;
                app.current_tab_mut().navigate_to(target, h);
            }
        });
}

fn nav_chevron_btn(
    ui: &mut Ui,
    is_left: bool,
    enabled: bool,
    tip: &str,
    p: &MacPalette,
) -> egui::Response {
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, resp) = ui.allocate_exact_size(vec2(22.0, 22.0), sense);
    if enabled && resp.hovered() {
        ui.painter()
            .rect_filled(rect, CornerRadius::same(11), p.bg_hover);
    }
    let col = if enabled {
        p.text_primary
    } else {
        p.text_muted
    };
    let c = rect.center();
    let dx = if is_left { 2.2_f32 } else { -2.2_f32 };
    let tip_x = if is_left { c.x - 2.2 } else { c.x + 2.2 };
    let stroke = Stroke::new(1.6_f32, col);
    ui.painter()
        .line_segment([pos2(tip_x + dx, c.y - 4.0), pos2(tip_x, c.y)], stroke);
    ui.painter()
        .line_segment([pos2(tip_x, c.y), pos2(tip_x + dx, c.y + 4.0)], stroke);
    resp.on_hover_text(tip)
}

fn toolbar_btn(
    ui: &mut Ui,
    label: &str,
    active: bool,
    tip: &str,
    fixed_w: f32,
    p: &MacPalette,
) -> egui::Response {
    let fill = if active { p.accent_soft } else { p.bg_card };
    let text_color = if active { p.accent } else { p.text_secondary };
    let inner_w = (fixed_w - 6.0).max(24.0);

    let frame = Frame::NONE
        .fill(fill)
        .corner_radius(CornerRadius::same(14))
        .inner_margin(Margin::same(3))
        .stroke(Stroke::new(1.0_f32, p.border_subtle));

    let ir = frame.show(ui, |ui| {
        ui.horizontal(|ui| {
            let (rect, resp) = ui.allocate_exact_size(vec2(inner_w, 22.0), Sense::click());
            if resp.hovered() {
                ui.painter()
                    .rect_filled(rect, CornerRadius::same(11), p.bg_hover);
            }
            ui.painter().text(
                rect.center(),
                Align2::CENTER_CENTER,
                label,
                FontId::proportional(11.5),
                text_color,
            );
            resp.on_hover_text(tip)
        })
        .inner
    });
    ir.inner
}

fn draw_sort_switcher(app: &mut AetherApp, ui: &mut Ui, p: &MacPalette) {
    let current = app.current_tab().sort.field;
    let mut new_field = None;

    Frame::NONE
        .fill(p.bg_input)
        .corner_radius(CornerRadius::same(14))
        .inner_margin(Margin::same(3))
        .stroke(Stroke::new(1.0_f32, p.border_subtle))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                let lang = app.lang();
                for (field, label) in [
                    (SortField::Modified, tr(lang, "Data", "Date")),
                    (SortField::Kind, tr(lang, "Tipo", "Kind")),
                    (SortField::Name, tr(lang, "Nome", "Name")),
                ] {
                    let sel = current == field;
                    let fill = if sel { p.bg_card } else { Color32::TRANSPARENT };
                    let col = if sel { p.text_primary } else { p.text_muted };
                    if ui
                        .add_sized(
                            vec2(44.0, 22.0),
                            Button::new(RichText::new(label).size(11.5).color(col))
                                .fill(fill)
                                .corner_radius(CornerRadius::same(11)),
                        )
                        .clicked()
                    {
                        new_field = Some(field);
                    }
                }
            });
        });

    if let Some(f) = new_field {
        let tab = app.current_tab_mut();
        if tab.sort.field == f {
            tab.sort.ascending = !tab.sort.ascending;
        } else {
            tab.sort.field = f;
            tab.sort.ascending = true;
        }
        let h = app.show_hidden;
        app.current_tab_mut().reload(h);
    }
}

fn draw_view_switcher(app: &mut AetherApp, ui: &mut Ui, p: &MacPalette) {
    let current = app.current_tab().view_mode;
    let frame = Frame::NONE
        .fill(p.bg_input)
        .corner_radius(CornerRadius::same(14))
        .inner_margin(Margin::same(3))
        .stroke(Stroke::new(1.0_f32, p.border_subtle));

    frame.show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            // Right-to-left parent reverses order -> displays [List | Grid | Columns] with crisp vector icons!
            for (mode, tip) in [
                (ViewMode::Columns, "Visualização em Colunas (Finder)"),
                (ViewMode::Grid, "Visualização em Grade (Cards)"),
                (ViewMode::List, "Visualização em Lista"),
            ] {
                let selected = current == mode;
                let (rect, resp) = ui.allocate_exact_size(vec2(28.0, 22.0), Sense::click());
                if selected {
                    ui.painter()
                        .rect_filled(rect, CornerRadius::same(10), p.bg_card);
                    ui.painter().rect_stroke(
                        rect,
                        CornerRadius::same(10),
                        Stroke::new(1.0_f32, p.border_strong),
                        StrokeKind::Inside,
                    );
                } else if resp.hovered() {
                    ui.painter()
                        .rect_filled(rect, CornerRadius::same(10), p.bg_hover);
                }

                let col = if selected {
                    p.text_primary
                } else {
                    p.text_muted
                };
                let c = rect.center();
                match mode {
                    ViewMode::List => {
                        for dy in [-3.5_f32, 0.0, 3.5] {
                            ui.painter().line_segment(
                                [pos2(c.x - 5.5, c.y + dy), pos2(c.x + 5.5, c.y + dy)],
                                Stroke::new(1.4_f32, col),
                            );
                        }
                    }
                    ViewMode::Grid => {
                        for dx in [-3.2_f32, 3.2] {
                            for dy in [-3.2_f32, 3.2] {
                                let sq = Rect::from_center_size(
                                    pos2(c.x + dx, c.y + dy),
                                    vec2(4.2, 4.2),
                                );
                                ui.painter().rect_stroke(
                                    sq,
                                    CornerRadius::same(1),
                                    Stroke::new(1.2_f32, col),
                                    StrokeKind::Inside,
                                );
                            }
                        }
                    }
                    ViewMode::Columns => {
                        let outer = Rect::from_center_size(c, vec2(12.0, 10.0));
                        ui.painter().rect_stroke(
                            outer,
                            CornerRadius::same(2),
                            Stroke::new(1.2_f32, col),
                            StrokeKind::Inside,
                        );
                        ui.painter().line_segment(
                            [pos2(c.x - 2.0, outer.min.y + 1.0), pos2(c.x - 2.0, outer.max.y - 1.0)],
                            Stroke::new(1.1_f32, col),
                        );
                        ui.painter().line_segment(
                            [pos2(c.x + 2.0, outer.min.y + 1.0), pos2(c.x + 2.0, outer.max.y - 1.0)],
                            Stroke::new(1.1_f32, col),
                        );
                    }
                }

                if resp.on_hover_text(tip).clicked() {
                    app.current_tab_mut().view_mode = mode;
                    app.config.set_view_mode(mode);
                    app.config.save();
                }
            }
        });
    });
}

fn draw_layout_switcher(app: &mut AetherApp, ui: &mut Ui, p: &MacPalette) {
    let current = app.layout;
    let mut next_layout = None;

    let frame = Frame::NONE
        .fill(p.bg_input)
        .corner_radius(CornerRadius::same(14))
        .inner_margin(Margin::same(3))
        .stroke(Stroke::new(1.0_f32, p.border_subtle));

    frame.show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            // Right-to-left parent reverses order -> displays [1 | 2 | 3 | 4] left-to-right
            for (layout, tip) in [
                (PaneLayout::Quad, "4 Painéis (Grade 2×2)"),
                (PaneLayout::Triple, "3 Painéis (Principal + 2 Empilhados)"),
                (PaneLayout::DualSplit, "2 Painéis (Lado a Lado)"),
                (PaneLayout::Single, "Painel Único"),
            ] {
                let selected = current == layout;
                let (rect, resp) = ui.allocate_exact_size(vec2(26.0, 22.0), Sense::click());
                if selected {
                    let bg = if layout == PaneLayout::Single {
                        p.bg_card
                    } else {
                        p.accent
                    };
                    ui.painter().rect_filled(rect, CornerRadius::same(10), bg);
                    if layout == PaneLayout::Single {
                        ui.painter().rect_stroke(
                            rect,
                            CornerRadius::same(10),
                            Stroke::new(1.0_f32, p.border_strong),
                            StrokeKind::Inside,
                        );
                    }
                } else if resp.hovered() {
                    ui.painter()
                        .rect_filled(rect, CornerRadius::same(10), p.bg_hover);
                }

                let col = if selected {
                    if layout != PaneLayout::Single {
                        Color32::WHITE
                    } else {
                        p.text_primary
                    }
                } else {
                    p.text_muted
                };
                let c = rect.center();
                let outer = Rect::from_center_size(c, vec2(12.0, 10.0));
                let st = Stroke::new(1.2_f32, col);
                ui.painter()
                    .rect_stroke(outer, CornerRadius::same(2), st, StrokeKind::Inside);

                match layout {
                    PaneLayout::Single => {}
                    PaneLayout::DualSplit => {
                        ui.painter().line_segment(
                            [pos2(c.x, outer.min.y + 1.0), pos2(c.x, outer.max.y - 1.0)],
                            Stroke::new(1.1_f32, col),
                        );
                    }
                    PaneLayout::Triple => {
                        ui.painter().line_segment(
                            [pos2(c.x, outer.min.y + 1.0), pos2(c.x, outer.max.y - 1.0)],
                            Stroke::new(1.1_f32, col),
                        );
                        ui.painter().line_segment(
                            [pos2(c.x, c.y), pos2(outer.max.x - 1.0, c.y)],
                            Stroke::new(1.1_f32, col),
                        );
                    }
                    PaneLayout::Quad => {
                        ui.painter().line_segment(
                            [pos2(c.x, outer.min.y + 1.0), pos2(c.x, outer.max.y - 1.0)],
                            Stroke::new(1.1_f32, col),
                        );
                        ui.painter().line_segment(
                            [pos2(outer.min.x + 1.0, c.y), pos2(outer.max.x - 1.0, c.y)],
                            Stroke::new(1.1_f32, col),
                        );
                    }
                }

                if resp.on_hover_text(tip).clicked() {
                    next_layout = Some(layout);
                }
            }
        });
    });

    if let Some(l) = next_layout {
        app.set_layout(l);
    }
}
