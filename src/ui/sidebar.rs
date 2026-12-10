use egui::{
    pos2, vec2, Align2, Color32, CornerRadius, FontId, Frame, Margin, Rect, RichText, ScrollArea,
    Sense, Stroke, StrokeKind, Ui, ViewportCommand,
};
use std::path::PathBuf;

use crate::fs_engine::format_size;
use crate::i18n::{tr, Lang};
use crate::icons::{paint_drive_icon, paint_sidebar_glyph, SidebarGlyph};
use crate::state::{ActiveDialog, AetherApp};
use crate::theme::MacPalette;

pub fn render_sidebar(app: &mut AetherApp, ctx: &egui::Context, p: &MacPalette) {
    // Outer transparent-tinted gutter so the Sidebar floats as a rounded macOS FileOS card!
    let outer_frame = Frame::NONE
        .fill(p.bg_window)
        .inner_margin(Margin {
            left: 10,
            right: 4,
            top: 10,
            bottom: 10,
        });

    let is_dragging = app.dragging_paths.is_some();
    let pointer_released = ctx.input(|i| i.pointer.any_released());
    let ctrl_held = ctx.input(|i| i.modifiers.ctrl);

    egui::SidePanel::left("macos_sidebar")
        .resizable(true)
        .show_separator_line(false)
        .default_width(232.0)
        .min_width(195.0)
        .max_width(310.0)
        .frame(outer_frame)
        .show(ctx, |ui| {
            // Floating rounded glass Sidebar card (exact FileOS layout!)
            let card_frame = Frame::NONE
                .fill(p.bg_sidebar)
                .corner_radius(CornerRadius::same(14))
                .inner_margin(Margin::symmetric(12, 12))
                .stroke(Stroke::new(1.0_f32, p.border_subtle));

            card_frame.show(ui, |ui| {
                ui.set_min_height(ui.available_height());

                let lang = app.lang();
                let current_dir = app.current_tab().current_dir.clone();
                let active_tag = app.current_tab().active_tag_filter.clone();
                let mut nav_target: Option<PathBuf> = None;
                let mut drop_target: Option<PathBuf> = None;
                let mut select_tag: Option<String> = None;
                let mut delete_tag_id: Option<String> = None;
                let mut open_tag_editor = false;
                let mut open_settings = false;
                let mut unpin_idx: Option<usize> = None;

                // 1. Traffic lights + draggable header inside the floating sidebar card
                let top_drag =
                    Rect::from_min_size(ui.cursor().min, vec2(ui.available_width(), 22.0));
                let drag_resp =
                    ui.interact(top_drag, egui::Id::new("sidebar_top_drag"), Sense::drag());
                if drag_resp.drag_started_by(egui::PointerButton::Primary) {
                    ctx.send_viewport_cmd(ViewportCommand::StartDrag);
                }

                draw_traffic_lights(app, ui, ctx, p);
                ui.add_space(12.0);

                // 2. Brand header ("Aether" + discreet vector Settings gear icon!)
                ui.horizontal(|ui| {
                    let (logo_r, _) = ui.allocate_exact_size(vec2(24.0, 24.0), Sense::hover());
                    ui.painter()
                        .rect_filled(logo_r, CornerRadius::same(7), p.accent);
                    ui.painter().rect_filled(
                        logo_r.shrink(5.5),
                        CornerRadius::same(3),
                        Color32::WHITE,
                    );
                    ui.add_space(5.0);
                    ui.label(
                        RichText::new("Aether")
                            .strong()
                            .size(15.0)
                            .color(p.text_primary),
                    );

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let (gr, gresp) = ui.allocate_exact_size(vec2(24.0, 24.0), Sense::click());
                        let is_open = matches!(app.dialog, ActiveDialog::Settings);
                        if is_open {
                            ui.painter()
                                .rect_filled(gr, CornerRadius::same(7), p.accent_soft);
                        } else if gresp.hovered() {
                            ui.painter()
                                .rect_filled(gr, CornerRadius::same(7), p.bg_hover);
                        }
                        let gcol = if is_open {
                            p.accent
                        } else if gresp.hovered() {
                            p.text_primary
                        } else {
                            p.text_muted
                        };
                        paint_gear_icon(ui.painter(), gr.center(), 6.5, gcol);
                        if gresp
                            .on_hover_text(tr(lang, "Ajustes e Preferências (Ctrl+,)", "Settings & Preferences (Ctrl+,)"))
                            .clicked()
                        {
                            open_settings = true;
                        }
                    });
                });

                ui.add_space(14.0);

                let drives_h = (app.drives.len().min(2) as f32 * 46.0 + 16.0).max(58.0);
                let scroll_h = (ui.available_height() - drives_h).max(120.0);

                ScrollArea::vertical()
                    .max_height(scroll_h)
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        // Fixados (Workspaces)
                        if !app.config.pinned.is_empty() {
                            section_header(ui, tr(lang, "Fixados", "Pinned"), p);
                            for (i, pin_path) in app.config.pinned.iter().enumerate() {
                                let label = pin_path
                                    .file_name()
                                    .and_then(|n| n.to_str())
                                    .unwrap_or("Pasta");
                                let active = active_tag.is_none() && current_dir == *pin_path;
                                let (rect, resp) =
                                    sidebar_item(ui, label, SidebarGlyph::Pin, active, p);
                                if is_dragging && resp.hovered() {
                                    draw_drop_ring(ui, rect, p);
                                    if pointer_released {
                                        drop_target = Some(pin_path.clone());
                                    }
                                }
                                if resp.clicked() {
                                    nav_target = Some(pin_path.clone());
                                }
                                resp.context_menu(|ui| {
                                    if ui.button("Remover dos Fixados").clicked() {
                                        unpin_idx = Some(i);
                                        ui.close_menu();
                                    }
                                });
                            }
                            ui.add_space(12.0);
                        }

                        // Favoritos
                        section_header(ui, tr(lang, "Favoritos", "Favorites"), p);
                        let any_tool_open = app.any_tool_open();
                        for fav in &app.favorites {
                            let active = !any_tool_open
                                && active_tag.is_none()
                                && current_dir == fav.path;
                            let fav_lbl = match (lang, fav.glyph) {
                                (Lang::En, SidebarGlyph::Home) => "Home",
                                (Lang::En, SidebarGlyph::Desktop) => "Desktop",
                                (Lang::En, SidebarGlyph::Documents) => "Documents",
                                (Lang::En, SidebarGlyph::Downloads) => "Downloads",
                                (Lang::En, SidebarGlyph::Pictures) => "Pictures",
                                (Lang::En, SidebarGlyph::Music) => "Music",
                                (Lang::En, SidebarGlyph::Videos) => "Videos",
                                _ => fav.label.as_str(),
                            };
                            let (rect, resp) =
                                sidebar_item(ui, fav_lbl, fav.glyph, active, p);
                            if is_dragging && resp.hovered() {
                                draw_drop_ring(ui, rect, p);
                                if pointer_released {
                                    drop_target = Some(fav.path.clone());
                                }
                            }
                            if resp.clicked() {
                                nav_target = Some(fav.path.clone());
                            }
                        }

                        // Ferramentas (FileOS Tools)
                        ui.add_space(14.0);
                        section_header(ui, tr(lang, "Ferramentas", "Tools"), p);
                        let (_, sc_resp) = sidebar_item(
                            ui,
                            tr(lang, "Liberar Espaço", "Free Up Space"),
                            SidebarGlyph::Gauge,
                            app.smart_clean_open,
                            p,
                        );
                        if sc_resp.clicked() {
                            app.close_all_tools();
                            app.smart_clean_open = true;
                            if app.smart_clean.report.is_none() && !app.smart_clean.scanning {
                                app.smart_clean.start_scan(ctx);
                            }
                        }

                        let (inst_rect, inst_resp) = sidebar_item(
                            ui,
                            tr(lang, "Instalados", "Installed"),
                            SidebarGlyph::Package,
                            app.installed_open,
                            p,
                        );
                        if let Some(rep) = &app.installed.report {
                            let count_col = if app.installed_open {
                                if app.theme == crate::theme::ThemeMode::Dark {
                                    Color32::WHITE
                                } else {
                                    p.accent
                                }
                            } else {
                                p.text_muted
                            };
                            ui.painter().text(
                                pos2(inst_rect.max.x - 10.0, inst_rect.center().y),
                                Align2::RIGHT_CENTER,
                                rep.items.len().to_string(),
                                FontId::proportional(11.0),
                                count_col,
                            );
                        }
                        if inst_resp.clicked() {
                            app.close_all_tools();
                            app.installed_open = true;
                            if app.installed.report.is_none() && !app.installed.scanning {
                                app.installed.start_scan(ctx);
                            }
                        }

                        let (_, disks_resp) = sidebar_item(
                            ui,
                            tr(lang, "Discos", "Disks"),
                            SidebarGlyph::Disk,
                            app.disks_open,
                            p,
                        );
                        if disks_resp.clicked() {
                            app.close_all_tools();
                            app.disks_open = true;
                            if app.disks.report.is_none() && !app.disks.scanning {
                                app.disks.start_scan(ctx);
                            }
                        }

                        let (_, rec_resp) = sidebar_item(
                            ui,
                            tr(lang, "Recuperação", "Recovery"),
                            SidebarGlyph::Restore,
                            app.recovery_open,
                            p,
                        );
                        if rec_resp.clicked() {
                            app.close_all_tools();
                            app.recovery_open = true;
                            if app.recovery.report.is_none() && !app.recovery.scanning {
                                app.recovery.start_scan(ctx);
                            }
                        }

                        // Etiquetas (Customizable Tags)
                        ui.add_space(14.0);
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(tr(lang, "Etiquetas", "Tags"))
                                    .size(11.0)
                                    .strong()
                                    .color(p.text_muted),
                            );
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if ui
                                        .add(
                                            egui::Button::new(
                                                RichText::new(tr(lang, "Editar", "Edit"))
                                                    .size(10.5)
                                                    .color(p.accent),
                                            )
                                            .fill(Color32::TRANSPARENT)
                                            .frame(false),
                                        )
                                        .on_hover_text(tr(
                                            lang,
                                            "Personalizar nomes, cores e criar etiquetas",
                                            "Customize tag names, colors and create tags",
                                        ))
                                        .clicked()
                                    {
                                        open_tag_editor = true;
                                    }
                                },
                            );
                        });
                        ui.add_space(4.0);

                        let active_text_col = if app.theme == crate::theme::ThemeMode::Dark {
                            Color32::WHITE
                        } else {
                            p.accent
                        };
                        let tag_defs_snapshot = app.config.tag_defs.clone();
                        for tag in &tag_defs_snapshot {
                            let count = app
                                .config
                                .file_tags
                                .values()
                                .filter(|t| t.as_str() == tag.id.as_str())
                                .count();
                            let active = active_tag.as_deref() == Some(tag.id.as_str());
                            let (rect, resp) = ui.allocate_exact_size(
                                vec2(ui.available_width(), 27.0),
                                Sense::click(),
                            );
                            if active {
                                paint_active_pill(ui, rect, p);
                            } else if resp.hovered() {
                                ui.painter()
                                    .rect_filled(rect, CornerRadius::same(9), p.bg_hover);
                            }

                            ui.painter().circle_filled(
                                rect.min + vec2(13.0, rect.height() * 0.5),
                                4.5,
                                tag.color(),
                            );
                            let tag_display = if lang == Lang::En {
                                match tag.label.as_str() {
                                    "Importante" => "Important",
                                    "Trabalho" => "Work",
                                    "Revisar" => "Review",
                                    "Pessoal" => "Personal",
                                    "Projeto" => "Project",
                                    "Ideia" => "Idea",
                                    other => other,
                                }
                            } else {
                                tag.label.as_str()
                            };
                            ui.painter().text(
                                rect.min + vec2(27.0, rect.height() * 0.5),
                                Align2::LEFT_CENTER,
                                tag_display,
                                FontId::proportional(12.5),
                                if active {
                                    active_text_col
                                } else {
                                    p.text_secondary
                                },
                            );
                            if count > 0 {
                                ui.painter().text(
                                    pos2(rect.max.x - 10.0, rect.center().y),
                                    Align2::RIGHT_CENTER,
                                    count.to_string(),
                                    FontId::proportional(11.0),
                                    if active { active_text_col } else { p.text_muted },
                                );
                            }
                            if resp.clicked() {
                                select_tag = Some(tag.id.clone());
                            }
                            resp.context_menu(|ui| {
                                if ui.button("Personalizar Etiquetas...").clicked() {
                                    open_tag_editor = true;
                                    ui.close_menu();
                                }
                                if ui.button("Remover esta etiqueta").clicked() {
                                    delete_tag_id = Some(tag.id.clone());
                                    ui.close_menu();
                                }
                            });
                        }
                    });

                // Bottom pinned Storage / Drives card inside the floating sidebar
                ui.add_space(4.0);
                ui.separator();
                ui.add_space(6.0);

                for drive in app.drives.iter().take(2) {
                    let active = active_tag.is_none() && current_dir == drive.path;
                    let (rect, resp) =
                        ui.allocate_exact_size(vec2(ui.available_width(), 42.0), Sense::click());

                    if active {
                        paint_active_pill(ui, rect, p);
                    } else if resp.hovered() {
                        ui.painter()
                            .rect_filled(rect, CornerRadius::same(8), p.bg_hover);
                    }
                    if is_dragging && resp.hovered() {
                        draw_drop_ring(ui, rect, p);
                        if pointer_released {
                            drop_target = Some(drive.path.clone());
                        }
                    }

                    let icon_rect =
                        Rect::from_min_size(rect.min + vec2(8.0, 11.0), vec2(18.0, 14.0));
                    paint_drive_icon(
                        ui.painter(),
                        icon_rect,
                        if active { Color32::WHITE } else { p.accent },
                    );

                    let title = format!("{} ({})", drive.label, drive.letter);
                    let drive_active_col = if app.theme == crate::theme::ThemeMode::Dark {
                        Color32::WHITE
                    } else {
                        p.accent
                    };
                    ui.painter().text(
                        rect.min + vec2(32.0, 6.0),
                        Align2::LEFT_TOP,
                        title,
                        FontId::proportional(12.0),
                        if active {
                            drive_active_col
                        } else {
                            p.text_primary
                        },
                    );

                    let free_lbl = format!(
                        "{} {}",
                        format_size(drive.free_bytes),
                        tr(lang, "livres", "free")
                    );
                    ui.painter().text(
                        pos2(rect.max.x - 6.0, rect.min.y + 12.0),
                        Align2::RIGHT_CENTER,
                        free_lbl,
                        FontId::proportional(10.0),
                        p.text_muted,
                    );

                    let bar_rect = Rect::from_min_size(
                        rect.min + vec2(32.0, 28.0),
                        vec2((rect.width() - 40.0).max(40.0), 4.0),
                    );
                    ui.painter()
                        .rect_filled(bar_rect, CornerRadius::same(2), p.bg_input);

                    let frac = drive.used_fraction().clamp(0.0, 1.0);
                    let fill_color = if frac > 0.88 { p.danger } else { p.accent };
                    let filled = Rect::from_min_size(
                        bar_rect.min,
                        vec2(bar_rect.width() * frac, bar_rect.height()),
                    );
                    ui.painter()
                        .rect_filled(filled, CornerRadius::same(2), fill_color);

                    if resp.clicked() {
                        nav_target = Some(drive.path.clone());
                    }
                }

                if let Some(idx) = unpin_idx {
                    app.config.pinned.remove(idx);
                    app.config.save();
                }
                if let Some(target) = drop_target {
                    if let Some(paths) = app.dragging_paths.take() {
                        app.start_async_transfer(paths, target, !ctrl_held, ctx);
                    }
                }
                if let Some(target) = nav_target {
                    app.close_all_tools();
                    let h = app.show_hidden;
                    app.current_tab_mut().navigate_to(target, h);
                }
                if let Some(tag_id) = select_tag {
                    app.close_all_tools();
                    let tab = app.current_tab_mut();
                    tab.active_tag_filter = Some(tag_id);
                    tab.selected.clear();
                    tab.primary_selected = None;
                }
                if let Some(del_id) = delete_tag_id {
                    app.config.delete_tag_def(&del_id);
                    if app.current_tab().active_tag_filter.as_deref() == Some(del_id.as_str()) {
                        app.current_tab_mut().active_tag_filter = None;
                    }
                    app.set_toast("Etiqueta removida.", false);
                }
                if open_tag_editor {
                    app.dialog = ActiveDialog::EditTags {
                        new_name: String::new(),
                        new_rgb: [104, 90, 238],
                        picking_color_for: None,
                    };
                }
                if open_settings {
                    app.dialog = ActiveDialog::Settings;
                }
            });
        });
}

fn paint_gear_icon(painter: &egui::Painter, c: egui::Pos2, r: f32, color: Color32) {
    let st = Stroke::new(1.4_f32, color);
    painter.circle_stroke(c, r * 0.58, st);
    for i in 0..8 {
        let ang = (i as f32) * std::f32::consts::FRAC_PI_4;
        let p0 = pos2(c.x + ang.cos() * (r * 0.68), c.y + ang.sin() * (r * 0.68));
        let p1 = pos2(c.x + ang.cos() * r, c.y + ang.sin() * r);
        painter.line_segment([p0, p1], Stroke::new(1.7_f32, color));
    }
}

fn draw_traffic_lights(app: &mut AetherApp, ui: &mut Ui, ctx: &egui::Context, p: &MacPalette) {
    let buttons = [
        (p.traffic_red, "Fechar", 0),
        (p.traffic_yellow, "Minimizar", 1),
        (p.traffic_green, "Maximizar / Restaurar", 2),
    ];

    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 7.0;
        for (color, tip, action) in buttons {
            let (rect, resp) = ui.allocate_exact_size(vec2(12.5, 12.5), Sense::click());
            let painter = ui.painter();
            painter.circle_filled(rect.center(), 6.0, color);
            painter.circle_stroke(
                rect.center(),
                6.0,
                Stroke::new(0.6_f32, Color32::from_rgba_unmultiplied(0, 0, 0, 55)),
            );

            if resp.hovered() {
                let sym = match action {
                    0 => "×",
                    1 => "−",
                    _ => "+",
                };
                painter.text(
                    rect.center() + vec2(0.0, -0.5),
                    Align2::CENTER_CENTER,
                    sym,
                    FontId::proportional(9.5),
                    Color32::from_rgba_unmultiplied(40, 20, 10, 210),
                );
            }

            if resp.on_hover_text(tip).clicked() {
                match action {
                    0 => ctx.send_viewport_cmd(ViewportCommand::Close),
                    1 => ctx.send_viewport_cmd(ViewportCommand::Minimized(true)),
                    _ => {
                        app.is_maximized = !app.is_maximized;
                        ctx.send_viewport_cmd(ViewportCommand::Maximized(app.is_maximized));
                    }
                }
            }
        }
    });
}

fn paint_active_pill(ui: &Ui, rect: Rect, p: &MacPalette) {
    ui.painter()
        .rect_filled(rect, CornerRadius::same(9), p.accent_soft);
    ui.painter().rect_stroke(
        rect,
        CornerRadius::same(9),
        Stroke::new(
            1.0_f32,
            Color32::from_rgba_unmultiplied(p.accent.r(), p.accent.g(), p.accent.b(), 130),
        ),
        StrokeKind::Inside,
    );
}

fn draw_drop_ring(ui: &Ui, rect: Rect, p: &MacPalette) {
    ui.painter()
        .rect_filled(rect, CornerRadius::same(9), p.accent_soft);
    ui.painter().rect_stroke(
        rect,
        CornerRadius::same(9),
        Stroke::new(1.5_f32, p.accent),
        StrokeKind::Inside,
    );
}

fn section_header(ui: &mut Ui, title: &str, p: &MacPalette) {
    ui.add_space(2.0);
    ui.label(RichText::new(title).size(11.0).strong().color(p.text_muted));
    ui.add_space(4.0);
}

fn sidebar_item(
    ui: &mut Ui,
    label: &str,
    glyph: SidebarGlyph,
    active: bool,
    p: &MacPalette,
) -> (Rect, egui::Response) {
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 29.0), Sense::click());

    if active {
        paint_active_pill(ui, rect, p);
    } else if resp.hovered() {
        ui.painter()
            .rect_filled(rect, CornerRadius::same(9), p.bg_hover);
    }

    let icon_rect = Rect::from_min_size(rect.min + vec2(9.0, 6.5), vec2(16.0, 16.0));
    let glyph_color = if active { p.accent } else { p.text_secondary };
    paint_sidebar_glyph(ui.painter(), icon_rect, glyph, glyph_color);

    let is_light = p.bg_content.r() > 200;
    let text_color = if active {
        if is_light {
            p.accent
        } else {
            Color32::WHITE
        }
    } else {
        p.text_primary
    };
    ui.painter().text(
        rect.min + vec2(32.0, rect.height() * 0.5),
        Align2::LEFT_CENTER,
        label,
        FontId::proportional(13.0),
        text_color,
    );

    (rect, resp)
}
