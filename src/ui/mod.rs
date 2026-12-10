pub mod disks;
pub mod installed;
pub mod quicklook;
pub mod recovery;
pub mod sidebar;
pub mod smart_clean;
pub mod titlebar;
pub mod views;

use egui::{
    vec2, Align, Color32, CornerRadius, CursorIcon, Frame, Key, Layout, Margin, Modifiers,
    ProgressBar, Rect, ResizeDirection, RichText, Sense, Stroke, ViewportCommand,
};
use std::path::PathBuf;

use crate::fs_engine::{delete_to_trash, format_size, FileKind};
use crate::i18n::tr;
use crate::icons::{paint_file_icon, paint_fileos_folder_card};
use crate::state::{ActiveDialog, AetherApp, ClipboardState, PaneLayout};
use crate::theme::MacPalette;
use crate::win_native::{
    apply_window_round_corners, clear_window_round_corners, open_with_default_app,
};

pub fn render_app(app: &mut AetherApp, ctx: &egui::Context) {
    let p = MacPalette::from_mode_and_accent(app.theme, app.config.accent_rgb);

    // 0. True 16px macOS rounded window corners via Win32 SetWindowRgn (only when size/max changes)
    if let Some(hwnd) = app.hwnd {
        let ppp = ctx.pixels_per_point().max(1.0);
        let sr = ctx.screen_rect();
        let w_px = (sr.width() * ppp).round() as i32;
        let h_px = (sr.height() * ppp).round() as i32;
        if (w_px, h_px) != app.last_win_size_px || app.is_maximized != app.last_max_state {
            if app.is_maximized {
                clear_window_round_corners(hwnd);
            } else if w_px > 100 && h_px > 100 {
                apply_window_round_corners(hwnd, w_px, h_px, (34.0 * ppp).round() as i32);
            }
            app.last_win_size_px = (w_px, h_px);
            app.last_max_state = app.is_maximized;
        }
    }

    // 0b. Real-time folder watcher & async jobs
    let active_dir = app.current_tab().current_dir.clone();
    app.watcher.watch(&active_dir, ctx.clone());
    if app.watcher.poll_changed() {
        let h = app.show_hidden;
        app.current_tab_mut().reload(h);
    }
    app.poll_copy_job();
    app.poll_archive_job();
    app.preview.poll(ctx);
    app.current_tab_mut().poll_search();

    // Global keyboard shortcuts
    handle_shortcuts(app, ctx);

    // 1. Full-height macOS FileOS Sidebar FIRST (so Traffic Lights + Brand span top-to-bottom!)
    sidebar::render_sidebar(app, ctx, &p);

    // 2. Unified 3-row right-side header (Toolbar + Tab Bar + Breadcrumbs — zero gaps!)
    titlebar::render_unified_header(app, ctx, &p);

    // 3. Minimal Bottom Status Bar
    render_status_bar(app, ctx, &p);

    // 4. Main Content Area (Tools OR FileOS Rich Grid / Miller Columns / List)
    if app.smart_clean_open {
        smart_clean::render_smart_clean_view(app, ctx, &p);
    } else if app.installed_open {
        installed::render_installed_view(app, ctx, &p);
    } else if app.disks_open {
        disks::render_disks_view(app, ctx, &p);
    } else if app.recovery_open {
        recovery::render_recovery_view(app, ctx, &p);
    } else {
        views::render_main_view(app, ctx, &p);
    }

    // 5. Modals (Quick Look, Rename, New Folder, Edit Path)
    quicklook::render_dialogs(app, ctx, &p);

    // 6. Floating Copy/Move Progress Pill
    render_copy_progress(app, ctx, &p);

    // 7. Floating Drag & Drop Badge
    render_drag_badge(app, ctx, &p);
    if ctx.input(|i| i.pointer.any_released()) {
        app.dragging_paths = None;
    }

    // 8. Floating Toast Notification
    render_toast(app, ctx, &p);

    // 9. Frameless window edge/corner resize handles + crisp macOS 16px outer glass rim
    if !app.is_maximized {
        let sr = ctx.screen_rect();
        ctx.layer_painter(egui::LayerId::new(
            egui::Order::Foreground,
            egui::Id::new("macos_outer_rim"),
        ))
        .rect_stroke(
            sr.shrink(0.5),
            CornerRadius::same(16),
            Stroke::new(1.0_f32, p.border_strong),
            egui::StrokeKind::Inside,
        );
    }
    handle_frameless_resize(app, ctx);
}

fn handle_shortcuts(app: &mut AetherApp, ctx: &egui::Context) {
    if !matches!(app.dialog, ActiveDialog::None) {
        return;
    }
    if ctx.wants_keyboard_input() {
        return;
    }

    let mut open_ql = None;
    let mut open_enter = None;
    let mut paste_job: Option<(Vec<PathBuf>, PathBuf, bool)> = None;

    ctx.input(|i| {
        let ctrl = i.modifiers.ctrl;
        let shift = i.modifiers.shift;
        let alt = i.modifiers.alt;

        if i.key_pressed(Key::Tab)
            && !ctrl
            && !alt
            && !app.any_tool_open()
            && app.layout != PaneLayout::Single
        {
            app.cycle_active_pane();
        }
        if i.key_pressed(Key::Space) && !ctrl && !alt {
            if let Some(entry) = app.current_tab().selected_entry(&app.config) {
                if !entry.is_dir {
                    open_ql = Some(entry);
                }
            }
        }
        if i.key_pressed(Key::Enter) && !ctrl && !alt {
            if let Some(entry) = app.current_tab().selected_entry(&app.config) {
                open_enter = Some(entry);
            }
        }
        if (alt && i.key_pressed(Key::ArrowLeft)) || (!ctrl && !alt && i.key_pressed(Key::Backspace))
        {
            let h = app.show_hidden;
            app.current_tab_mut().go_back(h);
        }
        if alt && i.key_pressed(Key::ArrowRight) {
            let h = app.show_hidden;
            app.current_tab_mut().go_forward(h);
        }
        if ctrl && i.key_pressed(Key::A) {
            let entries = app.current_tab().visible_entries(&app.config);
            app.current_tab_mut().select_all(&entries);
        }
        if ctrl && i.key_pressed(Key::T) {
            let dir = app.current_tab().current_dir.clone();
            app.add_tab(dir);
        }
        if ctrl && i.key_pressed(Key::W) {
            let idx = app.active_tab;
            app.close_tab(idx);
        }
        if ctrl && i.key_pressed(Key::F) {
            app.focus_search = true;
        }
        if ctrl && i.key_pressed(Key::L) {
            let cur = app.current_tab().current_dir.to_string_lossy().to_string();
            app.dialog = ActiveDialog::EditPath { input: cur };
        }
        if ctrl && i.key_pressed(Key::Comma) {
            app.dialog = ActiveDialog::Settings;
        }
        if ctrl && i.key_pressed(Key::H) {
            app.show_hidden = !app.show_hidden;
            app.config.show_hidden = app.show_hidden;
            app.config.save();
            let h = app.show_hidden;
            for tab in &mut app.tabs {
                tab.reload(h);
            }
            for pane in &mut app.panes {
                pane.reload(h);
            }
        }
        if ctrl && shift && i.key_pressed(Key::N) {
            let parent = app.current_tab().active_folder_for_actions();
            app.dialog = ActiveDialog::NewFolder {
                parent,
                name: "Nova Pasta".into(),
            };
        }
        if i.key_pressed(Key::F2) {
            if let Some(entry) = app.current_tab().selected_entry(&app.config) {
                app.dialog = ActiveDialog::Rename {
                    target: entry.path,
                    name: entry.name,
                };
            }
        }
        if i.key_pressed(Key::F5)
            && !app.any_tool_open()
            && app.layout != PaneLayout::Single
        {
            if let Some(target_idx) = app.target_pane_idx() {
                let sources = app.current_tab().selected_paths_vec();
                if !sources.is_empty() {
                    let dest = app.panes[target_idx].current_dir.clone();
                    paste_job = Some((sources, dest, false));
                }
            }
        } else if i.key_pressed(Key::F6)
            && !app.any_tool_open()
            && app.layout != PaneLayout::Single
        {
            if let Some(target_idx) = app.target_pane_idx() {
                let sources = app.current_tab().selected_paths_vec();
                if !sources.is_empty() {
                    let dest = app.panes[target_idx].current_dir.clone();
                    paste_job = Some((sources, dest, true));
                }
            }
        } else if i.key_pressed(Key::F5) || (ctrl && i.key_pressed(Key::R)) {
            app.refresh_all();
        }
        if ctrl && i.key_pressed(Key::C) {
            let paths = app.current_tab().selected_paths_vec();
            if !paths.is_empty() {
                let n = paths.len();
                app.clipboard = Some(ClipboardState {
                    paths,
                    is_cut: false,
                });
                app.set_toast(format!("{} item(ns) copiado(s).", n), false);
            }
        }
        if ctrl && i.key_pressed(Key::X) {
            let paths = app.current_tab().selected_paths_vec();
            if !paths.is_empty() {
                let n = paths.len();
                app.clipboard = Some(ClipboardState {
                    paths,
                    is_cut: true,
                });
                app.set_toast(format!("{} item(ns) recortado(s).", n), false);
            }
        }
        if ctrl && i.key_pressed(Key::V) {
            if let Some(clip) = app.clipboard.clone() {
                let dest = app.current_tab().active_folder_for_actions();
                if clip.is_cut {
                    app.clipboard = None;
                }
                paste_job = Some((clip.paths, dest, clip.is_cut));
            }
        }
        if i.key_pressed(Key::Delete) && i.modifiers == Modifiers::NONE {
            let paths = app.current_tab().selected_paths_vec();
            if !paths.is_empty() {
                let n = paths.len();
                match delete_to_trash(&paths) {
                    Ok(()) => {
                        app.current_tab_mut().selected.clear();
                        app.refresh_all();
                        app.set_toast(format!("{} item(ns) movido(s) para a Lixeira.", n), false);
                    }
                    Err(e) => app.set_toast(e, true),
                }
            }
        }
    });

    if let Some((sources, dest, is_move)) = paste_job {
        app.start_async_transfer(sources, dest, is_move, ctx);
    }
    if let Some(entry) = open_ql {
        app.open_quicklook(entry, ctx);
    }
    if let Some(entry) = open_enter {
        if entry.is_dir {
            let h = app.show_hidden;
            app.current_tab_mut().navigate_to(entry.path, h);
        } else if let Err(e) = open_with_default_app(&entry.path) {
            app.set_toast(e, true);
        }
    }
}

fn render_status_bar(app: &mut AetherApp, ctx: &egui::Context, p: &MacPalette) {
    let is_multipane = !app.any_tool_open() && app.layout != PaneLayout::Single;
    let footer_frame = Frame::NONE
        .fill(p.bg_titlebar)
        .inner_margin(Margin::symmetric(14, if is_multipane { 5 } else { 4 }));

    let mut transfer_req: Option<(Vec<PathBuf>, PathBuf, bool)> = None;

    egui::TopBottomPanel::bottom("macos_footer")
        .exact_height(if is_multipane { 36.0 } else { 28.0 })
        .show_separator_line(false)
        .frame(footer_frame)
        .show(ctx, |ui| {
            if is_multipane {
                let selected_paths = app.current_tab().selected_paths_vec();
                let has_sel = !selected_paths.is_empty();
                let target_info = app
                    .target_pane_idx()
                    .map(|idx| (app.panes[idx].title(), app.panes[idx].current_dir.clone()));

                ui.horizontal_centered(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;

                    if let Some((target_title, target_dir)) = target_info {
                        let copy_btn = ui.add_enabled(
                            has_sel,
                            egui::Button::new(
                                RichText::new(format!("Copiar para \"{}\"   F5", target_title))
                                    .size(11.5)
                                    .color(if has_sel {
                                        p.text_primary
                                    } else {
                                        p.text_muted
                                    }),
                            )
                            .fill(p.bg_card)
                            .stroke(Stroke::new(1.0_f32, p.border_subtle))
                            .corner_radius(CornerRadius::same(8)),
                        );
                        if copy_btn.clicked() {
                            transfer_req = Some((selected_paths.clone(), target_dir.clone(), false));
                        }

                        let move_btn = ui.add_enabled(
                            has_sel,
                            egui::Button::new(
                                RichText::new("Mover   F6")
                                    .size(11.5)
                                    .color(if has_sel {
                                        p.text_primary
                                    } else {
                                        p.text_muted
                                    }),
                            )
                            .fill(p.bg_card)
                            .stroke(Stroke::new(1.0_f32, p.border_subtle))
                            .corner_radius(CornerRadius::same(8)),
                        );
                        if move_btn.clicked() {
                            transfer_req = Some((selected_paths, target_dir, true));
                        }
                    }

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(
                            RichText::new("Tab alterna painel  •  arraste para mover  •  Ctrl+arrastar copia")
                                .size(11.0)
                                .color(p.text_muted),
                        );
                    });
                });
                return;
            }

            let lang = app.lang();
            let cur_dir = app.current_tab().current_dir.clone();
            let item_count = app.current_tab().visible_entries(&app.config).len();
            let sel_count = app.current_tab().selected.len();
            let free_space = app
                .drive_for_path(&cur_dir)
                .map(|d| format!("{} {}", format_size(d.free_bytes), tr(lang, "disponíveis", "available")))
                .unwrap_or_default();

            ui.horizontal_centered(|ui| {
                let mut parts = Vec::new();
                if sel_count > 1 {
                    parts.push(format!("{} {}", sel_count, tr(lang, "selecionados", "selected")));
                }
                parts.push(format!("{} {}", item_count, tr(lang, "itens", "items")));
                if !free_space.is_empty() {
                    parts.push(free_space);
                }
                ui.label(
                    RichText::new(parts.join("  •  "))
                        .size(11.0)
                        .color(p.text_muted),
                );

                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let hidden_lbl = if app.show_hidden {
                        tr(lang, "Ocultos: Visíveis (Ctrl+H)", "Hidden: Visible (Ctrl+H)")
                    } else {
                        tr(lang, "Espaço: Quick Look", "Space: Quick Look")
                    };
                    ui.label(RichText::new(hidden_lbl).size(11.0).color(p.text_muted));
                });
            });
        });

    if let Some((sources, dest, is_move)) = transfer_req {
        app.start_async_transfer(sources, dest, is_move, ctx);
    }
}

fn render_copy_progress(app: &AetherApp, ctx: &egui::Context, p: &MacPalette) {
    let Some(job) = &app.copy_job else {
        return;
    };
    let prog = &job.latest;
    let frac = if prog.bytes_total > 0 {
        (prog.bytes_done as f32 / prog.bytes_total as f32).clamp(0.0, 1.0)
    } else {
        (prog.done_items as f32 / prog.total_items.max(1) as f32).clamp(0.0, 1.0)
    };
    let verb = if prog.is_move { "Movendo" } else { "Copiando" };

    egui::Area::new(egui::Id::new("aether_copy_progress"))
        .anchor(egui::Align2::RIGHT_BOTTOM, vec2(-16.0, -38.0))
        .show(ctx, |ui| {
            Frame::NONE
                .fill(p.bg_popup)
                .corner_radius(CornerRadius::same(12))
                .inner_margin(Margin::symmetric(14, 10))
                .stroke(Stroke::new(1.0_f32, p.border_strong))
                .show(ui, |ui| {
                    ui.set_width(270.0);
                    ui.label(
                        RichText::new(format!("{} — {}", verb, prog.current_name))
                            .strong()
                            .size(12.0)
                            .color(p.text_primary),
                    );
                    ui.add_space(6.0);
                    ui.add(ProgressBar::new(frac).desired_height(6.0).fill(p.accent));
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new(format!(
                            "{} / {}  •  {}/{} itens",
                            format_size(prog.bytes_done),
                            format_size(prog.bytes_total),
                            prog.done_items,
                            prog.total_items
                        ))
                        .size(11.0)
                        .color(p.text_muted),
                    );
                });
        });
}

fn render_drag_badge(app: &AetherApp, ctx: &egui::Context, p: &MacPalette) {
    let pos_id = egui::Id::new("aether_drag_smooth_pos");
    let Some(paths) = &app.dragging_paths else {
        ctx.data_mut(|d| d.remove::<egui::Pos2>(pos_id));
        return;
    };
    let Some(target_pos) = ctx.pointer_hover_pos() else {
        return;
    };
    let Some(first) = paths.first() else {
        return;
    };

    // Smooth macOS-like spring-follow interpolation toward cursor
    let cur_pos: egui::Pos2 = ctx.data_mut(|d| {
        let prev = d.get_temp::<egui::Pos2>(pos_id).unwrap_or(target_pos);
        let next = prev + (target_pos - prev) * 0.42;
        d.insert_temp(pos_id, next);
        next
    });
    if cur_pos.distance(target_pos) > 0.5 {
        ctx.request_repaint();
    }

    let is_copy = ctx.input(|i| i.modifiers.ctrl);
    let is_dir = first.is_dir();
    let name = first
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("Item")
        .to_string();
    let short_name = if name.chars().count() > 16 {
        let mut s: String = name.chars().take(15).collect();
        s.push('…');
        s
    } else {
        name
    };
    let count = paths.len();

    let painter = ctx.layer_painter(egui::LayerId::new(
        egui::Order::Tooltip,
        egui::Id::new("aether_drag_ghost"),
    ));

    // Look up actual child_count so the dragged folder is 100% identical to the real folder!
    let child_count = app
        .current_tab()
        .entries
        .iter()
        .find(|e| &e.path == first)
        .and_then(|e| e.child_count);

    // Center the full-size dragged folder/file right on the cursor (zero miniature!)
    let center = cur_pos + vec2(0.0, -6.0);
    let card_size = if is_dir { vec2(124.0, 98.0) } else { vec2(96.0, 84.0) };
    let card_rect = Rect::from_center_size(center, card_size);

    // Stacked card silhouette behind if dragging multiple items
    if count > 1 {
        let back_rect = card_rect.translate(vec2(6.0, -5.0));
        painter.rect_filled(
            back_rect.translate(vec2(0.0, 5.0)),
            CornerRadius::same(12),
            Color32::from_rgba_unmultiplied(0, 0, 0, 48),
        );
        painter.rect_filled(
            back_rect,
            CornerRadius::same(11),
            Color32::from_rgba_unmultiplied(
                p.bg_card.r(),
                p.bg_card.g(),
                p.bg_card.b(),
                215,
            ),
        );
        painter.rect_stroke(
            back_rect,
            CornerRadius::same(11),
            Stroke::new(1.0_f32, p.border_strong),
            egui::StrokeKind::Inside,
        );
    }

    // Floating soft lift shadow under the dragged item
    painter.rect_filled(
        card_rect.translate(vec2(0.0, 8.0)).expand(2.0),
        CornerRadius::same(14),
        Color32::from_rgba_unmultiplied(0, 0, 0, 65),
    );

    if is_dir {
        paint_fileos_folder_card(&painter, card_rect, child_count, true, true, p);
    } else {
        painter.rect_filled(
            card_rect,
            CornerRadius::same(12),
            Color32::from_rgba_unmultiplied(
                p.bg_card.r(),
                p.bg_card.g(),
                p.bg_card.b(),
                235,
            ),
        );
        painter.rect_stroke(
            card_rect,
            CornerRadius::same(12),
            Stroke::new(1.2_f32, p.accent),
            egui::StrokeKind::Inside,
        );
        let icon_r = Rect::from_center_size(card_rect.center(), vec2(36.0, 42.0));
        paint_file_icon(&painter, icon_r, FileKind::from_path(first, false), p);
    }

    // Crisp name pill underneath the dragged folder/file
    let lbl_galley = painter.layout_no_wrap(
        short_name,
        egui::FontId::proportional(11.5),
        Color32::WHITE,
    );
    let pill_w = (lbl_galley.size().x + 16.0).max(46.0);
    let pill_rect = Rect::from_center_size(
        egui::pos2(center.x, card_rect.max.y + 13.0),
        vec2(pill_w, 20.0),
    );
    painter.rect_filled(
        pill_rect.translate(vec2(0.0, 2.0)),
        CornerRadius::same(10),
        Color32::from_rgba_unmultiplied(0, 0, 0, 70),
    );
    painter.rect_filled(pill_rect, CornerRadius::same(10), p.accent);
    painter.galley(
        egui::pos2(
            pill_rect.center().x - lbl_galley.size().x * 0.5,
            pill_rect.center().y - lbl_galley.size().y * 0.5,
        ),
        lbl_galley,
        Color32::WHITE,
    );

    // Top-right red/accent count badge when dragging 2+ items
    if count > 1 {
        let badge_c = egui::pos2(card_rect.max.x + 2.0, card_rect.min.y + 2.0);
        painter.circle_filled(badge_c, 10.5, p.danger);
        painter.circle_stroke(badge_c, 10.5, Stroke::new(1.5_f32, Color32::WHITE));
        painter.text(
            badge_c,
            egui::Align2::CENTER_CENTER,
            count.to_string(),
            egui::FontId::proportional(11.0),
            Color32::WHITE,
        );
    }

    // Top-left macOS green "+" badge when holding Ctrl (Copy)
    if is_copy {
        let plus_c = egui::pos2(card_rect.min.x - 2.0, card_rect.min.y + 2.0);
        let green = Color32::from_rgb(48, 209, 88);
        painter.circle_filled(plus_c, 10.0, green);
        painter.circle_stroke(plus_c, 10.0, Stroke::new(1.5_f32, Color32::WHITE));
        let st = Stroke::new(2.0_f32, Color32::WHITE);
        painter.line_segment(
            [plus_c - vec2(4.2, 0.0), plus_c + vec2(4.2, 0.0)],
            st,
        );
        painter.line_segment(
            [plus_c - vec2(0.0, 4.2), plus_c + vec2(0.0, 4.2)],
            st,
        );
    }
}

fn render_toast(app: &mut AetherApp, ctx: &egui::Context, p: &MacPalette) {
    let Some((msg, since, is_err)) = &app.toast else {
        return;
    };
    if since.elapsed().as_secs_f32() > 3.2 {
        app.toast = None;
        return;
    }

    let bg = if *is_err { p.danger } else { p.bg_popup };
    let fg = if *is_err { Color32::WHITE } else { p.text_primary };

    egui::Area::new(egui::Id::new("aether_toast"))
        .anchor(egui::Align2::CENTER_BOTTOM, vec2(0.0, -38.0))
        .show(ctx, |ui| {
            Frame::NONE
                .fill(bg)
                .corner_radius(CornerRadius::same(10))
                .inner_margin(Margin::symmetric(14, 8))
                .stroke(Stroke::new(1.0_f32, p.border_strong))
                .show(ui, |ui| {
                    ui.label(RichText::new(msg).size(12.5).color(fg));
                });
        });

    ctx.request_repaint_after(std::time::Duration::from_millis(250));
}

fn handle_frameless_resize(app: &AetherApp, ctx: &egui::Context) {
    if app.is_maximized {
        return;
    }
    let rect = ctx.screen_rect();
    let b = 6.0_f32;
    let c = 12.0_f32;

    let zones: [(Rect, ResizeDirection, CursorIcon); 8] = [
        (
            Rect::from_min_max(rect.left_top(), rect.left_top() + vec2(c, c)),
            ResizeDirection::NorthWest,
            CursorIcon::ResizeNwSe,
        ),
        (
            Rect::from_min_max(rect.right_top() - vec2(c, 0.0), rect.right_top() + vec2(0.0, c)),
            ResizeDirection::NorthEast,
            CursorIcon::ResizeNeSw,
        ),
        (
            Rect::from_min_max(
                rect.left_bottom() - vec2(0.0, c),
                rect.left_bottom() + vec2(c, 0.0),
            ),
            ResizeDirection::SouthWest,
            CursorIcon::ResizeNeSw,
        ),
        (
            Rect::from_min_max(rect.right_bottom() - vec2(c, c), rect.right_bottom()),
            ResizeDirection::SouthEast,
            CursorIcon::ResizeNwSe,
        ),
        (
            Rect::from_min_max(
                rect.left_top() + vec2(c, 0.0),
                rect.right_top() + vec2(-c, b),
            ),
            ResizeDirection::North,
            CursorIcon::ResizeVertical,
        ),
        (
            Rect::from_min_max(
                rect.left_bottom() + vec2(c, -b),
                rect.right_bottom() - vec2(c, 0.0),
            ),
            ResizeDirection::South,
            CursorIcon::ResizeVertical,
        ),
        (
            Rect::from_min_max(
                rect.left_top() + vec2(0.0, c),
                rect.left_bottom() + vec2(b, -c),
            ),
            ResizeDirection::West,
            CursorIcon::ResizeHorizontal,
        ),
        (
            Rect::from_min_max(
                rect.right_top() + vec2(-b, c),
                rect.right_bottom() - vec2(0.0, c),
            ),
            ResizeDirection::East,
            CursorIcon::ResizeHorizontal,
        ),
    ];

    egui::Area::new(egui::Id::new("frameless_resize_handles"))
        .order(egui::Order::Foreground)
        .fixed_pos(rect.min)
        .show(ctx, |ui| {
            for (idx, (zone_rect, dir, cursor)) in zones.into_iter().enumerate() {
                let resp = ui.interact(
                    zone_rect,
                    egui::Id::new(("resize_zone", idx)),
                    Sense::drag(),
                );
                if resp.hovered() {
                    ctx.set_cursor_icon(cursor);
                }
                if resp.drag_started() {
                    ctx.send_viewport_cmd(ViewportCommand::BeginResize(dir));
                }
            }
        });
}
