use egui::{
    pos2, vec2, Align, Button, Color32, CornerRadius, Frame, Layout, Margin, Rect, RichText,
    ScrollArea, Sense, Stroke, StrokeKind, Ui,
};
use std::path::PathBuf;

use crate::archive::{
    find_7z_exe, find_7zfm_exe, is_archive_path, open_in_7zfm, spawn_compress_job,
    spawn_extract_job,
};
use crate::config::TagDef;
use crate::fs_engine::{delete_to_trash, format_size, format_time, FileEntry, FileKind, SortField};
use crate::i18n::tr;
use crate::icons::{
    paint_file_card_preview, paint_file_icon, paint_fileos_folder_card, paint_mini_ext_badge,
};
use crate::state::{ActiveDialog, AetherApp, ClipboardState, PaneLayout, ViewMode};
use crate::theme::MacPalette;
use crate::win_native::{open_in_terminal, open_with_default_app, reveal_in_windows_explorer};

enum ViewAction {
    None,
    Navigate(PathBuf),
    OpenFile(PathBuf),
    OpenTab(PathBuf),
    QuickLook(FileEntry),
    Pin(PathBuf),
    Copy(Vec<PathBuf>),
    Cut(Vec<PathBuf>),
    Paste(PathBuf),
    DropOnto {
        dest: PathBuf,
        is_copy: bool,
    },
    Rename(FileEntry),
    Delete(Vec<PathBuf>),
    NewFolder(PathBuf),
    CopyPath(PathBuf),
    OpenTerminal(PathBuf),
    RevealExplorer(PathBuf),
    SelectColumn(usize, FileEntry, bool),
    SetTag(PathBuf, Option<String>),
    OpenTagEditor,
    ExtractArchive {
        archive: PathBuf,
        dest_dir: PathBuf,
    },
    CompressArchive {
        sources: Vec<PathBuf>,
        out_archive: PathBuf,
    },
    Open7zFm(PathBuf),
}

pub fn render_main_view(app: &mut AetherApp, ctx: &egui::Context, p: &MacPalette) {
    if app.layout != PaneLayout::Single {
        render_multi_pane_view(app, ctx, p);
        return;
    }

    let mut action = ViewAction::None;

    let content_frame = Frame::NONE
        .fill(p.bg_content)
        .inner_margin(Margin::same(0));

    egui::CentralPanel::default()
        .frame(content_frame)
        .show(ctx, |ui| {
            render_active_tab_content(app, ui, ctx, p, &mut action);
        });

    execute_action(app, ctx, action);
}

fn render_active_tab_content(
    app: &mut AetherApp,
    ui: &mut Ui,
    ctx: &egui::Context,
    p: &MacPalette,
    action: &mut ViewAction,
) {
    if let Some(err) = app.current_tab().error_msg.clone() {
        ui.centered_and_justified(|ui| {
            ui.label(RichText::new(err).color(p.danger).size(14.0));
        });
        return;
    }

    let searching = !app.current_tab().search_query.trim().is_empty();
    let tag_filtering = app.current_tab().active_tag_filter.is_some();
    let view_mode = if searching || tag_filtering {
        ViewMode::List
    } else {
        app.current_tab().view_mode
    };

    match view_mode {
        ViewMode::Columns => render_columns_view(app, ui, ctx, p, action),
        ViewMode::List => render_list_view(app, ui, ctx, p, action, searching),
        ViewMode::Grid => render_grid_view(app, ui, ctx, p, action),
    }
}

fn render_multi_pane_view(app: &mut AetherApp, ctx: &egui::Context, p: &MacPalette) {
    let mut deferred_action: Option<(usize, ViewAction)> = None;
    let mut clicked_pane: Option<usize> = None;

    let content_frame = Frame::NONE
        .fill(p.bg_content)
        .inner_margin(Margin::symmetric(10, 4));

    egui::CentralPanel::default()
        .frame(content_frame)
        .show(ctx, |ui| {
            let full = ui.available_rect_before_wrap();
            let gap = 8.0_f32;
            let layout = app.layout;

            match layout {
                PaneLayout::Single => {}
                PaneLayout::DualSplit => {
                    let left_w = ((full.width() - gap) * app.split_h).clamp(200.0, (full.width() - gap - 200.0).max(200.0));
                    let left_rect = Rect::from_min_size(full.min, vec2(left_w, full.height()));
                    let div_rect = Rect::from_min_size(pos2(left_rect.max.x, full.min.y), vec2(gap, full.height()));
                    let right_rect = Rect::from_min_max(pos2(div_rect.max.x, full.min.y), full.max);

                    render_single_pane_box(app, ui, ctx, p, left_rect, 0, &mut clicked_pane, &mut deferred_action);
                    handle_v_splitter(ui, div_rect, "split_h_dual", full.width() - gap, &mut app.split_h, p);
                    render_single_pane_box(app, ui, ctx, p, right_rect, 1, &mut clicked_pane, &mut deferred_action);
                }
                PaneLayout::Triple => {
                    let left_w = ((full.width() - gap) * app.split_h).clamp(220.0, (full.width() - gap - 240.0).max(220.0));
                    let left_rect = Rect::from_min_size(full.min, vec2(left_w, full.height()));
                    let v_div_rect = Rect::from_min_size(pos2(left_rect.max.x, full.min.y), vec2(gap, full.height()));
                    let right_full = Rect::from_min_max(pos2(v_div_rect.max.x, full.min.y), full.max);

                    let top_h = ((right_full.height() - gap) * app.split_v_right).clamp(140.0, (right_full.height() - gap - 140.0).max(140.0));
                    let top_right = Rect::from_min_size(right_full.min, vec2(right_full.width(), top_h));
                    let h_div_rect = Rect::from_min_size(pos2(right_full.min.x, top_right.max.y), vec2(right_full.width(), gap));
                    let bot_right = Rect::from_min_max(pos2(right_full.min.x, h_div_rect.max.y), right_full.max);

                    render_single_pane_box(app, ui, ctx, p, left_rect, 0, &mut clicked_pane, &mut deferred_action);
                    handle_v_splitter(ui, v_div_rect, "split_h_triple", full.width() - gap, &mut app.split_h, p);
                    render_single_pane_box(app, ui, ctx, p, top_right, 1, &mut clicked_pane, &mut deferred_action);
                    handle_h_splitter(ui, h_div_rect, "split_vr_triple", right_full.height() - gap, &mut app.split_v_right, p);
                    render_single_pane_box(app, ui, ctx, p, bot_right, 2, &mut clicked_pane, &mut deferred_action);
                }
                PaneLayout::Quad => {
                    let left_w = ((full.width() - gap) * app.split_h).clamp(200.0, (full.width() - gap - 200.0).max(200.0));
                    let left_full = Rect::from_min_size(full.min, vec2(left_w, full.height()));
                    let v_div_rect = Rect::from_min_size(pos2(left_full.max.x, full.min.y), vec2(gap, full.height()));
                    let right_full = Rect::from_min_max(pos2(v_div_rect.max.x, full.min.y), full.max);

                    let tl_h = ((left_full.height() - gap) * app.split_v_left).clamp(140.0, (left_full.height() - gap - 140.0).max(140.0));
                    let top_left = Rect::from_min_size(left_full.min, vec2(left_full.width(), tl_h));
                    let hl_div = Rect::from_min_size(pos2(left_full.min.x, top_left.max.y), vec2(left_full.width(), gap));
                    let bot_left = Rect::from_min_max(pos2(left_full.min.x, hl_div.max.y), left_full.max);

                    let tr_h = ((right_full.height() - gap) * app.split_v_right).clamp(140.0, (right_full.height() - gap - 140.0).max(140.0));
                    let top_right = Rect::from_min_size(right_full.min, vec2(right_full.width(), tr_h));
                    let hr_div = Rect::from_min_size(pos2(right_full.min.x, top_right.max.y), vec2(right_full.width(), gap));
                    let bot_right = Rect::from_min_max(pos2(right_full.min.x, hr_div.max.y), right_full.max);

                    render_single_pane_box(app, ui, ctx, p, top_left, 0, &mut clicked_pane, &mut deferred_action);
                    handle_h_splitter(ui, hl_div, "split_vl_quad", left_full.height() - gap, &mut app.split_v_left, p);
                    render_single_pane_box(app, ui, ctx, p, bot_left, 3, &mut clicked_pane, &mut deferred_action);
                    handle_v_splitter(ui, v_div_rect, "split_h_quad", full.width() - gap, &mut app.split_h, p);
                    render_single_pane_box(app, ui, ctx, p, top_right, 1, &mut clicked_pane, &mut deferred_action);
                    handle_h_splitter(ui, hr_div, "split_vr_quad", right_full.height() - gap, &mut app.split_v_right, p);
                    render_single_pane_box(app, ui, ctx, p, bot_right, 2, &mut clicked_pane, &mut deferred_action);
                }
            }
        });

    if let Some(idx) = clicked_pane {
        app.active_pane = idx;
    }
    if let Some((pane_idx, action)) = deferred_action {
        let prev = app.active_pane;
        app.active_pane = pane_idx;
        execute_action(app, ctx, action);
        if clicked_pane.is_none() {
            app.active_pane = prev;
        }
    }
}

fn handle_v_splitter(
    ui: &mut Ui,
    rect: Rect,
    id: &str,
    total_w: f32,
    ratio: &mut f32,
    p: &MacPalette,
) {
    let resp = ui.interact(rect, egui::Id::new(id), Sense::drag());
    if resp.hovered() || resp.dragged() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
        ui.painter().line_segment(
            [pos2(rect.center().x, rect.min.y + 12.0), pos2(rect.center().x, rect.max.y - 12.0)],
            Stroke::new(2.0_f32, p.accent),
        );
    }
    if resp.dragged() && total_w > 1.0 {
        *ratio = (*ratio + resp.drag_delta().x / total_w).clamp(0.24, 0.76);
    }
}

fn handle_h_splitter(
    ui: &mut Ui,
    rect: Rect,
    id: &str,
    total_h: f32,
    ratio: &mut f32,
    p: &MacPalette,
) {
    let resp = ui.interact(rect, egui::Id::new(id), Sense::drag());
    if resp.hovered() || resp.dragged() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeVertical);
        ui.painter().line_segment(
            [pos2(rect.min.x + 12.0, rect.center().y), pos2(rect.max.x - 12.0, rect.center().y)],
            Stroke::new(2.0_f32, p.accent),
        );
    }
    if resp.dragged() && total_h > 1.0 {
        *ratio = (*ratio + resp.drag_delta().y / total_h).clamp(0.24, 0.76);
    }
}

fn render_single_pane_box(
    app: &mut AetherApp,
    ui: &mut Ui,
    ctx: &egui::Context,
    p: &MacPalette,
    rect: Rect,
    pane_idx: usize,
    clicked_pane: &mut Option<usize>,
    deferred_action: &mut Option<(usize, ViewAction)>,
) {
    if pane_idx >= app.panes.len() {
        return;
    }
    let is_active = app.active_pane == pane_idx;
    let is_dragging = app.dragging_paths.is_some();
    let pointer_pos = ctx.input(|i| i.pointer.interact_pos());
    let pointer_in_pane = pointer_pos.map(|pos| rect.contains(pos)).unwrap_or(false);
    let pointer_pressed = ctx.input(|i| i.pointer.any_pressed());
    let pointer_released = ctx.input(|i| i.pointer.any_released());
    let ctrl_held = ctx.input(|i| i.modifiers.ctrl);

    if pointer_pressed && pointer_in_pane {
        *clicked_pane = Some(pane_idx);
    }

    // Pane container card (FileOS style: subtle border when inactive, crisp accent border when active or drag-hover!)
    let border_stroke = if is_dragging && pointer_in_pane {
        Stroke::new(1.8_f32, p.accent)
    } else if is_active {
        Stroke::new(1.4_f32, p.accent)
    } else {
        Stroke::new(1.0_f32, p.border_subtle)
    };
    ui.painter()
        .rect_filled(rect, CornerRadius::same(12), p.bg_content);

    // Temporarily point active_pane at pane_idx so all views/helpers render THIS pane
    let saved_active = app.active_pane;
    app.active_pane = pane_idx;

    let mut local_action = ViewAction::None;
    let pane_dir = app.current_tab().current_dir.clone();
    let item_count = app.current_tab().visible_entries(&app.config).len();
    let sel_count = app.current_tab().selected.len();
    let free_space = app
        .drive_for_path(&pane_dir)
        .map(|d| format!("{} disponíveis", format_size(d.free_bytes)))
        .unwrap_or_default();

    let header_h = 28.0_f32;
    let footer_h = 24.0_f32;
    let header_rect = Rect::from_min_size(rect.min, vec2(rect.width(), header_h));
    let footer_rect = Rect::from_min_size(
        pos2(rect.min.x, rect.max.y - footer_h),
        vec2(rect.width(), footer_h),
    );
    let body_rect = Rect::from_min_max(
        pos2(rect.min.x + 1.0, header_rect.max.y),
        pos2(rect.max.x - 1.0, footer_rect.min.y),
    );

    // 1. Mini Breadcrumb Bar at top of pane
    let mut nav_target: Option<PathBuf> = None;
    let mut header_ui = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(header_rect.shrink2(vec2(10.0, 2.0)))
            .layout(Layout::left_to_right(Align::Center))
            .id_salt(("pane_header", pane_idx)),
    );
    render_pane_mini_breadcrumbs(&mut header_ui, &pane_dir, is_active, p, &mut nav_target);
    if let Some(target) = nav_target {
        local_action = ViewAction::Navigate(target);
    }

    // Subtle divider below mini breadcrumb
    ui.painter().line_segment(
        [
            pos2(rect.min.x + 10.0, header_rect.max.y),
            pos2(rect.max.x - 10.0, header_rect.max.y),
        ],
        Stroke::new(1.0_f32, p.border_subtle),
    );

    // 2. Pane Content Body (Grid / List / Columns)
    let mut body_ui = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(body_rect)
            .layout(Layout::top_down(Align::LEFT))
            .id_salt(("pane_body", pane_idx)),
    );
    body_ui.set_clip_rect(body_rect);
    render_active_tab_content(app, &mut body_ui, ctx, p, &mut local_action);

    // 3. Mini Footer Bar at bottom of pane
    ui.painter().line_segment(
        [
            pos2(rect.min.x + 10.0, footer_rect.min.y),
            pos2(rect.max.x - 10.0, footer_rect.min.y),
        ],
        Stroke::new(1.0_f32, p.border_subtle),
    );
    let mut footer_ui = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(footer_rect.shrink2(vec2(10.0, 2.0)))
            .layout(Layout::left_to_right(Align::Center))
            .id_salt(("pane_footer", pane_idx)),
    );
    let mut parts = Vec::new();
    if sel_count > 0 && is_active {
        parts.push(format!("{} sel.", sel_count));
    }
    parts.push(format!("{} itens", item_count));
    if !free_space.is_empty() {
        parts.push(free_space);
    }
    footer_ui.label(
        RichText::new(parts.join("  •  "))
            .size(10.5)
            .color(p.text_muted),
    );

    // Restore active_pane
    app.active_pane = saved_active;

    // 4. Whole-pane drop target (drop anywhere into this pane's folder!)
    if is_dragging && pointer_in_pane && pointer_released && matches!(local_action, ViewAction::None)
    {
        local_action = ViewAction::DropOnto {
            dest: pane_dir,
            is_copy: ctrl_held,
        };
    }

    // 5. Draw crisp outer border on top so nothing clips it
    ui.painter()
        .rect_stroke(rect, CornerRadius::same(12), border_stroke, StrokeKind::Inside);

    if !matches!(local_action, ViewAction::None) {
        *deferred_action = Some((pane_idx, local_action));
    }
}

fn render_pane_mini_breadcrumbs(
    ui: &mut Ui,
    cur_dir: &std::path::Path,
    is_active: bool,
    p: &MacPalette,
    nav_target: &mut Option<PathBuf>,
) {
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

    // Show last 4 segments if path is deep so it fits neatly in compact panes
    let skip = crumbs.len().saturating_sub(4);
    let total = crumbs.len();
    for (idx, (display, target)) in crumbs.into_iter().enumerate().skip(skip) {
        let is_last = idx + 1 == total;
        let text = if is_last {
            RichText::new(display)
                .strong()
                .size(11.5)
                .color(if is_active {
                    p.text_primary
                } else {
                    p.text_secondary
                })
        } else {
            RichText::new(display).size(11.5).color(p.text_muted)
        };
        if ui
            .add(Button::new(text).fill(Color32::TRANSPARENT).frame(false))
            .clicked()
        {
            *nav_target = Some(target);
        }
        if !is_last {
            ui.label(RichText::new("›").size(11.0).color(p.text_muted));
        }
    }
}

fn render_columns_view(
    app: &mut AetherApp,
    ui: &mut Ui,
    ctx: &egui::Context,
    p: &MacPalette,
    action: &mut ViewAction,
) {
    let columns_snapshot = app.current_tab().columns.clone();
    // Ensure every column has a stored width
    {
        let widths = &mut app.current_tab_mut().column_widths;
        while widths.len() < columns_snapshot.len() {
            widths.push(244.0);
        }
    }
    let col_widths_snapshot = app.current_tab().column_widths.clone();
    let inspector_width = app.current_tab().inspector_width;

    let selected_set = app.current_tab().selected.clone();
    let selected_file = app
        .current_tab()
        .selected_entry(&app.config)
        .filter(|e| !e.is_dir);
    let is_dragging = app.dragging_paths.is_some();
    let pointer_released = ctx.input(|i| i.pointer.any_released());
    let ctrl_held = ctx.input(|i| i.modifiers.ctrl);
    let shift_held = ctx.input(|i| i.modifiers.shift);

    let mut resize_col_delta: Option<(usize, f32, bool)> = None;
    let mut autofit_col: Option<usize> = None;
    let mut resize_inspector_delta: Option<f32> = None;

    ScrollArea::horizontal()
        .id_salt("miller_h_scroll")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                let avail_h = ui.available_height();

                for (col_idx, col) in columns_snapshot.iter().enumerate() {
                    let col_width = col_widths_snapshot
                        .get(col_idx)
                        .copied()
                        .unwrap_or(244.0)
                        .clamp(150.0, 560.0);

                    let col_frame = Frame::NONE
                        .fill(p.bg_content)
                        .inner_margin(Margin::symmetric(6, 6));

                    let col_h = (avail_h - 14.0).max(120.0);

                    col_frame.show(ui, |ui| {
                        ui.vertical(|ui| {
                            ui.set_width(col_width);
                            ui.set_min_height(col_h);
                            ui.spacing_mut().item_spacing.y = 2.0;

                            ScrollArea::vertical()
                                .id_salt(("miller_col", col_idx, &col.dir))
                                .max_height(col_h)
                                .auto_shrink([false, false])
                                .show(ui, |ui| {
                                    ui.vertical(|ui| {
                                        ui.spacing_mut().item_spacing.y = 2.0;
                                        let row_w = (col_width - 8.0).max(130.0);

                                        if col.entries.is_empty() {
                                            ui.add_space(24.0);
                                            ui.vertical_centered(|ui| {
                                                ui.label(
                                                    RichText::new("Pasta vazia")
                                                        .size(12.0)
                                                        .color(p.text_muted),
                                                );
                                            });
                                        }

                                        for entry in &col.entries {
                                            let is_sel = col.selected.as_ref() == Some(&entry.path)
                                                || selected_set.contains(&entry.path);
                                            let (rect, resp) = ui.allocate_exact_size(
                                                vec2(row_w, 26.0),
                                                Sense::click_and_drag(),
                                            );

                                            if is_sel {
                                                let bg = if col_idx + 1 == columns_snapshot.len()
                                                    || !entry.is_dir
                                                    || selected_set.len() > 1
                                                {
                                                    p.bg_selected
                                                } else {
                                                    p.bg_selected_unfocused
                                                };
                                                ui.painter().rect_filled(
                                                    rect,
                                                    CornerRadius::same(6),
                                                    bg,
                                                );
                                            } else if resp.hovered() {
                                                ui.painter().rect_filled(
                                                    rect,
                                                    CornerRadius::same(6),
                                                    p.bg_hover,
                                                );
                                            }

                                            // Drop target ring on folders
                                            if is_dragging && entry.is_dir && resp.hovered() {
                                                ui.painter().rect_stroke(
                                                    rect,
                                                    CornerRadius::same(6),
                                                    Stroke::new(1.5_f32, p.accent),
                                                    StrokeKind::Inside,
                                                );
                                                if pointer_released {
                                                    *action = ViewAction::DropOnto {
                                                        dest: entry.path.clone(),
                                                        is_copy: ctrl_held,
                                                    };
                                                }
                                            }

                                            let icon_rect = Rect::from_min_size(
                                                rect.min + vec2(6.0, 4.0),
                                                vec2(18.0, 18.0),
                                            );
                                            paint_file_icon(ui.painter(), icon_rect, entry.kind, p);

                                            let text_color = if is_sel
                                                && (col_idx + 1 == columns_snapshot.len()
                                                    || !entry.is_dir
                                                    || selected_set.len() > 1)
                                            {
                                                p.text_on_accent
                                            } else if entry.is_hidden {
                                                p.text_muted
                                            } else {
                                                p.text_primary
                                            };

                                            let tag_opt = app.config.tag_for_path(&entry.path).cloned();
                                            let reserved = if tag_opt.is_some() { 68.0 } else { 52.0 };
                                            let max_chars =
                                                (((row_w - reserved) / 7.0).floor() as usize).max(10);
                                            let display_name = truncate_name(&entry.display_name(app.config.show_extensions), max_chars);
                                            ui.painter().text(
                                                pos2(rect.min.x + 29.0, rect.center().y),
                                                egui::Align2::LEFT_CENTER,
                                                display_name,
                                                egui::FontId::proportional(12.5),
                                                text_color,
                                            );

                                            if let Some(tag) = &tag_opt {
                                                let dot_x = if entry.is_dir {
                                                    rect.max.x - 22.0
                                                } else {
                                                    rect.max.x - 10.0
                                                };
                                                ui.painter().circle_filled(
                                                    pos2(dot_x, rect.center().y),
                                                    4.0,
                                                    tag.color(),
                                                );
                                            }

                                            if entry.is_dir {
                                                ui.painter().text(
                                                    pos2(rect.max.x - 10.0, rect.center().y),
                                                    egui::Align2::CENTER_CENTER,
                                                    "›",
                                                    egui::FontId::proportional(14.0),
                                                    if is_sel { text_color } else { p.text_muted },
                                                );
                                            }

                                            if resp.drag_started() {
                                                start_drag_from_item(app, &entry.path);
                                            }
                                            if resp.clicked() {
                                                *action = ViewAction::SelectColumn(
                                                    col_idx,
                                                    entry.clone(),
                                                    ctrl_held,
                                                );
                                            }
                                            if resp.double_clicked() {
                                                if entry.is_dir {
                                                    *action =
                                                        ViewAction::Navigate(entry.path.clone());
                                                } else {
                                                    *action =
                                                        ViewAction::OpenFile(entry.path.clone());
                                                }
                                            }

                                            let batch = batch_for_context(
                                                &selected_set,
                                                &entry.path,
                                            );
                                            attach_item_context_menu(
                                                &resp,
                                                entry,
                                                &col.dir,
                                                &batch,
                                                app.clipboard.is_some(),
                                                tag_opt.as_ref().map(|t| t.id.as_str()),
                                                &app.config.tag_defs,
                                                action,
                                            );
                                        }
                                    });
                                });
                        });
                    });

                    // Draggable vertical resize divider between columns (macOS Finder style)
                    let (div_rect, div_resp) = ui.allocate_exact_size(
                        vec2(6.0, avail_h.max(120.0)),
                        Sense::click_and_drag(),
                    );
                    let active_div = div_resp.hovered() || div_resp.dragged();
                    if active_div {
                        ctx.set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
                    }
                    let line_x = div_rect.center().x;
                    let line_color = if active_div {
                        p.accent
                    } else {
                        p.border_subtle
                    };
                    let line_w = if active_div { 2.0_f32 } else { 1.0_f32 };
                    ui.painter().line_segment(
                        [pos2(line_x, div_rect.min.y), pos2(line_x, div_rect.max.y)],
                        Stroke::new(line_w, line_color),
                    );
                    if div_resp.dragged() {
                        let dx = div_resp.drag_delta().x;
                        if dx.abs() > 0.01 {
                            resize_col_delta = Some((col_idx, dx, shift_held));
                        }
                    }
                    if div_resp.double_clicked() {
                        autofit_col = Some(col_idx);
                    }
                    div_resp.on_hover_text(
                        "Arraste para redimensionar • Shift+Arraste: todas • Duplo clique: autoajustar",
                    );
                }

                // Rightmost macOS Inspector/Preview column when a file is selected
                if let Some(entry) = selected_file {
                    let insp_w = inspector_width.clamp(210.0, 520.0);
                    let inspector_frame = Frame::NONE
                        .fill(p.bg_content_alt)
                        .inner_margin(Margin::symmetric(18, 20));

                    inspector_frame.show(ui, |ui| {
                        ui.vertical(|ui| {
                            ui.set_width(insp_w);
                            ui.set_min_height((avail_h - 42.0).max(120.0));
                            ui.vertical_centered(|ui| {
                                if entry.kind == FileKind::Image {
                                    if let Some(tex) =
                                        app.preview.get_or_request_thumbnail(&entry.path, ctx)
                                    {
                                        let sz = fit_size(
                                            tex.size_vec2(),
                                            vec2((insp_w - 36.0).max(140.0), 170.0),
                                        );
                                        ui.add(
                                            egui::Image::new(tex)
                                                .fit_to_exact_size(sz)
                                                .corner_radius(CornerRadius::same(8)),
                                        );
                                    } else {
                                        let (r, _) =
                                            ui.allocate_exact_size(vec2(84.0, 84.0), Sense::hover());
                                        paint_file_icon(ui.painter(), r, entry.kind, p);
                                    }
                                } else {
                                    let (r, _) =
                                        ui.allocate_exact_size(vec2(84.0, 84.0), Sense::hover());
                                    paint_file_icon(ui.painter(), r, entry.kind, p);
                                }

                                ui.add_space(12.0);
                                ui.label(
                                    RichText::new(&entry.name)
                                        .strong()
                                        .size(14.0)
                                        .color(p.text_primary),
                                );
                                ui.label(
                                    RichText::new(format!(
                                        "{} • {}",
                                        entry.kind.label_pt(),
                                        format_size(entry.size)
                                    ))
                                    .size(12.0)
                                    .color(p.text_secondary),
                                );
                                ui.add_space(14.0);

                                ui.horizontal(|ui| {
                                    if ui
                                        .add(
                                            Button::new(
                                                RichText::new("Abrir").color(p.text_on_accent),
                                            )
                                            .fill(p.accent)
                                            .corner_radius(CornerRadius::same(7)),
                                        )
                                        .clicked()
                                    {
                                        *action = ViewAction::OpenFile(entry.path.clone());
                                    }
                                    if ui
                                        .add(
                                            Button::new(
                                                RichText::new("Quick Look").color(p.text_primary),
                                            )
                                            .fill(p.bg_card)
                                            .corner_radius(CornerRadius::same(7)),
                                        )
                                        .clicked()
                                    {
                                        *action = ViewAction::QuickLook(entry.clone());
                                    }
                                });

                                ui.add_space(16.0);
                                ui.separator();
                                ui.add_space(8.0);
                            });

                            ui.with_layout(Layout::top_down(Align::LEFT), |ui| {
                                meta_row(ui, "Tipo", entry.kind.label_pt(), p);
                                meta_row(ui, "Tamanho", &format_size(entry.size), p);
                                meta_row(ui, "Modificado", &format_time(entry.modified), p);
                                if !entry.ext.is_empty() {
                                    meta_row(ui, "Extensão", &entry.ext, p);
                                }
                                if let Some(tag) = app.config.tag_for_path(&entry.path) {
                                    meta_row(ui, "Etiqueta", &tag.label, p);
                                }
                            });
                        });
                    });

                    // Right divider for resizing the Inspector column
                    let (idiv_rect, idiv_resp) = ui.allocate_exact_size(
                        vec2(6.0, avail_h.max(120.0)),
                        Sense::drag(),
                    );
                    let active_idiv = idiv_resp.hovered() || idiv_resp.dragged();
                    if active_idiv {
                        ctx.set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
                    }
                    ui.painter().line_segment(
                        [
                            pos2(idiv_rect.center().x, idiv_rect.min.y),
                            pos2(idiv_rect.center().x, idiv_rect.max.y),
                        ],
                        Stroke::new(
                            if active_idiv { 2.0_f32 } else { 1.0_f32 },
                            if active_idiv {
                                p.accent
                            } else {
                                p.border_subtle
                            },
                        ),
                    );
                    if idiv_resp.dragged() {
                        let dx = idiv_resp.drag_delta().x;
                        if dx.abs() > 0.01 {
                            resize_inspector_delta = Some(dx);
                        }
                    }
                }
            });
        });

    if let Some((col_idx, dx, all)) = resize_col_delta {
        let widths = &mut app.current_tab_mut().column_widths;
        if all {
            for w in widths.iter_mut() {
                *w = (*w + dx).clamp(150.0, 560.0);
            }
        } else if let Some(w) = widths.get_mut(col_idx) {
            *w = (*w + dx).clamp(150.0, 560.0);
        }
    }
    if let Some(col_idx) = autofit_col {
        if let Some(col) = columns_snapshot.get(col_idx) {
            let max_len = col
                .entries
                .iter()
                .map(|e| e.name.chars().count())
                .max()
                .unwrap_or(16);
            let fit_w = (max_len as f32 * 7.4 + 68.0).clamp(180.0, 480.0);
            if let Some(w) = app.current_tab_mut().column_widths.get_mut(col_idx) {
                *w = fit_w;
            }
        }
    }
    if let Some(dx) = resize_inspector_delta {
        let tab = app.current_tab_mut();
        tab.inspector_width = (tab.inspector_width + dx).clamp(210.0, 520.0);
    }
}

fn render_list_view(
    app: &mut AetherApp,
    ui: &mut Ui,
    ctx: &egui::Context,
    p: &MacPalette,
    action: &mut ViewAction,
    searching: bool,
) {
    let entries = app.current_tab().visible_entries(&app.config);
    let current_dir = app.current_tab().current_dir.clone();
    let active_tag = app.current_tab().active_tag_filter.clone();
    let mut sort_changed = false;

    // Inset floating rounded header pill (FileOS style)
    ui.add_space(6.0);
    let header_outer = Frame::NONE.inner_margin(Margin::symmetric(14, 0));
    header_outer.show(ui, |ui| {
        let header_frame = Frame::NONE
            .fill(p.bg_card)
            .corner_radius(CornerRadius::same(10))
            .inner_margin(Margin::symmetric(12, 6))
            .stroke(Stroke::new(1.0_f32, p.border_subtle));

        header_frame.show(ui, |ui| {
            let sort = &mut app.current_tab_mut().sort;
            ui.horizontal(|ui| {
                let total_w = ui.available_width();
                let show_kind = total_w >= 480.0;
                let mod_w = if show_kind { 130.0 } else { 108.0 };
                let size_w = if show_kind { 80.0 } else { 68.0 };
                let right_cols = mod_w + size_w + if show_kind { 100.0 } else { 10.0 };
                let name_w = (total_w - right_cols).max(110.0);

                if sort_header_btn(ui, "Nome", SortField::Name, sort, name_w, p) {
                    sort_changed = true;
                }
                if sort_header_btn(ui, "Modificado", SortField::Modified, sort, mod_w, p) {
                    sort_changed = true;
                }
                if sort_header_btn(ui, "Tamanho", SortField::Size, sort, size_w, p) {
                    sort_changed = true;
                }
                if show_kind {
                    if sort_header_btn(ui, "Tipo", SortField::Kind, sort, 90.0, p) {
                        sort_changed = true;
                    }
                }
            });
        });
    });
    ui.add_space(6.0);

    if sort_changed {
        let h = app.show_hidden;
        app.current_tab_mut().reload(h);
    }

    if searching || active_tag.is_some() {
        let banner = if let Some(tag_id) = &active_tag {
            let lbl = app
                .config
                .tag_by_id(tag_id)
                .map(|t| t.label.as_str())
                .unwrap_or("Etiqueta");
            format!("Etiqueta \"{}\" ({} itens)", lbl, entries.len())
        } else {
            format!(
                "Resultados da busca em \"{}\" ({} itens)",
                app.current_tab().title(),
                entries.len()
            )
        };
        Frame::NONE
            .inner_margin(Margin::symmetric(14, 2))
            .show(ui, |ui| {
                Frame::NONE
                    .fill(p.accent_soft)
                    .corner_radius(CornerRadius::same(8))
                    .inner_margin(Margin::symmetric(12, 5))
                    .show(ui, |ui| {
                        ui.label(RichText::new(banner).size(12.0).color(p.text_primary));
                    });
            });
    }

    let selected_set = app.current_tab().selected.clone();
    let has_clipboard = app.clipboard.is_some();
    let is_dragging = app.dragging_paths.is_some();
    let pointer_released = ctx.input(|i| i.pointer.any_released());
    let ctrl_held = ctx.input(|i| i.modifiers.ctrl);
    let shift_held = ctx.input(|i| i.modifiers.shift);
    let is_light = p.bg_content.r() > 200;

    ScrollArea::vertical()
        .id_salt("list_view_scroll")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            if entries.is_empty() {
                ui.add_space(40.0);
                ui.vertical_centered(|ui| {
                    ui.label(
                        RichText::new(if active_tag.is_some() {
                            "Nenhum item com esta etiqueta. Clique com o botão direito em qualquer arquivo para etiquetar."
                        } else if searching {
                            "Nenhum item encontrado."
                        } else {
                            "Esta pasta está vazia."
                        })
                        .color(p.text_muted),
                    );
                });
                return;
            }

            let row_outer = Frame::NONE.inner_margin(Margin::symmetric(14, 2));
            row_outer.show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 3.0;
                let total_w = ui.available_width();
                let show_kind = total_w >= 480.0;
                let mod_w = if show_kind { 130.0 } else { 108.0 };
                let size_w = if show_kind { 80.0 } else { 68.0 };
                let right_cols = mod_w + size_w + if show_kind { 134.0 } else { 44.0 };
                let name_w = (total_w - right_cols).max(110.0);

                for (idx, entry) in entries.iter().enumerate() {
                    let is_sel = selected_set.contains(&entry.path);
                    let (rect, resp) =
                        ui.allocate_exact_size(vec2(total_w, 34.0), Sense::click_and_drag());

                    if is_sel {
                        ui.painter()
                            .rect_filled(rect, CornerRadius::same(9), p.accent_soft);
                        ui.painter().rect_stroke(
                            rect,
                            CornerRadius::same(9),
                            Stroke::new(1.0_f32, p.accent),
                            StrokeKind::Inside,
                        );
                    } else if resp.hovered() {
                        ui.painter()
                            .rect_filled(rect, CornerRadius::same(9), p.bg_hover);
                    } else if idx % 2 == 1 {
                        ui.painter()
                            .rect_filled(rect, CornerRadius::same(9), p.bg_content_alt);
                    }

                    if is_dragging && entry.is_dir && resp.hovered() {
                        ui.painter().rect_stroke(
                            rect,
                            CornerRadius::same(9),
                            Stroke::new(1.5_f32, p.accent),
                            StrokeKind::Inside,
                        );
                        if pointer_released {
                            *action = ViewAction::DropOnto {
                                dest: entry.path.clone(),
                                is_copy: ctrl_held,
                            };
                        }
                    }

                    let text_col = if is_sel {
                        if is_light { p.accent } else { Color32::WHITE }
                    } else if entry.is_hidden {
                        p.text_muted
                    } else {
                        p.text_primary
                    };
                    let sec_col = if is_sel && !is_light {
                        Color32::from_rgba_unmultiplied(240, 240, 255, 210)
                    } else {
                        p.text_secondary
                    };

                    let icon_rect =
                        Rect::from_min_size(rect.min + vec2(12.0, 7.0), vec2(20.0, 20.0));
                    paint_file_icon(ui.painter(), icon_rect, entry.kind, p);

                    let tag_opt = app.config.tag_for_path(&entry.path).cloned();
                    let x_name = rect.min.x + 40.0;
                    if let Some(tag) = &tag_opt {
                        ui.painter()
                            .circle_filled(pos2(x_name + 4.0, rect.center().y), 4.0, tag.color());
                    }
                    let text_x = if tag_opt.is_some() {
                        x_name + 14.0
                    } else {
                        x_name
                    };

                    ui.painter().text(
                        pos2(text_x, rect.center().y),
                        egui::Align2::LEFT_CENTER,
                        truncate_name(&entry.display_name(app.config.show_extensions), (name_w / 7.4) as usize),
                        egui::FontId::proportional(13.0),
                        text_col,
                    );

                    let x_mod = x_name + name_w;
                    ui.painter().text(
                        pos2(x_mod, rect.center().y),
                        egui::Align2::LEFT_CENTER,
                        format_time(entry.modified),
                        egui::FontId::proportional(12.0),
                        sec_col,
                    );

                    let x_size = x_mod + mod_w;
                    let size_str = if entry.is_dir {
                        entry
                            .child_count
                            .map(|c| format!("{} itens", c))
                            .unwrap_or_else(|| "--".to_string())
                    } else {
                        format_size(entry.size)
                    };
                    ui.painter().text(
                        pos2(x_size, rect.center().y),
                        egui::Align2::LEFT_CENTER,
                        size_str,
                        egui::FontId::proportional(12.0),
                        sec_col,
                    );

                    if show_kind {
                        let x_kind = x_size + size_w;
                        ui.painter().text(
                            pos2(x_kind, rect.center().y),
                            egui::Align2::LEFT_CENTER,
                            entry.kind.label_pt(),
                            egui::FontId::proportional(12.0),
                            sec_col,
                        );
                    }

                    if resp.drag_started() {
                        start_drag_from_item(app, &entry.path);
                    }
                    if resp.clicked() {
                        app.current_tab_mut()
                            .handle_item_click(&entries, idx, ctrl_held, shift_held);
                    }
                    if resp.double_clicked() {
                        if entry.is_dir {
                            *action = ViewAction::Navigate(entry.path.clone());
                        } else {
                            *action = ViewAction::OpenFile(entry.path.clone());
                        }
                    }

                    let batch = batch_for_context(&selected_set, &entry.path);
                    attach_item_context_menu(
                        &resp,
                        entry,
                        &current_dir,
                        &batch,
                        has_clipboard,
                        tag_opt.as_ref().map(|t| t.id.as_str()),
                        &app.config.tag_defs,
                        action,
                    );
                }
            });
        });
}

fn render_grid_view(
    app: &mut AetherApp,
    ui: &mut Ui,
    ctx: &egui::Context,
    p: &MacPalette,
    action: &mut ViewAction,
) {
    let entries = app.current_tab().visible_entries(&app.config);
    let current_dir = app.current_tab().current_dir.clone();
    let selected_set = app.current_tab().selected.clone();
    let has_clipboard = app.clipboard.is_some();
    let is_dragging = app.dragging_paths.is_some();
    let pointer_released = ctx.input(|i| i.pointer.any_released());
    let ctrl_held = ctx.input(|i| i.modifiers.ctrl);
    let shift_held = ctx.input(|i| i.modifiers.shift);

    // Split into Pastas and Arquivos (FileOS macOS layout!)
    let folders: Vec<(usize, &FileEntry)> = entries
        .iter()
        .enumerate()
        .filter(|(_, e)| e.is_dir)
        .collect();
    let files: Vec<(usize, &FileEntry)> = entries
        .iter()
        .enumerate()
        .filter(|(_, e)| !e.is_dir)
        .collect();

    ScrollArea::vertical()
        .id_salt("grid_view_scroll")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.add_space(14.0);

            if entries.is_empty() {
                ui.add_space(48.0);
                ui.vertical_centered(|ui| {
                    ui.label(RichText::new("Esta pasta está vazia.").color(p.text_muted));
                });
                return;
            }

            let avail_w = (ui.available_width() - 32.0).max(160.0);

            // =================================================================
            // SECTION 1: Pastas (3D Violet-Glass macOS Folders)
            // =================================================================
            if !folders.is_empty() {
                let lang = app.lang();
                ui.horizontal(|ui| {
                    ui.add_space(16.0);
                    ui.label(
                        RichText::new(tr(lang, "Pastas", "Folders"))
                            .strong()
                            .size(13.0)
                            .color(p.text_primary),
                    );
                    ui.label(
                        RichText::new(folders.len().to_string())
                            .size(12.0)
                            .color(p.text_muted),
                    );
                });
                ui.add_space(10.0);

                let f_w = 138.0_f32;
                let f_h = 128.0_f32;
                let f_gap = 14.0_f32;
                let f_cols = ((avail_w / (f_w + f_gap)).floor() as usize).max(1);

                for chunk in folders.chunks(f_cols) {
                    ui.horizontal(|ui| {
                        ui.add_space(16.0);
                        ui.spacing_mut().item_spacing.x = f_gap;

                        for &(global_idx, entry) in chunk {
                            let is_sel = selected_set.contains(&entry.path);
                            let is_being_dragged = app
                                .dragging_paths
                                .as_ref()
                                .map(|v| v.contains(&entry.path))
                                .unwrap_or(false);
                            let (rect, resp) =
                                ui.allocate_exact_size(vec2(f_w, f_h), Sense::click_and_drag());

                            let folder_box = Rect::from_min_size(
                                rect.min + vec2(4.0, 2.0),
                                vec2(f_w - 8.0, 98.0),
                            );
                            if !is_being_dragged {
                                paint_fileos_folder_card(
                                    ui.painter(),
                                    folder_box,
                                    entry.child_count,
                                    is_sel,
                                    resp.hovered(),
                                    p,
                                );
                            }

                            if is_dragging && !is_being_dragged && resp.hovered() {
                                ui.painter().rect_stroke(
                                    rect,
                                    CornerRadius::same(12),
                                    Stroke::new(1.6_f32, p.accent),
                                    StrokeKind::Inside,
                                );
                                if pointer_released {
                                    *action = ViewAction::DropOnto {
                                        dest: entry.path.clone(),
                                        is_copy: ctrl_held,
                                    };
                                }
                            }

                            let tag_opt = app.config.tag_for_path(&entry.path).cloned();
                            if !is_being_dragged {
                                if let Some(tag) = &tag_opt {
                                    ui.painter().circle_filled(
                                        pos2(folder_box.max.x - 14.0, folder_box.min.y + 44.0),
                                        4.5,
                                        tag.color(),
                                    );
                                }

                                let label = truncate_name(
                                    &entry.display_name(app.config.show_extensions),
                                    17,
                                );
                                let text_rect = Rect::from_center_size(
                                    pos2(rect.center().x, rect.max.y - 12.0),
                                    vec2(f_w - 6.0, 20.0),
                                );
                                if is_sel {
                                    ui.painter().rect_filled(
                                        text_rect,
                                        CornerRadius::same(6),
                                        p.bg_selected,
                                    );
                                }
                                ui.painter().text(
                                    text_rect.center(),
                                    egui::Align2::CENTER_CENTER,
                                    label,
                                    egui::FontId::proportional(12.0),
                                    if is_sel {
                                        Color32::WHITE
                                    } else if entry.is_hidden {
                                        p.text_muted
                                    } else {
                                        p.text_primary
                                    },
                                );
                            }

                            if resp.drag_started() {
                                start_drag_from_item(app, &entry.path);
                            }
                            if resp.clicked() {
                                app.current_tab_mut().handle_item_click(
                                    &entries,
                                    global_idx,
                                    ctrl_held,
                                    shift_held,
                                );
                            }
                            if resp.double_clicked() {
                                *action = ViewAction::Navigate(entry.path.clone());
                            }

                            let batch = batch_for_context(&selected_set, &entry.path);
                            attach_item_context_menu(
                                &resp,
                                entry,
                                &current_dir,
                                &batch,
                                has_clipboard,
                                tag_opt.as_ref().map(|t| t.id.as_str()),
                                &app.config.tag_defs,
                                action,
                            );
                        }
                    });
                    ui.add_space(f_gap);
                }

                ui.add_space(10.0);
            }

            // =================================================================
            // SECTION 2: Arquivos (Rich FileOS Preview Cards!)
            // =================================================================
            if !files.is_empty() {
                let lang = app.lang();
                ui.horizontal(|ui| {
                    ui.add_space(16.0);
                    ui.label(
                        RichText::new(tr(lang, "Arquivos", "Files"))
                            .strong()
                            .size(13.0)
                            .color(p.text_primary),
                    );
                    ui.label(
                        RichText::new(files.len().to_string())
                            .size(12.0)
                            .color(p.text_muted),
                    );
                });
                ui.add_space(10.0);

                let c_w = 176.0_f32;
                let c_h = 158.0_f32;
                let c_gap = 12.0_f32;
                let c_cols = ((avail_w / (c_w + c_gap)).floor() as usize).max(1);

                for chunk in files.chunks(c_cols) {
                    ui.horizontal(|ui| {
                        ui.add_space(16.0);
                        ui.spacing_mut().item_spacing.x = c_gap;

                        for &(global_idx, entry) in chunk {
                            let is_sel = selected_set.contains(&entry.path);
                            let (rect, resp) =
                                ui.allocate_exact_size(vec2(c_w, c_h), Sense::click_and_drag());

                            // Card shell (flush-top preview meeting dark footer seamlessly, exact FileOS look!)
                            let card_fill = if is_sel {
                                p.accent_soft
                            } else if resp.hovered() {
                                p.bg_input
                            } else {
                                p.bg_card
                            };
                            let card_stroke = if is_sel {
                                Stroke::new(1.5_f32, p.accent)
                            } else {
                                Stroke::new(1.0_f32, p.border_subtle)
                            };
                            ui.painter()
                                .rect_filled(rect, CornerRadius::same(12), card_fill);

                            // Flush-top preview box (104px tall, top corners rounded 12px)
                            let preview_rect = Rect::from_min_size(
                                rect.min,
                                vec2(c_w, 104.0),
                            );
                            let top_round = CornerRadius {
                                nw: 12,
                                ne: 12,
                                sw: 0,
                                se: 0,
                            };

                            if entry.kind == FileKind::Image {
                                ui.painter().rect_filled(
                                    preview_rect,
                                    top_round,
                                    Color32::from_rgb(18, 18, 24),
                                );
                                if let Some(tex) =
                                    app.preview.get_or_request_thumbnail(&entry.path, ctx)
                                {
                                    let sz = fit_size(tex.size_vec2(), preview_rect.size() - vec2(4.0, 4.0));
                                    let img_rect = Rect::from_center_size(preview_rect.center(), sz);
                                    ui.painter().image(
                                        tex.id(),
                                        img_rect,
                                        Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
                                        Color32::WHITE,
                                    );
                                } else {
                                    paint_file_card_preview(ui.painter(), preview_rect, entry.kind, p);
                                }
                            } else {
                                paint_file_card_preview(ui.painter(), preview_rect, entry.kind, p);
                            }

                            // Subtle outer card border on top of flush preview
                            ui.painter().rect_stroke(
                                rect,
                                CornerRadius::same(12),
                                card_stroke,
                                StrokeKind::Inside,
                            );

                            // Tag dot in top-right of preview
                            let tag_opt = app.config.tag_for_path(&entry.path).cloned();
                            if let Some(tag) = &tag_opt {
                                ui.painter().circle_filled(
                                    pos2(preview_rect.max.x - 10.0, preview_rect.min.y + 10.0),
                                    4.5,
                                    tag.color(),
                                );
                            }

                            // Bottom metadata row inside card: Mini ext badge + Name + Kind • Size + "•••"
                            let badge_rect = Rect::from_min_size(
                                pos2(rect.min.x + 10.0, preview_rect.max.y + 13.0),
                                vec2(22.0, 26.0),
                            );
                            paint_mini_ext_badge(ui.painter(), badge_rect, entry.kind, &entry.ext);

                            let name_x = badge_rect.max.x + 8.0;
                            ui.painter().text(
                                pos2(name_x, preview_rect.max.y + 19.0),
                                egui::Align2::LEFT_CENTER,
                                truncate_name(&entry.display_name(app.config.show_extensions), 15),
                                egui::FontId::proportional(11.8),
                                if is_sel {
                                    Color32::WHITE
                                } else if entry.is_hidden {
                                    p.text_muted
                                } else {
                                    p.text_primary
                                },
                            );

                            let meta_str = format!(
                                "{} • {}",
                                if entry.ext.is_empty() {
                                    entry.kind.label_pt()
                                } else {
                                    &entry.ext
                                },
                                format_size(entry.size)
                            );
                            ui.painter().text(
                                pos2(name_x, preview_rect.max.y + 34.0),
                                egui::Align2::LEFT_CENTER,
                                truncate_name(&meta_str, 16),
                                egui::FontId::proportional(10.2),
                                p.text_muted,
                            );

                            // Subtle "..." dots on bottom-right (exact FileOS card detail!)
                            for d in 0..3 {
                                ui.painter().circle_filled(
                                    pos2(rect.max.x - 18.0 + d as f32 * 4.0, preview_rect.max.y + 26.0),
                                    1.2,
                                    p.text_muted,
                                );
                            }

                            if resp.drag_started() {
                                start_drag_from_item(app, &entry.path);
                            }
                            if resp.clicked() {
                                app.current_tab_mut().handle_item_click(
                                    &entries,
                                    global_idx,
                                    ctrl_held,
                                    shift_held,
                                );
                            }
                            if resp.double_clicked() {
                                *action = ViewAction::OpenFile(entry.path.clone());
                            }

                            let batch = batch_for_context(&selected_set, &entry.path);
                            attach_item_context_menu(
                                &resp,
                                entry,
                                &current_dir,
                                &batch,
                                has_clipboard,
                                tag_opt.as_ref().map(|t| t.id.as_str()),
                                &app.config.tag_defs,
                                action,
                            );
                        }
                    });
                    ui.add_space(c_gap);
                }
            }

            ui.add_space(18.0);
        });
}

fn start_drag_from_item(app: &mut AetherApp, path: &PathBuf) {
    let tab = app.current_tab_mut();
    if !tab.selected.contains(path) {
        tab.selected.clear();
        tab.selected.insert(path.clone());
        tab.primary_selected = Some(path.clone());
    }
    let paths = tab.selected_paths_vec();
    app.dragging_paths = Some(paths);
}

fn batch_for_context(selected: &std::collections::HashSet<PathBuf>, path: &PathBuf) -> Vec<PathBuf> {
    if selected.contains(path) && selected.len() > 1 {
        selected.iter().cloned().collect()
    } else {
        vec![path.clone()]
    }
}

fn attach_item_context_menu(
    resp: &egui::Response,
    entry: &FileEntry,
    parent_dir: &PathBuf,
    batch: &[PathBuf],
    has_clipboard: bool,
    current_tag_id: Option<&str>,
    tag_defs: &[TagDef],
    action: &mut ViewAction,
) {
    let multi_label = if batch.len() > 1 {
        format!(" ({} itens)", batch.len())
    } else {
        String::new()
    };

    resp.context_menu(|ui| {
        ui.set_min_width(195.0);
        if ui.button("Abrir").clicked() {
            if entry.is_dir {
                *action = ViewAction::Navigate(entry.path.clone());
            } else {
                *action = ViewAction::OpenFile(entry.path.clone());
            }
            ui.close_menu();
        }
        if !entry.is_dir && ui.button("Quick Look (Espaço)").clicked() {
            *action = ViewAction::QuickLook(entry.clone());
            ui.close_menu();
        }
        if entry.is_dir {
            if ui.button("Abrir em Nova Aba").clicked() {
                *action = ViewAction::OpenTab(entry.path.clone());
                ui.close_menu();
            }
            if ui.button("Fixar na Barra Lateral").clicked() {
                *action = ViewAction::Pin(entry.path.clone());
                ui.close_menu();
            }
        }
        ui.separator();

        // Customizable macOS Color Tags submenu
        ui.menu_button("Etiqueta (Tag)", |ui| {
            for tag in tag_defs {
                let is_cur = current_tag_id == Some(tag.id.as_str());
                let (row_r, row_resp) =
                    ui.allocate_exact_size(vec2(160.0, 24.0), Sense::click());
                if row_resp.hovered() {
                    ui.painter().rect_filled(
                        row_r,
                        CornerRadius::same(6),
                        Color32::from_rgba_unmultiplied(128, 128, 140, 35),
                    );
                }
                ui.painter().circle_filled(
                    pos2(row_r.min.x + 12.0, row_r.center().y),
                    4.5,
                    tag.color(),
                );
                let lbl = if is_cur {
                    format!("{}  (ativa)", tag.label)
                } else {
                    tag.label.clone()
                };
                ui.painter().text(
                    pos2(row_r.min.x + 24.0, row_r.center().y),
                    egui::Align2::LEFT_CENTER,
                    lbl,
                    egui::FontId::proportional(12.5),
                    if is_cur {
                        tag.color()
                    } else {
                        ui.visuals().text_color()
                    },
                );
                if row_resp.clicked() {
                    *action = ViewAction::SetTag(entry.path.clone(), Some(tag.id.clone()));
                    ui.close_menu();
                }
            }
            if current_tag_id.is_some() {
                ui.separator();
                if ui.button("Remover Etiqueta").clicked() {
                    *action = ViewAction::SetTag(entry.path.clone(), None);
                    ui.close_menu();
                }
            }
            ui.separator();
            if ui.button("Personalizar Etiquetas...").clicked() {
                *action = ViewAction::OpenTagEditor;
                ui.close_menu();
            }
        });

        // 7-Zip Archive Extract & Compress submenu
        let is_arch = !entry.is_dir && is_archive_path(&entry.path);
        let stem = entry
            .path
            .file_stem()
            .and_then(|s| s.to_str())
            .filter(|s| !s.is_empty())
            .unwrap_or("arquivo")
            .to_string();
        let base_archive_name = if batch.len() > 1 {
            parent_dir
                .file_name()
                .and_then(|n| n.to_str())
                .filter(|s| !s.is_empty())
                .unwrap_or("arquivos")
                .to_string()
        } else {
            stem.clone()
        };

        ui.menu_button("7-Zip", |ui| {
            if is_arch {
                if ui.button("Extrair aqui").clicked() {
                    *action = ViewAction::ExtractArchive {
                        archive: entry.path.clone(),
                        dest_dir: parent_dir.clone(),
                    };
                    ui.close_menu();
                }
                if ui
                    .button(format!("Extrair para \"{}/\"", stem))
                    .clicked()
                {
                    *action = ViewAction::ExtractArchive {
                        archive: entry.path.clone(),
                        dest_dir: parent_dir.join(&stem),
                    };
                    ui.close_menu();
                }
                if find_7zfm_exe().is_some() {
                    if ui.button("Abrir no 7-Zip").clicked() {
                        *action = ViewAction::Open7zFm(entry.path.clone());
                        ui.close_menu();
                    }
                }
                ui.separator();
            }

            if ui
                .button(format!("Compactar para \"{}.zip\"", base_archive_name))
                .clicked()
            {
                *action = ViewAction::CompressArchive {
                    sources: batch.to_vec(),
                    out_archive: parent_dir.join(format!("{}.zip", base_archive_name)),
                };
                ui.close_menu();
            }
            if find_7z_exe().is_some() {
                if ui
                    .button(format!("Compactar para \"{}.7z\"", base_archive_name))
                    .clicked()
                {
                    *action = ViewAction::CompressArchive {
                        sources: batch.to_vec(),
                        out_archive: parent_dir.join(format!("{}.7z", base_archive_name)),
                    };
                    ui.close_menu();
                }
            }
        });

        ui.separator();
        if ui.button(format!("Copiar{} (Ctrl+C)", multi_label)).clicked() {
            *action = ViewAction::Copy(batch.to_vec());
            ui.close_menu();
        }
        if ui.button(format!("Recortar{} (Ctrl+X)", multi_label)).clicked() {
            *action = ViewAction::Cut(batch.to_vec());
            ui.close_menu();
        }
        if has_clipboard && ui.button("Colar aqui (Ctrl+V)").clicked() {
            let dest = if entry.is_dir {
                entry.path.clone()
            } else {
                parent_dir.clone()
            };
            *action = ViewAction::Paste(dest);
            ui.close_menu();
        }
        ui.separator();
        if ui.button("Renomear (F2)").clicked() {
            *action = ViewAction::Rename(entry.clone());
            ui.close_menu();
        }
        if ui.button("Nova Pasta aqui").clicked() {
            let dest = if entry.is_dir {
                entry.path.clone()
            } else {
                parent_dir.clone()
            };
            *action = ViewAction::NewFolder(dest);
            ui.close_menu();
        }
        ui.separator();
        if ui.button("Copiar Caminho").clicked() {
            *action = ViewAction::CopyPath(entry.path.clone());
            ui.close_menu();
        }
        if ui.button("Abrir no Terminal").clicked() {
            *action = ViewAction::OpenTerminal(entry.path.clone());
            ui.close_menu();
        }
        if ui.button("Mostrar no Explorer").clicked() {
            *action = ViewAction::RevealExplorer(entry.path.clone());
            ui.close_menu();
        }
        ui.separator();
        if ui
            .button(
                RichText::new(format!("Mover para Lixeira{}", multi_label))
                    .color(Color32::from_rgb(255, 69, 58)),
            )
            .clicked()
        {
            *action = ViewAction::Delete(batch.to_vec());
            ui.close_menu();
        }
    });
}

fn execute_action(app: &mut AetherApp, ctx: &egui::Context, action: ViewAction) {
    match action {
        ViewAction::None => {}
        ViewAction::Navigate(dir) => {
            let h = app.show_hidden;
            app.current_tab_mut().navigate_to(dir, h);
        }
        ViewAction::OpenFile(path) => {
            if let Err(e) = open_with_default_app(&path) {
                app.set_toast(e, true);
            }
        }
        ViewAction::OpenTab(dir) => {
            app.add_tab(dir);
        }
        ViewAction::QuickLook(entry) => {
            app.open_quicklook(entry, ctx);
        }
        ViewAction::Pin(path) => {
            if !app.config.pinned.contains(&path) {
                app.config.pinned.push(path);
                app.config.save();
                app.set_toast("Pasta fixada na barra lateral.", false);
            }
        }
        ViewAction::Copy(paths) => {
            let n = paths.len();
            app.clipboard = Some(ClipboardState {
                paths,
                is_cut: false,
            });
            app.set_toast(format!("{} item(ns) copiado(s).", n), false);
        }
        ViewAction::Cut(paths) => {
            let n = paths.len();
            app.clipboard = Some(ClipboardState {
                paths,
                is_cut: true,
            });
            app.set_toast(format!("{} item(ns) recortado(s).", n), false);
        }
        ViewAction::Paste(dest) => {
            if let Some(clip) = app.clipboard.clone() {
                if clip.is_cut {
                    app.clipboard = None;
                }
                app.start_async_transfer(clip.paths, dest, clip.is_cut, ctx);
            }
        }
        ViewAction::DropOnto { dest, is_copy } => {
            if let Some(paths) = app.dragging_paths.take() {
                app.start_async_transfer(paths, dest, !is_copy, ctx);
            }
        }
        ViewAction::Rename(entry) => {
            app.dialog = ActiveDialog::Rename {
                target: entry.path,
                name: entry.name,
            };
        }
        ViewAction::Delete(paths) => match delete_to_trash(&paths) {
            Ok(()) => {
                app.current_tab_mut().selected.clear();
                app.refresh_all();
                app.set_toast(format!("{} item(ns) movido(s) para a Lixeira.", paths.len()), false);
            }
            Err(e) => app.set_toast(e, true),
        },
        ViewAction::NewFolder(parent) => {
            app.dialog = ActiveDialog::NewFolder {
                parent,
                name: "Nova Pasta".into(),
            };
        }
        ViewAction::CopyPath(path) => {
            if let Ok(mut cb) = arboard::Clipboard::new() {
                let _ = cb.set_text(path.to_string_lossy().to_string());
                app.set_toast("Caminho copiado.", false);
            }
        }
        ViewAction::OpenTerminal(path) => {
            open_in_terminal(&path);
        }
        ViewAction::RevealExplorer(path) => {
            reveal_in_windows_explorer(&path);
        }
        ViewAction::SelectColumn(col_idx, entry, ctrl) => {
            let h = app.show_hidden;
            app.current_tab_mut()
                .select_in_column(col_idx, &entry, h, ctrl);
        }
        ViewAction::SetTag(path, tag_id) => {
            let msg = match &tag_id {
                Some(id) => {
                    let lbl = app
                        .config
                        .tag_by_id(id)
                        .map(|t| t.label.clone())
                        .unwrap_or_else(|| "Etiqueta".into());
                    format!("Etiqueta \"{}\" aplicada.", lbl)
                }
                None => "Etiqueta removida.".into(),
            };
            app.config.set_tag(&path, tag_id);
            app.set_toast(msg, false);
        }
        ViewAction::OpenTagEditor => {
            app.dialog = ActiveDialog::EditTags {
                new_name: String::new(),
                new_rgb: [104, 90, 238],
                picking_color_for: None,
            };
        }
        ViewAction::ExtractArchive { archive, dest_dir } => {
            let name = archive
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("arquivo")
                .to_string();
            app.set_toast(format!("Extraindo \"{}\"...", name), false);
            app.archive_rx = Some(spawn_extract_job(archive, dest_dir, ctx.clone()));
        }
        ViewAction::CompressArchive {
            sources,
            out_archive,
        } => {
            let name = out_archive
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("arquivo")
                .to_string();
            app.set_toast(format!("Compactando \"{}\"...", name), false);
            app.archive_rx = Some(spawn_compress_job(sources, out_archive, ctx.clone()));
        }
        ViewAction::Open7zFm(archive) => {
            if let Err(e) = open_in_7zfm(&archive) {
                app.set_toast(e, true);
            }
        }
    }
}

fn sort_header_btn(
    ui: &mut Ui,
    label: &str,
    field: SortField,
    sort: &mut crate::fs_engine::SortConfig,
    width: f32,
    p: &MacPalette,
) -> bool {
    let active = sort.field == field;
    let (rect, resp) = ui.allocate_exact_size(vec2(width, 20.0), Sense::click());
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    let col = if active || resp.hovered() {
        p.text_primary
    } else {
        p.text_muted
    };
    let font = egui::FontId::proportional(11.5);
    let galley = ui.painter().layout_no_wrap(label.to_string(), font, col);
    let tw = galley.size().x;
    let cy = rect.center().y;
    ui.painter()
        .galley(pos2(rect.min.x + 4.0, cy - galley.size().y * 0.5), galley, col);

    if active {
        let ax = rect.min.x + 4.0 + tw + 9.0;
        let dy = if sort.ascending { 2.0 } else { -2.0 };
        let st = Stroke::new(1.5_f32, p.accent);
        ui.painter()
            .line_segment([pos2(ax - 3.0, cy + dy), pos2(ax, cy - dy)], st);
        ui.painter()
            .line_segment([pos2(ax, cy - dy), pos2(ax + 3.0, cy + dy)], st);
    }

    if resp.clicked() {
        if sort.field == field {
            sort.ascending = !sort.ascending;
        } else {
            sort.field = field;
            sort.ascending = true;
        }
        return true;
    }
    false
}

fn meta_row(ui: &mut Ui, key: &str, val: &str, p: &MacPalette) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(format!("{}:", key)).size(12.0).color(p.text_muted));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.label(RichText::new(val).size(12.0).color(p.text_primary));
        });
    });
    ui.add_space(4.0);
}

fn truncate_name(name: &str, max_chars: usize) -> String {
    let count = name.chars().count();
    if count <= max_chars || max_chars < 4 {
        return name.to_string();
    }
    let prefix: String = name.chars().take(max_chars - 1).collect();
    format!("{}…", prefix)
}

fn fit_size(orig: egui::Vec2, max: egui::Vec2) -> egui::Vec2 {
    if orig.x <= 0.0 || orig.y <= 0.0 {
        return max;
    }
    let scale = (max.x / orig.x).min(max.y / orig.y).min(1.0);
    orig * scale
}
