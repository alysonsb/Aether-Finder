use egui::{
    pos2, vec2, Align, Align2, Button, Color32, CornerRadius, FontId, Frame, Key, Layout, Margin,
    Painter, Rect, RichText, ScrollArea, Sense, Stroke, StrokeKind, Ui,
};
use std::path::PathBuf;

use crate::cleaner::{CleanCategoryKind, StorageGroup};
use crate::fs_engine::format_size;
use crate::i18n::tr;
use crate::state::AetherApp;
use crate::theme::MacPalette;

pub fn render_smart_clean_view(app: &mut AetherApp, ctx: &egui::Context, p: &MacPalette) {
    if let Some(outcome) = app.smart_clean.poll() {
        let msg = if outcome.removed_count == 0 && outcome.skipped_in_use > 0 {
            format!(
                "Nenhum arquivo removido ({} em uso pelo sistema foram ignorados).",
                outcome.skipped_in_use
            )
        } else if outcome.skipped_in_use > 0 {
            format!(
                "{} item(ns) movidos para a Lixeira ({} liberados) · {} em uso ignorados.",
                outcome.removed_count,
                format_size(outcome.removed_bytes),
                outcome.skipped_in_use
            )
        } else {
            format!(
                "{} item(ns) movidos para a Lixeira ({} liberados)!",
                outcome.removed_count,
                format_size(outcome.removed_bytes)
            )
        };
        app.set_toast(msg, false);
        app.smart_clean.start_scan(ctx);
        app.refresh_all();
    }

    if ctx.input(|i| i.key_pressed(Key::Escape)) {
        app.smart_clean.selected_cats.clear();
    }

    // Bottom floating red action bar (slides up immediately when 1+ cards are selected — no popup window!)
    render_selected_red_bar(app, ctx, p);

    let content_frame = Frame::NONE
        .fill(p.bg_content)
        .inner_margin(Margin::symmetric(22, 16));

    egui::CentralPanel::default()
        .frame(content_frame)
        .show(ctx, |ui| {
            ScrollArea::vertical()
                .id_salt("smart_clean_scroll")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    let lang = app.lang();
                    let busy = app.smart_clean.scanning || app.smart_clean.cleaning;

                    // =========================================================
                    // 1. Header Row
                    // =========================================================
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.label(
                                RichText::new(tr(lang, "Limpeza Inteligente", "Smart Clean"))
                                    .strong()
                                    .size(20.0)
                                    .color(p.text_primary),
                            );
                            ui.label(
                                RichText::new(tr(
                                    lang,
                                    "Selecione um ou mais cartões abaixo para liberar espaço — tudo vai com segurança para a Lixeira.",
                                    "Select one or more cards below to free up space — everything goes safely to the Recycle Bin.",
                                ))
                                .size(12.0)
                                .color(p.text_secondary),
                            );
                        });

                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            let btn_lbl = if app.smart_clean.cleaning {
                                tr(lang, "Limpando...", "Cleaning...")
                            } else if app.smart_clean.scanning {
                                tr(lang, "Analisando...", "Scanning...")
                            } else {
                                tr(lang, "Analisar Novamente", "Scan Again")
                            };
                            if ui
                                .add_enabled(
                                    !busy,
                                    Button::new(
                                        RichText::new(btn_lbl).size(12.0).color(p.text_primary),
                                    )
                                    .fill(p.bg_card)
                                    .corner_radius(CornerRadius::same(10))
                                    .stroke(Stroke::new(1.0_f32, p.border_subtle))
                                    .min_size(vec2(132.0, 28.0)),
                                )
                                .clicked()
                            {
                                app.smart_clean.start_scan(ctx);
                            }
                        });
                    });

                    ui.add_space(16.0);

                    // =========================================================
                    // 2. Storage Summary Card
                    // =========================================================
                    let primary_drive = app.drives.first().cloned();
                    let reclaimable_safe = app
                        .smart_clean
                        .report
                        .as_ref()
                        .map(|r| r.reclaimable_safe_bytes)
                        .unwrap_or(0);
                    let user_files = app
                        .smart_clean
                        .report
                        .as_ref()
                        .map(|r| r.user_files_bytes)
                        .unwrap_or(0);

                    let mut trigger_clean_all_safe = false;
                    let mut open_folder_target: Option<PathBuf> = None;
                    let mut trigger_breakdown_scan = false;

                    Frame::NONE
                        .fill(p.bg_card)
                        .corner_radius(CornerRadius::same(14))
                        .inner_margin(Margin::symmetric(18, 16))
                        .stroke(Stroke::new(
                            1.0_f32,
                            if app.smart_clean.breakdown_expanded {
                                p.accent
                            } else {
                                p.border_subtle
                            },
                        ))
                        .show(ui, |ui| {
                            if let Some(drive) = &primary_drive {
                                let used = drive.total_bytes.saturating_sub(drive.free_bytes);
                                ui.horizontal(|ui| {
                                    ui.label(
                                        RichText::new(format_size(drive.free_bytes))
                                            .strong()
                                            .size(22.0)
                                            .color(p.text_primary),
                                    );
                                    ui.add_space(4.0);
                                    ui.label(
                                        RichText::new(format!(
                                            "{} {} {} {} ({})  ·  {} {}",
                                            tr(lang, "livres de", "free of"),
                                            format_size(drive.total_bytes),
                                            tr(lang, "em", "on"),
                                            drive.label,
                                            drive.letter,
                                            format_size(used),
                                            tr(lang, "usados", "used")
                                        ))
                                        .size(12.5)
                                        .color(p.text_secondary),
                                    );

                                    ui.with_layout(
                                        Layout::right_to_left(Align::Center),
                                        |ui| {
                                            ui.spacing_mut().item_spacing.x = 8.0;
                                            let exp_lbl = if app.smart_clean.breakdown_expanded {
                                                tr(lang, "Ocultar detalhes", "Hide details")
                                            } else {
                                                tr(lang, "Ver o que ocupa espaço", "Inspect storage")
                                            };
                                            if ui
                                                .add(
                                                    Button::new(
                                                        RichText::new(exp_lbl)
                                                            .size(11.5)
                                                            .color(p.text_primary),
                                                    )
                                                    .fill(p.bg_input)
                                                    .stroke(Stroke::new(1.0_f32, p.border_subtle))
                                                    .corner_radius(CornerRadius::same(9))
                                                    .min_size(vec2(142.0, 28.0)),
                                                )
                                                .clicked()
                                            {
                                                app.smart_clean.breakdown_expanded =
                                                    !app.smart_clean.breakdown_expanded;
                                                if app.smart_clean.breakdown_expanded
                                                    && app.smart_clean.breakdown_items.is_none()
                                                {
                                                    trigger_breakdown_scan = true;
                                                }
                                            }

                                            if reclaimable_safe > 0 && !busy {
                                                if ui
                                                    .add(
                                                        Button::new(
                                                            RichText::new(format!(
                                                                "{} ({})",
                                                                tr(lang, "Limpar Itens Seguros", "Clean Safe Items"),
                                                                format_size(reclaimable_safe)
                                                            ))
                                                            .strong()
                                                            .size(12.0)
                                                            .color(Color32::WHITE),
                                                        )
                                                        .fill(Color32::from_rgb(46, 196, 112))
                                                        .corner_radius(CornerRadius::same(9))
                                                        .min_size(vec2(170.0, 28.0)),
                                                    )
                                                    .clicked()
                                                {
                                                    trigger_clean_all_safe = true;
                                                }
                                            }
                                        },
                                    );
                                });

                                ui.add_space(10.0);

                                let total = drive.total_bytes.max(1) as f64;
                                let frac_reclaim =
                                    ((reclaimable_safe as f64 / total) as f32).clamp(0.0, 0.35);
                                let frac_user =
                                    ((user_files as f64 / total) as f32).clamp(0.04, 0.45);
                                let frac_used_total = (used as f64 / total) as f32;
                                let remaining_used =
                                    (frac_used_total - frac_reclaim - frac_user).max(0.05);
                                let frac_apps = remaining_used * 0.42;
                                let frac_sys = remaining_used * 0.58;

                                let (bar_rect, bar_resp) = ui.allocate_exact_size(
                                    vec2(ui.available_width(), 16.0),
                                    Sense::click(),
                                );
                                if bar_resp.hovered() {
                                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                                }
                                if bar_resp
                                    .on_hover_text("Clique para expandir o mapa de uso de C:")
                                    .clicked()
                                {
                                    app.smart_clean.breakdown_expanded =
                                        !app.smart_clean.breakdown_expanded;
                                    if app.smart_clean.breakdown_expanded
                                        && app.smart_clean.breakdown_items.is_none()
                                    {
                                        trigger_breakdown_scan = true;
                                    }
                                }
                                ui.painter().rect_filled(
                                    bar_rect,
                                    CornerRadius::same(6),
                                    p.bg_input,
                                );

                                let segments: [(f32, Color32); 4] = [
                                    (frac_reclaim, Color32::from_rgb(56, 208, 122)),
                                    (frac_user, Color32::from_rgb(134, 114, 255)),
                                    (frac_apps, Color32::from_rgb(64, 156, 255)),
                                    (frac_sys, Color32::from_rgb(245, 166, 35)),
                                ];
                                let mut sx = bar_rect.min.x;
                                for (idx, (frac, col)) in segments.iter().enumerate() {
                                    let sw = (bar_rect.width() * *frac).min(bar_rect.max.x - sx);
                                    if sw <= 1.5 {
                                        continue;
                                    }
                                    let seg_r = Rect::from_min_size(
                                        pos2(sx, bar_rect.min.y),
                                        vec2((sw - 1.5).max(2.0), bar_rect.height()),
                                    );
                                    let cr = if idx == 0 {
                                        CornerRadius {
                                            nw: 6,
                                            sw: 6,
                                            ne: 2,
                                            se: 2,
                                        }
                                    } else {
                                        CornerRadius::same(2)
                                    };
                                    ui.painter().rect_filled(seg_r, cr, *col);
                                    sx += sw;
                                }

                                ui.add_space(8.0);
                                ui.horizontal_wrapped(|ui| {
                                    ui.spacing_mut().item_spacing.x = 14.0;
                                    legend_dot(
                                        ui,
                                        Color32::from_rgb(56, 208, 122),
                                        &format!("{} {}", tr(lang, "Pode liberar", "Reclaimable"), format_size(reclaimable_safe)),
                                        p,
                                    );
                                    if clickable_legend_dot(
                                        ui,
                                        Color32::from_rgb(134, 114, 255),
                                        &format!("{} {}", tr(lang, "Seus arquivos", "Your files"), format_size(user_files)),
                                        p,
                                    ) {
                                        app.smart_clean.breakdown_expanded = true;
                                        app.smart_clean.breakdown_filter =
                                            Some(StorageGroup::UserFiles);
                                        if app.smart_clean.breakdown_items.is_none() {
                                            trigger_breakdown_scan = true;
                                        }
                                    }
                                    if clickable_legend_dot(
                                        ui,
                                        Color32::from_rgb(64, 156, 255),
                                        "Apps & Caches",
                                        p,
                                    ) {
                                        app.smart_clean.breakdown_expanded = true;
                                        app.smart_clean.breakdown_filter =
                                            Some(StorageGroup::AppsAndCaches);
                                        if app.smart_clean.breakdown_items.is_none() {
                                            trigger_breakdown_scan = true;
                                        }
                                    }
                                    if clickable_legend_dot(
                                        ui,
                                        Color32::from_rgb(245, 166, 35),
                                        tr(lang, "Sistema Windows", "Windows System"),
                                        p,
                                    ) {
                                        app.smart_clean.breakdown_expanded = true;
                                        app.smart_clean.breakdown_filter =
                                            Some(StorageGroup::System);
                                        if app.smart_clean.breakdown_items.is_none() {
                                            trigger_breakdown_scan = true;
                                        }
                                    }
                                    legend_dot(
                                        ui,
                                        p.bg_input,
                                        &format!("{} {}", tr(lang, "Livre", "Free"), format_size(drive.free_bytes)),
                                        p,
                                    );
                                });

                                // EXPANDABLE C: STORAGE BREAKDOWN PANEL
                                if app.smart_clean.breakdown_expanded {
                                    ui.add_space(12.0);
                                    ui.separator();
                                    ui.add_space(10.0);

                                    ui.horizontal(|ui| {
                                        ui.spacing_mut().item_spacing.x = 6.0;
                                        let all_sel = app.smart_clean.breakdown_filter.is_none();
                                        if breakdown_filter_pill(ui, tr(lang, "Todos", "All"), all_sel, p) {
                                            app.smart_clean.breakdown_filter = None;
                                        }
                                        for grp in [
                                            StorageGroup::UserFiles,
                                            StorageGroup::AppsAndCaches,
                                            StorageGroup::System,
                                        ] {
                                            let sel = app.smart_clean.breakdown_filter == Some(grp);
                                            if breakdown_filter_pill(ui, grp.label_lang(lang), sel, p) {
                                                app.smart_clean.breakdown_filter =
                                                    if sel { None } else { Some(grp) };
                                            }
                                        }

                                        ui.with_layout(
                                            Layout::right_to_left(Align::Center),
                                            |ui| {
                                                if ui
                                                    .add_enabled(
                                                        !app.smart_clean.breakdown_scanning,
                                                        Button::new(
                                                            RichText::new(tr(lang, "Reanalisar", "Rescan"))
                                                                .size(11.0)
                                                                .color(p.text_secondary),
                                                        )
                                                        .fill(p.bg_input)
                                                        .corner_radius(CornerRadius::same(7)),
                                                    )
                                                    .clicked()
                                                {
                                                    trigger_breakdown_scan = true;
                                                }
                                            },
                                        );
                                    });

                                    ui.add_space(8.0);

                                    if app.smart_clean.breakdown_scanning {
                                        ui.horizontal(|ui| {
                                            ui.spinner();
                                            ui.add_space(6.0);
                                            ui.label(
                                                RichText::new(
                                                    "Calculando pastas, apps e caches em C:...",
                                                )
                                                .size(12.0)
                                                .color(p.text_muted),
                                            );
                                        });
                                    } else if let Some(items) = &app.smart_clean.breakdown_items {
                                        let filtered: Vec<_> = items
                                            .iter()
                                            .filter(|it| {
                                                app.smart_clean
                                                    .breakdown_filter
                                                    .map(|f| it.group == f)
                                                    .unwrap_or(true)
                                            })
                                            .take(40)
                                            .collect();

                                        let max_sz = filtered
                                            .iter()
                                            .map(|i| i.size)
                                            .max()
                                            .unwrap_or(1)
                                            .max(1);

                                        if filtered.is_empty() {
                                            ui.label(
                                                RichText::new("Nenhuma pasta grande encontrada nesta categoria.")
                                                    .size(12.0)
                                                    .color(p.text_muted),
                                            );
                                        } else {
                                            ScrollArea::vertical()
                                                .id_salt("c_breakdown_scroll")
                                                .max_height(260.0)
                                                .auto_shrink([false, true])
                                                .show(ui, |ui| {
                                                    ui.spacing_mut().item_spacing.y = 4.0;
                                                    let tw = ui.available_width();
                                                    for (idx, it) in filtered.iter().enumerate() {
                                                        let (r, resp) = ui.allocate_exact_size(
                                                            vec2(tw, 42.0),
                                                            Sense::hover(),
                                                        );
                                                        ui.painter().rect_filled(
                                                            r,
                                                            CornerRadius::same(9),
                                                            if resp.hovered() {
                                                                p.bg_hover
                                                            } else {
                                                                p.bg_content_alt
                                                            },
                                                        );

                                                        // Category color dot
                                                        ui.painter().circle_filled(
                                                            pos2(r.min.x + 14.0, r.center().y),
                                                            4.2,
                                                            it.group.color(),
                                                        );

                                                        // Folder/App Name + Path
                                                        let x_tx = r.min.x + 28.0;
                                                        let max_name_w = (tw - 310.0).max(120.0);
                                                        let max_ch = (max_name_w / 6.8) as usize;
                                                        ui.painter().text(
                                                            pos2(x_tx, r.min.y + 13.5),
                                                            Align2::LEFT_CENTER,
                                                            trunc_clean(&it.name, max_ch),
                                                            FontId::proportional(12.5),
                                                            p.text_primary,
                                                        );
                                                        ui.painter().text(
                                                            pos2(x_tx, r.min.y + 29.0),
                                                            Align2::LEFT_CENTER,
                                                            trunc_clean(
                                                                &it.path.to_string_lossy(),
                                                                max_ch + 12,
                                                            ),
                                                            FontId::proportional(10.5),
                                                            p.text_muted,
                                                        );

                                                        // Proportional bar + size
                                                        let x_size = r.max.x - 102.0;
                                                        let bar_w = 72.0_f32;
                                                        let br = Rect::from_min_size(
                                                            pos2(x_size - bar_w - 72.0, r.center().y - 2.5),
                                                            vec2(bar_w, 5.0),
                                                        );
                                                        ui.painter().rect_filled(
                                                            br,
                                                            CornerRadius::same(3),
                                                            p.bg_input,
                                                        );
                                                        let frac = (it.size as f32 / max_sz as f32)
                                                            .clamp(0.03, 1.0);
                                                        ui.painter().rect_filled(
                                                            Rect::from_min_size(
                                                                br.min,
                                                                vec2(br.width() * frac, br.height()),
                                                            ),
                                                            CornerRadius::same(3),
                                                            it.group.color(),
                                                        );
                                                        ui.painter().text(
                                                            pos2(x_size, r.center().y),
                                                            Align2::RIGHT_CENTER,
                                                            format_size(it.size),
                                                            FontId::proportional(12.0),
                                                            p.text_primary,
                                                        );

                                                        // "Abrir Pasta" button
                                                        let btn_rect = Rect::from_min_size(
                                                            pos2(r.max.x - 90.0, r.min.y + 8.0),
                                                            vec2(82.0, 26.0),
                                                        );
                                                        let mut b_ui = ui.new_child(
                                                            egui::UiBuilder::new()
                                                                .max_rect(btn_rect)
                                                                .layout(Layout::centered_and_justified(
                                                                    egui::Direction::LeftToRight,
                                                                ))
                                                                .id_salt(("open_brk", idx, &it.name)),
                                                        );
                                                        if b_ui
                                                            .add(
                                                                Button::new(
                                                                    RichText::new(tr(lang, "Abrir Pasta", "Open Folder"))
                                                                        .size(11.0)
                                                                        .color(p.text_primary),
                                                                )
                                                                .fill(p.bg_card)
                                                                .stroke(Stroke::new(
                                                                    1.0_f32,
                                                                    p.border_subtle,
                                                                ))
                                                                .corner_radius(CornerRadius::same(7)),
                                                            )
                                                            .clicked()
                                                        {
                                                            open_folder_target =
                                                                Some(it.path.clone());
                                                        }
                                                    }
                                                });
                                        }
                                    }
                                }
                            }
                        });

                    if trigger_breakdown_scan {
                        app.smart_clean.start_breakdown_scan(ctx);
                    }
                    if let Some(dir) = open_folder_target {
                        if dir.exists() && dir.is_dir() {
                            app.close_all_tools();
                            let h = app.show_hidden;
                            app.current_tab_mut().navigate_to(dir, h);
                            return;
                        }
                    }

                    if trigger_clean_all_safe {
                        clean_all_safe_items(app, ctx);
                        return;
                    }

                    ui.add_space(18.0);

                    if busy {
                        ui.add_space(36.0);
                        ui.vertical_centered(|ui| {
                            ui.spinner();
                            ui.add_space(10.0);
                            let msg = if app.smart_clean.cleaning {
                                tr(lang, "Movendo arquivos para a Lixeira em segundo plano...", "Moving files to Recycle Bin in background...")
                            } else {
                                tr(lang, "Analisando caches, temporários e instaladores...", "Scanning caches, temp files and installers...")
                            };
                            ui.label(RichText::new(msg).size(13.0).color(p.text_secondary));
                        });
                        return;
                    }

                    let Some(report) = app.smart_clean.report.clone() else {
                        return;
                    };

                    // =========================================================
                    // 3. Section: Seguro para limpar
                    // =========================================================
                    section_badge_header(
                        ui,
                        tr(lang, "Seguro para limpar", "Safe to clean"),
                        &format_size(report.reclaimable_safe_bytes),
                        Color32::from_rgb(48, 209, 118),
                        p,
                    );
                    ui.add_space(10.0);

                    let safe_cats: Vec<_> = report
                        .categories
                        .iter()
                        .filter(|c| c.kind.is_safe())
                        .collect();

                    let mut toggled_cat: Option<CleanCategoryKind> = None;

                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = vec2(12.0, 12.0);
                        for cat in safe_cats {
                            let is_sel = app.smart_clean.selected_cats.contains(&cat.kind);
                            if render_clean_card(ui, cat, is_sel, lang, p) {
                                toggled_cat = Some(cat.kind);
                            }
                        }
                    });

                    ui.add_space(20.0);

                    // =========================================================
                    // 4. Section: Sua decisão
                    // =========================================================
                    section_badge_header(
                        ui,
                        tr(lang, "Sua decisão", "Your call"),
                        &format_size(report.reclaimable_call_bytes),
                        Color32::from_rgb(255, 178, 48),
                        p,
                    );
                    ui.add_space(10.0);

                    let call_cats: Vec<_> = report
                        .categories
                        .iter()
                        .filter(|c| !c.kind.is_safe())
                        .collect();

                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = vec2(12.0, 12.0);
                        for cat in call_cats {
                            let is_sel = app.smart_clean.selected_cats.contains(&cat.kind);
                            if render_clean_card(ui, cat, is_sel, lang, p) {
                                toggled_cat = Some(cat.kind);
                            }
                        }
                    });

                    if let Some(kind) = toggled_cat {
                        if !app.smart_clean.selected_cats.remove(&kind) {
                            app.smart_clean.selected_cats.insert(kind);
                        }
                    }

                    ui.add_space(24.0);
                });
        });
}

/// Sleek red action strip docked right above the footer whenever 1+ categories are selected!
fn render_selected_red_bar(app: &mut AetherApp, ctx: &egui::Context, p: &MacPalette) {
    if app.smart_clean.selected_cats.is_empty()
        || app.smart_clean.cleaning
        || app.smart_clean.scanning
    {
        return;
    }

    let Some(report) = &app.smart_clean.report else {
        return;
    };

    let mut names = Vec::new();
    let mut total_items = 0usize;
    let mut total_bytes = 0u64;
    let mut items_to_clean: Vec<(PathBuf, u64)> = Vec::new();

    let lang = app.lang();
    for cat in &report.categories {
        if app.smart_clean.selected_cats.contains(&cat.kind) {
            names.push(cat.kind.title_lang(lang));
            total_items += cat.items.len();
            total_bytes += cat.total_bytes;
            for it in &cat.items {
                items_to_clean.push((it.path.clone(), it.size));
            }
        }
    }

    let mut do_clean = false;
    let mut do_cancel = false;

    let outer = Frame::NONE
        .fill(p.bg_content)
        .inner_margin(Margin::symmetric(20, 8));

    egui::TopBottomPanel::bottom("smart_clean_red_bar")
        .show_separator_line(false)
        .frame(outer)
        .show(ctx, |ui| {
            let red_bar = Frame::NONE
                .fill(Color32::from_rgb(218, 48, 56))
                .corner_radius(CornerRadius::same(12))
                .inner_margin(Margin::symmetric(16, 10))
                .stroke(Stroke::new(
                    1.0_f32,
                    Color32::from_rgba_unmultiplied(255, 255, 255, 55),
                ));

            red_bar.show(ui, |ui| {
                ui.horizontal_centered(|ui| {
                    let summary = format!(
                        "{}  ·  {} {}  ·  {} {}",
                        names.join(", "),
                        total_items,
                        tr(lang, "item(ns)", "item(s)"),
                        format_size(total_bytes),
                        tr(lang, "serão liberados", "will be freed")
                    );
                    ui.label(
                        RichText::new(summary)
                            .strong()
                            .size(12.5)
                            .color(Color32::WHITE),
                    );

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.spacing_mut().item_spacing.x = 8.0;

                        if ui
                            .add(
                                Button::new(
                                    RichText::new(tr(lang, "Cancelar", "Cancel")).size(12.0).color(Color32::WHITE),
                                )
                                .fill(Color32::from_rgba_unmultiplied(0, 0, 0, 55))
                                .corner_radius(CornerRadius::same(8))
                                .min_size(vec2(76.0, 28.0)),
                            )
                            .clicked()
                        {
                            do_cancel = true;
                        }

                        if ui
                            .add_enabled(
                                total_items > 0,
                                Button::new(
                                    RichText::new(format!(
                                        "{} ({})",
                                        tr(lang, "Excluir", "Clean"),
                                        format_size(total_bytes)
                                    ))
                                    .strong()
                                    .size(12.0)
                                    .color(Color32::from_rgb(196, 30, 38)),
                                )
                                .fill(Color32::WHITE)
                                .corner_radius(CornerRadius::same(8))
                                .min_size(vec2(124.0, 28.0)),
                            )
                            .clicked()
                        {
                            do_clean = true;
                        }
                    });
                });
            });
        });

    if do_cancel {
        app.smart_clean.selected_cats.clear();
    } else if do_clean {
        app.smart_clean.start_clean_job(items_to_clean, ctx);
    }
}

fn render_clean_card(
    ui: &mut Ui,
    cat: &crate::cleaner::CleanCategory,
    selected: bool,
    lang: crate::i18n::Lang,
    p: &MacPalette,
) -> bool {
    let card_w = 248.0_f32;
    let card_h = 152.0_f32;
    let (rect, resp) = ui.allocate_exact_size(vec2(card_w, card_h), Sense::click());

    let fill = if selected {
        Color32::from_rgba_unmultiplied(220, 56, 64, 34)
    } else if resp.hovered() {
        p.bg_input
    } else {
        p.bg_card
    };
    let stroke = if selected {
        Stroke::new(1.6_f32, Color32::from_rgb(235, 68, 74))
    } else {
        Stroke::new(1.0_f32, p.border_subtle)
    };
    ui.painter()
        .rect_filled(rect, CornerRadius::same(14), fill);
    ui.painter()
        .rect_stroke(rect, CornerRadius::same(14), stroke, StrokeKind::Inside);

    // Crisp vector mini trash-can badge in top-right when selected (zero missing glyphs!)
    if selected {
        let c = pos2(rect.max.x - 18.0, rect.min.y + 18.0);
        ui.painter()
            .circle_filled(c, 10.5, Color32::from_rgb(230, 56, 64));
        let bin = Rect::from_center_size(c + vec2(0.0, 1.5), vec2(8.0, 8.5));
        ui.painter().rect_stroke(
            bin,
            CornerRadius::same(1),
            Stroke::new(1.3_f32, Color32::WHITE),
            StrokeKind::Inside,
        );
        // Lid + handle
        ui.painter().line_segment(
            [pos2(bin.min.x - 1.5, bin.min.y - 1.5), pos2(bin.max.x + 1.5, bin.min.y - 1.5)],
            Stroke::new(1.3_f32, Color32::WHITE),
        );
        ui.painter().line_segment(
            [pos2(c.x - 1.5, bin.min.y - 3.0), pos2(c.x + 1.5, bin.min.y - 3.0)],
            Stroke::new(1.3_f32, Color32::WHITE),
        );
        // Inner vertical rib
        ui.painter().line_segment(
            [pos2(c.x, bin.min.y + 2.0), pos2(c.x, bin.max.y - 2.0)],
            Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 210)),
        );
    }

    let (front_c, back_c) = match cat.kind {
        CleanCategoryKind::TempFiles => (
            Color32::from_rgb(52, 206, 168),
            Color32::from_rgb(32, 164, 134),
        ),
        CleanCategoryKind::DevCaches => (
            Color32::from_rgb(64, 188, 178),
            Color32::from_rgb(38, 146, 140),
        ),
        CleanCategoryKind::Installers => (
            Color32::from_rgb(112, 126, 255),
            Color32::from_rgb(76, 88, 224),
        ),
        CleanCategoryKind::LargeFiles => (
            Color32::from_rgb(245, 96, 144),
            Color32::from_rgb(206, 58, 106),
        ),
        CleanCategoryKind::OldDownloads => (
            Color32::from_rgb(76, 168, 255),
            Color32::from_rgb(42, 128, 224),
        ),
    };
    let folder_r =
        Rect::from_center_size(pos2(rect.center().x, rect.min.y + 38.0), vec2(48.0, 38.0));
    paint_mini_3d_folder(ui.painter(), folder_r, front_c, back_c);

    ui.painter().text(
        pos2(rect.center().x, rect.min.y + 74.0),
        Align2::CENTER_CENTER,
        cat.kind.title_lang(lang),
        FontId::proportional(13.0),
        p.text_primary,
    );
    ui.painter().text(
        pos2(rect.center().x, rect.min.y + 92.0),
        Align2::CENTER_CENTER,
        format!("{} {}", cat.items.len(), tr(lang, "itens · clique para selecionar", "items · click to select")),
        FontId::proportional(10.5),
        p.text_muted,
    );

    ui.painter().text(
        pos2(rect.min.x + 14.0, rect.max.y - 20.0),
        Align2::LEFT_CENTER,
        format_size(cat.total_bytes),
        FontId::proportional(13.5),
        p.text_primary,
    );

    let (pill_txt, pill_bg, pill_fg) = if cat.kind.is_safe() {
        (
            tr(lang, "Seguro", "Safe"),
            Color32::from_rgba_unmultiplied(48, 209, 118, 34),
            Color32::from_rgb(48, 209, 118),
        )
    } else {
        (
            tr(lang, "Revisar", "Review"),
            Color32::from_rgba_unmultiplied(255, 178, 48, 34),
            Color32::from_rgb(255, 178, 48),
        )
    };
    let pill_r = Rect::from_min_size(pos2(rect.max.x - 84.0, rect.max.y - 30.0), vec2(70.0, 20.0));
    ui.painter()
        .rect_filled(pill_r, CornerRadius::same(10), pill_bg);
    ui.painter().text(
        pill_r.center(),
        Align2::CENTER_CENTER,
        pill_txt,
        FontId::proportional(10.5),
        pill_fg,
    );

    resp.clicked()
}

fn clean_all_safe_items(app: &mut AetherApp, ctx: &egui::Context) {
    let items: Vec<(PathBuf, u64)> = app
        .smart_clean
        .report
        .as_ref()
        .map(|r| {
            r.categories
                .iter()
                .filter(|c| c.kind.is_safe())
                .flat_map(|c| c.items.iter().map(|i| (i.path.clone(), i.size)))
                .collect()
        })
        .unwrap_or_default();

    app.smart_clean.start_clean_job(items, ctx);
}

fn paint_mini_3d_folder(painter: &Painter, rect: Rect, front: Color32, back: Color32) {
    let w = rect.width();
    let h = rect.height();
    let tab = Rect::from_min_size(rect.min, vec2(w * 0.44, h * 0.30));
    painter.rect_filled(tab, CornerRadius::same(5), back);
    let body = Rect::from_min_size(rect.min + vec2(0.0, h * 0.14), vec2(w, h * 0.86));
    painter.rect_filled(body, CornerRadius::same(7), back);
    let paper = Rect::from_min_size(
        rect.min + vec2(w * 0.14, h * 0.22),
        vec2(w * 0.72, h * 0.40),
    );
    painter.rect_filled(paper, CornerRadius::same(3), Color32::WHITE);
    let pocket = Rect::from_min_size(rect.min + vec2(0.0, h * 0.36), vec2(w, h * 0.64));
    painter.rect_filled(pocket, CornerRadius::same(7), front);
    painter.line_segment(
        [
            pos2(pocket.min.x + 6.0, pocket.min.y + 1.0),
            pos2(pocket.max.x - 6.0, pocket.min.y + 1.0),
        ],
        Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 110)),
    );
}

fn section_badge_header(ui: &mut Ui, label: &str, size_str: &str, color: Color32, p: &MacPalette) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(label).strong().size(12.5).color(color));
        ui.add_space(6.0);
        ui.label(RichText::new(size_str).size(12.0).color(p.text_muted));
    });
}

fn legend_dot(ui: &mut Ui, color: Color32, text: &str, p: &MacPalette) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 5.0;
        let (r, _) = ui.allocate_exact_size(vec2(8.0, 8.0), Sense::hover());
        ui.painter().circle_filled(r.center(), 4.0, color);
        ui.label(RichText::new(text).size(11.0).color(p.text_secondary));
    });
}

fn clickable_legend_dot(ui: &mut Ui, color: Color32, text: &str, p: &MacPalette) -> bool {
    let mut clicked = false;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 5.0;
        let (r, _) = ui.allocate_exact_size(vec2(8.0, 8.0), Sense::hover());
        ui.painter().circle_filled(r.center(), 4.0, color);
        let resp = ui
            .add(
                Button::new(RichText::new(text).size(11.0).color(p.text_secondary))
                    .fill(Color32::TRANSPARENT)
                    .frame(false),
            )
            .on_hover_text("Clique para ver quais pastas e apps usam este espaço");
        if resp.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        if resp.clicked() {
            clicked = true;
        }
    });
    clicked
}

fn breakdown_filter_pill(ui: &mut Ui, label: &str, selected: bool, p: &MacPalette) -> bool {
    ui.add(
        Button::new(RichText::new(label).size(11.0).color(if selected {
            Color32::WHITE
        } else {
            p.text_secondary
        }))
        .fill(if selected { p.accent } else { p.bg_input })
        .corner_radius(CornerRadius::same(10)),
    )
    .clicked()
}

fn trunc_clean(s: &str, max_chars: usize) -> String {
    if s.chars().count() <= max_chars {
        s.to_string()
    } else {
        let mut out: String = s.chars().take(max_chars.saturating_sub(1)).collect();
        out.push('…');
        out
    }
}
