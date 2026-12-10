use egui::{
    pos2, vec2, Align, Align2, Button, Color32, CornerRadius, FontId, Frame, Layout, Margin, Rect,
    RichText, ScrollArea, Sense, Stroke, TextEdit,
};
use std::path::PathBuf;

use crate::fs_engine::format_size;
use crate::i18n::tr;
use crate::installed::{launch_uninstaller, InstalledSort};
use crate::state::AetherApp;
use crate::theme::MacPalette;

pub fn render_installed_view(app: &mut AetherApp, ctx: &egui::Context, p: &MacPalette) {
    app.installed.poll();
    if app.installed.report.is_none() && !app.installed.scanning {
        app.installed.start_scan(ctx);
    }

    let mut trigger_rescan = false;
    let mut open_folder_target: Option<PathBuf> = None;
    let mut uninstall_target: Option<(String, String)> = None;

    let content_frame = Frame::NONE
        .fill(p.bg_content)
        .inner_margin(Margin::symmetric(20, 10));

    egui::CentralPanel::default()
        .frame(content_frame)
        .show(ctx, |ui| {
            let lang = app.lang();
            // Scanning state
            if app.installed.scanning && app.installed.report.is_none() {
                ui.centered_and_justified(|ui| {
                    ui.vertical_centered(|ui| {
                        ui.spinner();
                        ui.add_space(10.0);
                        ui.label(
                            RichText::new(tr(
                                lang,
                                "Analisando programas e pacotes instalados...",
                                "Scanning installed apps and packages...",
                            ))
                                .size(14.0)
                                .strong()
                                .color(p.text_primary),
                        );
                        ui.add_space(4.0);
                        ui.label(
                            RichText::new(tr(
                                lang,
                                "Verificando Registro do Windows, WinGet, npm, pip e Cargo",
                                "Checking Windows Registry, WinGet, npm, pip and Cargo",
                            ))
                                .size(12.0)
                                .color(p.text_muted),
                        );
                    });
                });
                return;
            }

            let Some(report) = app.installed.report.clone() else {
                return;
            };

            // 1. Top Summary Card (FileOS Installed style)
            Frame::NONE
                .fill(p.bg_card)
                .corner_radius(CornerRadius::same(14))
                .inner_margin(Margin::symmetric(18, 14))
                .stroke(Stroke::new(1.0_f32, p.border_subtle))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(format!(
                                "{} {}",
                                report.items.len(),
                                tr(lang, "pacotes", "packages")
                            ))
                                .size(22.0)
                                .strong()
                                .color(p.text_primary),
                        );
                        ui.add_space(8.0);
                        ui.label(
                            RichText::new(format!(
                                "{} {} {} {}",
                                format_size(report.total_bytes),
                                tr(lang, "no Windows, de", "on Windows, from"),
                                report.by_source.len(),
                                tr(lang, "origens", "sources")
                            ))
                            .size(13.0)
                            .color(p.text_muted),
                        );

                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if ui
                                .add_enabled(
                                    !app.installed.scanning,
                                    Button::new(
                                        RichText::new(if app.installed.scanning {
                                            tr(lang, "Analisando...", "Scanning...")
                                        } else {
                                            tr(lang, "Atualizar", "Refresh")
                                        })
                                        .size(12.0)
                                        .color(p.text_primary),
                                    )
                                    .fill(p.bg_input)
                                    .stroke(Stroke::new(1.0_f32, p.border_subtle))
                                    .corner_radius(CornerRadius::same(8)),
                                )
                                .clicked()
                            {
                                trigger_rescan = true;
                            }
                        });
                    });

                    ui.add_space(12.0);

                    // Multi-color segmented storage bar
                    let bar_w = ui.available_width();
                    let (bar_rect, _) = ui.allocate_exact_size(vec2(bar_w, 10.0), Sense::hover());
                    ui.painter()
                        .rect_filled(bar_rect, CornerRadius::same(5), p.bg_input);

                    if report.total_bytes > 0 {
                        let mut x = bar_rect.min.x;
                        let total_f = report.total_bytes as f32;
                        for (idx, (src, _, bytes)) in report.by_source.iter().enumerate() {
                            if *bytes == 0 {
                                continue;
                            }
                            let seg_w = ((bar_rect.width() * (*bytes as f32 / total_f)).max(6.0))
                                .min(bar_rect.max.x - x);
                            if seg_w <= 0.5 {
                                continue;
                            }
                            let seg_r = Rect::from_min_size(
                                pos2(x, bar_rect.min.y),
                                vec2((seg_w - 2.0).max(2.0), bar_rect.height()),
                            );
                            let cr = if idx == 0 {
                                CornerRadius {
                                    nw: 5,
                                    sw: 5,
                                    ne: 2,
                                    se: 2,
                                }
                            } else {
                                CornerRadius::same(2)
                            };
                            ui.painter().rect_filled(seg_r, cr, src.color());
                            x += seg_w;
                        }
                    }

                    ui.add_space(12.0);

                    // Source breakdown badges
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = vec2(8.0, 6.0);
                        for (src, cnt, bytes) in &report.by_source {
                            let selected = app.installed.source_filter == Some(*src);
                            let fill = if selected { p.accent_soft } else { p.bg_input };
                            let stroke = if selected {
                                Stroke::new(1.0_f32, p.accent)
                            } else {
                                Stroke::new(1.0_f32, p.border_subtle)
                            };
                            let frame = Frame::NONE
                                .fill(fill)
                                .corner_radius(CornerRadius::same(8))
                                .inner_margin(Margin::symmetric(9, 4))
                                .stroke(stroke);

                            let ir = frame.show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    let (dr, _) =
                                        ui.allocate_exact_size(vec2(9.0, 9.0), Sense::hover());
                                    ui.painter().rect_filled(
                                        dr,
                                        CornerRadius::same(3),
                                        src.color(),
                                    );
                                    ui.label(
                                        RichText::new(src.label())
                                            .size(11.5)
                                            .strong()
                                            .color(p.text_primary),
                                    );
                                    ui.label(
                                        RichText::new(format!("{} · {}", cnt, format_size(*bytes)))
                                            .size(11.0)
                                            .color(p.text_muted),
                                    );
                                });
                            });
                            let resp = ir.response.interact(Sense::click());
                            if resp.clicked() {
                                app.installed.source_filter = if selected { None } else { Some(*src) };
                            }
                        }
                    });
                });

            ui.add_space(12.0);

            // 2. Filter Pills + Search Row
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;

                let all_sel = app.installed.source_filter.is_none();
                if filter_pill(
                    ui,
                    &format!("{}  {}", tr(lang, "Todos", "All"), report.items.len()),
                    all_sel,
                    p,
                ) {
                    app.installed.source_filter = None;
                }
                for (src, cnt, _) in &report.by_source {
                    let sel = app.installed.source_filter == Some(*src);
                    if filter_pill(ui, &format!("{}  {}", src.label(), cnt), sel, p) {
                        app.installed.source_filter = if sel { None } else { Some(*src) };
                    }
                }

                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    Frame::NONE
                        .fill(p.bg_input)
                        .corner_radius(CornerRadius::same(12))
                        .inner_margin(Margin::symmetric(10, 4))
                        .stroke(Stroke::new(1.0_f32, p.border_subtle))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                if !app.installed.search_query.is_empty() {
                                    if ui
                                        .add(
                                            Button::new(
                                                RichText::new("×").size(12.0).color(p.text_muted),
                                            )
                                            .fill(Color32::TRANSPARENT)
                                            .frame(false),
                                        )
                                        .clicked()
                                    {
                                        app.installed.search_query.clear();
                                    }
                                }
                                ui.add(
                                    TextEdit::singleline(&mut app.installed.search_query)
                                        .id(egui::Id::new("installed_search_input"))
                                        .desired_width(185.0)
                                        .frame(false)
                                        .hint_text(tr(lang, "Buscar pacote ou pasta...", "Search packages or folders...")),
                                );
                            });
                        });
                });
            });

            ui.add_space(10.0);

            // Filter & sort items
            let q = app.installed.search_query.trim().to_lowercase();
            let mut filtered: Vec<_> = report
                .items
                .iter()
                .filter(|it| {
                    if let Some(sf) = app.installed.source_filter {
                        if it.source != sf {
                            return false;
                        }
                    }
                    if q.is_empty() {
                        return true;
                    }
                    let dir_match = it
                        .install_dir
                        .as_ref()
                        .map(|d| d.to_string_lossy().to_lowercase().contains(&q))
                        .unwrap_or(false);
                    it.name.to_lowercase().contains(&q)
                        || it.summary.to_lowercase().contains(&q)
                        || it.source.label().to_lowercase().contains(&q)
                        || dir_match
                })
                .collect();

            match app.installed.sort {
                InstalledSort::SizeDesc => filtered.sort_by(|a, b| {
                    b.size_bytes
                        .cmp(&a.size_bytes)
                        .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
                }),
                InstalledSort::SizeAsc => filtered.sort_by(|a, b| {
                    a.size_bytes
                        .cmp(&b.size_bytes)
                        .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
                }),
                InstalledSort::DateDesc => filtered.sort_by(|a, b| {
                    b.installed_sort_key
                        .cmp(&a.installed_sort_key)
                        .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
                }),
                InstalledSort::DateAsc => filtered.sort_by(|a, b| {
                    let ak = if a.installed_sort_key == 0 { i64::MAX } else { a.installed_sort_key };
                    let bk = if b.installed_sort_key == 0 { i64::MAX } else { b.installed_sort_key };
                    ak.cmp(&bk)
                        .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
                }),
                InstalledSort::NameAsc => {
                    filtered.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
                }
                InstalledSort::NameDesc => {
                    filtered.sort_by(|a, b| b.name.to_lowercase().cmp(&a.name.to_lowercase()))
                }
            }

            let max_size = filtered
                .iter()
                .map(|i| i.size_bytes)
                .max()
                .unwrap_or(1)
                .max(1);

            // 3. Table Header Pill with inline clickable sort chevrons (exact column alignment!)
            Frame::NONE
                .fill(p.bg_card)
                .corner_radius(CornerRadius::same(10))
                .inner_margin(Margin::symmetric(0, 6))
                .stroke(Stroke::new(1.0_f32, p.border_subtle))
                .show(ui, |ui| {
                    let tw = ui.available_width();
                    let (hdr_r, _) = ui.allocate_exact_size(vec2(tw, 20.0), Sense::hover());
                    let actions_w = 148.0_f32;
                    let size_w = 135.0_f32;
                    let date_w = 88.0_f32;
                    let src_w = 94.0_f32;
                    let name_w = (tw - actions_w - size_w - date_w - src_w - 48.0).max(150.0);

                    let x0 = hdr_r.min.x + 14.0;
                    let x_src = x0 + name_w + 8.0;
                    let x_date = x_src + src_w;
                    let x_size_end = x_date + date_w + size_w;

                    // Clickable "Nome e Pasta Instalada" (A-Z / Z-A)
                    let name_rect =
                        Rect::from_min_size(pos2(x0, hdr_r.min.y), vec2(name_w, hdr_r.height()));
                    let name_active = matches!(
                        app.installed.sort,
                        InstalledSort::NameAsc | InstalledSort::NameDesc
                    );
                    let name_asc = app.installed.sort == InstalledSort::NameAsc;
                    if paint_sortable_header(
                        ui,
                        name_rect,
                        tr(lang, "Nome e Pasta Instalada", "Name & Install Folder"),
                        false,
                        name_active,
                        name_asc,
                        tr(lang, "Ordenar por ordem alfabética (A–Z / Z–A)", "Sort alphabetically (A–Z / Z–A)"),
                        p,
                    ) {
                        app.installed.sort = if app.installed.sort == InstalledSort::NameAsc {
                            InstalledSort::NameDesc
                        } else {
                            InstalledSort::NameAsc
                        };
                    }

                    // Static "Origem"
                    ui.painter().text(
                        pos2(x_src, hdr_r.center().y),
                        Align2::LEFT_CENTER,
                        tr(lang, "Origem", "Source"),
                        FontId::proportional(11.5),
                        p.text_muted,
                    );

                    // Clickable "Instalado" (Mais recente / Mais antigo)
                    let date_rect =
                        Rect::from_min_size(pos2(x_date, hdr_r.min.y), vec2(date_w, hdr_r.height()));
                    let date_active = matches!(
                        app.installed.sort,
                        InstalledSort::DateDesc | InstalledSort::DateAsc
                    );
                    let date_asc = app.installed.sort == InstalledSort::DateAsc;
                    if paint_sortable_header(
                        ui,
                        date_rect,
                        tr(lang, "Instalado", "Installed"),
                        false,
                        date_active,
                        date_asc,
                        tr(lang, "Ordenar por dia de instalação", "Sort by install date"),
                        p,
                    ) {
                        app.installed.sort = if app.installed.sort == InstalledSort::DateDesc {
                            InstalledSort::DateAsc
                        } else {
                            InstalledSort::DateDesc
                        };
                    }

                    // Clickable "Armazenamento" (Mais pesado / Mais leve)
                    let size_rect = Rect::from_min_size(
                        pos2(x_size_end - size_w, hdr_r.min.y),
                        vec2(size_w, hdr_r.height()),
                    );
                    let size_active = matches!(
                        app.installed.sort,
                        InstalledSort::SizeDesc | InstalledSort::SizeAsc
                    );
                    let size_asc = app.installed.sort == InstalledSort::SizeAsc;
                    if paint_sortable_header(
                        ui,
                        size_rect,
                        tr(lang, "Armazenamento", "Storage"),
                        true,
                        size_active,
                        size_asc,
                        tr(lang, "Ordenar por mais pesado ou mais leve", "Sort by size"),
                        p,
                    ) {
                        app.installed.sort = if app.installed.sort == InstalledSort::SizeDesc {
                            InstalledSort::SizeAsc
                        } else {
                            InstalledSort::SizeDesc
                        };
                    }

                    // Static "Ações"
                    ui.painter().text(
                        pos2(hdr_r.max.x - 14.0, hdr_r.center().y),
                        Align2::RIGHT_CENTER,
                        tr(lang, "Ações", "Actions"),
                        FontId::proportional(11.5),
                        p.text_muted,
                    );
                });

            ui.add_space(6.0);

            // 4. Scrollable Package Rows
            ScrollArea::vertical()
                .id_salt("installed_rows_scroll")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    if filtered.is_empty() {
                        ui.add_space(36.0);
                        ui.vertical_centered(|ui| {
                            ui.label(
                                RichText::new("Nenhum programa ou pacote encontrado com esse filtro.")
                                    .size(13.0)
                                    .color(p.text_muted),
                            );
                        });
                        return;
                    }

                    ui.spacing_mut().item_spacing.y = 4.0;
                    let tw = ui.available_width();
                    let actions_w = 148.0_f32;
                    let size_w = 135.0_f32;
                    let date_w = 88.0_f32;
                    let src_w = 94.0_f32;
                    let name_w = (tw - actions_w - size_w - date_w - src_w - 48.0).max(150.0);

                    for (idx, item) in filtered.iter().enumerate() {
                        let bg = if idx % 2 == 1 {
                            p.bg_content_alt
                        } else {
                            Color32::TRANSPARENT
                        };

                        let (row_r, row_resp) =
                            ui.allocate_exact_size(vec2(tw, 48.0), Sense::hover());
                        let fill = if row_resp.hovered() { p.bg_hover } else { bg };
                        ui.painter()
                            .rect_filled(row_r, CornerRadius::same(10), fill);

                        let x0 = row_r.min.x + 14.0;
                        let cy = row_r.center().y;

                        // Name + Version (line 1)
                        let title_text = if item.version.is_empty() {
                            item.name.clone()
                        } else {
                            format!("{}  {}", item.name, item.version)
                        };
                        let max_chars = (name_w / 7.2).max(16.0) as usize;
                        ui.painter().text(
                            pos2(x0, row_r.min.y + 15.0),
                            Align2::LEFT_CENTER,
                            truncate_str(&title_text, max_chars),
                            FontId::proportional(13.0),
                            p.text_primary,
                        );

                        // Install folder path or summary (line 2)
                        let sub_text = if let Some(dir) = &item.install_dir {
                            dir.to_string_lossy().to_string()
                        } else if !item.summary.is_empty() {
                            item.summary.clone()
                        } else {
                            "Pasta não informada no Registro".to_string()
                        };
                        let max_sub = (name_w / 6.2).max(20.0) as usize;
                        ui.painter().text(
                            pos2(x0, row_r.min.y + 33.0),
                            Align2::LEFT_CENTER,
                            truncate_str(&sub_text, max_sub),
                            FontId::proportional(11.0),
                            p.text_muted,
                        );

                        // Source badge
                        let x_src = x0 + name_w + 8.0;
                        let badge_r = Rect::from_min_size(pos2(x_src, cy - 10.0), vec2(80.0, 20.0));
                        ui.painter().rect_filled(
                            badge_r,
                            CornerRadius::same(6),
                            Color32::from_rgba_unmultiplied(
                                item.source.color().r(),
                                item.source.color().g(),
                                item.source.color().b(),
                                28,
                            ),
                        );
                        ui.painter().circle_filled(
                            pos2(badge_r.min.x + 10.0, cy),
                            3.5,
                            item.source.color(),
                        );
                        ui.painter().text(
                            pos2(badge_r.min.x + 19.0, cy),
                            Align2::LEFT_CENTER,
                            item.source.label(),
                            FontId::proportional(11.0),
                            p.text_primary,
                        );

                        // Installed Date
                        let x_date = x_src + src_w;
                        ui.painter().text(
                            pos2(x_date, cy),
                            Align2::LEFT_CENTER,
                            &item.installed_date,
                            FontId::proportional(11.5),
                            p.text_secondary,
                        );

                        // Size + proportional mini bar (FileOS style!)
                        let x_size_end = x_date + date_w + size_w;
                        let bar_len = 56.0_f32;
                        let bar_r = Rect::from_min_size(
                            pos2(x_size_end - bar_len - 64.0, cy - 2.0),
                            vec2(bar_len, 4.0),
                        );
                        ui.painter()
                            .rect_filled(bar_r, CornerRadius::same(2), p.bg_input);
                        let frac = (item.size_bytes as f32 / max_size as f32).clamp(0.0, 1.0);
                        if item.size_bytes > 0 {
                            let fill_r = Rect::from_min_size(
                                bar_r.min,
                                vec2((bar_r.width() * frac).max(3.0), bar_r.height()),
                            );
                            ui.painter()
                                .rect_filled(fill_r, CornerRadius::same(2), p.accent);
                        }
                        let size_lbl = if item.size_bytes > 0 {
                            format_size(item.size_bytes)
                        } else {
                            "--".to_string()
                        };
                        ui.painter().text(
                            pos2(x_size_end, cy),
                            Align2::RIGHT_CENTER,
                            size_lbl,
                            FontId::proportional(12.0),
                            p.text_primary,
                        );

                        // Action buttons (Abrir Pasta + Desinstalar)
                        let act_rect = Rect::from_min_size(
                            pos2(row_r.max.x - actions_w - 10.0, row_r.min.y + 10.0),
                            vec2(actions_w, 28.0),
                        );
                        let mut act_ui = ui.new_child(
                            egui::UiBuilder::new()
                                .max_rect(act_rect)
                                .layout(Layout::right_to_left(Align::Center))
                                .id_salt(("inst_act", idx, &item.name)),
                        );
                        act_ui.spacing_mut().item_spacing.x = 6.0;

                        if let Some(cmd) = &item.uninstall_cmd {
                            if act_ui
                                .add(
                                    Button::new(
                                        RichText::new(tr(lang, "Desinstalar", "Uninstall"))
                                            .size(10.5)
                                            .color(p.danger),
                                    )
                                    .fill(Color32::from_rgba_unmultiplied(255, 69, 58, 22))
                                    .stroke(Stroke::new(
                                        1.0_f32,
                                        Color32::from_rgba_unmultiplied(255, 69, 58, 70),
                                    ))
                                    .corner_radius(CornerRadius::same(7)),
                                )
                                .on_hover_text("Abrir desinstalador oficial")
                                .clicked()
                            {
                                uninstall_target = Some((item.name.clone(), cmd.clone()));
                            }
                        }

                        if let Some(dir) = &item.install_dir {
                            if act_ui
                                .add(
                                    Button::new(
                                        RichText::new(tr(lang, "Pasta", "Folder"))
                                            .size(10.5)
                                            .color(p.text_primary),
                                    )
                                    .fill(p.bg_card)
                                    .stroke(Stroke::new(1.0_f32, p.border_subtle))
                                    .corner_radius(CornerRadius::same(7)),
                                )
                                .on_hover_text(format!("Abrir pasta: {}", dir.display()))
                                .clicked()
                            {
                                open_folder_target = Some(dir.clone());
                            }
                        }
                    }
                });
        });

    if trigger_rescan {
        app.installed.start_scan(ctx);
    }
    if let Some(dir) = open_folder_target {
        if dir.exists() && dir.is_dir() {
            app.installed_open = false;
            app.smart_clean_open = false;
            let h = app.show_hidden;
            app.current_tab_mut().navigate_to(dir, h);
        } else {
            app.set_toast("A pasta de instalação não existe mais no disco.", true);
        }
    }
    if let Some((name, cmd)) = uninstall_target {
        match launch_uninstaller(&cmd) {
            Ok(()) => app.set_toast(format!("Desinstalador de \"{}\" aberto.", name), false),
            Err(e) => app.set_toast(e, true),
        }
    }
}

fn paint_sortable_header(
    ui: &mut egui::Ui,
    rect: Rect,
    label: &str,
    right_aligned: bool,
    active: bool,
    ascending: bool,
    tip: &str,
    p: &MacPalette,
) -> bool {
    let resp = ui
        .interact(rect, egui::Id::new(("inst_sort_hdr", label)), Sense::click())
        .on_hover_text(tip);
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }

    let text_col = if active || resp.hovered() {
        p.text_primary
    } else {
        p.text_muted
    };
    let font = FontId::proportional(11.5);
    let galley = ui.painter().layout_no_wrap(label.to_string(), font, text_col);
    let text_w = galley.size().x;
    let cy = rect.center().y;

    let (text_pos, arrow_cx) = if right_aligned {
        // Reserve 14px on the right for the crisp vector arrow
        let ax = rect.max.x - 5.0;
        let tx = rect.max.x - 15.0 - text_w;
        (pos2(tx, cy - galley.size().y * 0.5), ax)
    } else {
        let tx = rect.min.x;
        let ax = tx + text_w + 9.0;
        (pos2(tx, cy - galley.size().y * 0.5), ax)
    };

    ui.painter().galley(text_pos, galley, text_col);

    // Draw crisp vector chevron arrow next to header label
    let arrow_col = if active {
        p.accent
    } else if resp.hovered() {
        p.text_secondary
    } else {
        Color32::from_rgba_unmultiplied(
            p.text_muted.r(),
            p.text_muted.g(),
            p.text_muted.b(),
            135,
        )
    };
    let st = Stroke::new(1.5_f32, arrow_col);
    if active {
        let dy = if ascending { 2.0 } else { -2.0 };
        ui.painter().line_segment(
            [pos2(arrow_cx - 3.2, cy + dy), pos2(arrow_cx, cy - dy)],
            st,
        );
        ui.painter().line_segment(
            [pos2(arrow_cx, cy - dy), pos2(arrow_cx + 3.2, cy + dy)],
            st,
        );
    } else {
        // Subtle up/down double chevron when inactive so user knows it's sortable
        let st_thin = Stroke::new(1.2_f32, arrow_col);
        ui.painter().line_segment(
            [pos2(arrow_cx - 2.6, cy - 1.5), pos2(arrow_cx, cy - 4.0)],
            st_thin,
        );
        ui.painter().line_segment(
            [pos2(arrow_cx, cy - 4.0), pos2(arrow_cx + 2.6, cy - 1.5)],
            st_thin,
        );
        ui.painter().line_segment(
            [pos2(arrow_cx - 2.6, cy + 1.5), pos2(arrow_cx, cy + 4.0)],
            st_thin,
        );
        ui.painter().line_segment(
            [pos2(arrow_cx, cy + 4.0), pos2(arrow_cx + 2.6, cy + 1.5)],
            st_thin,
        );
    }

    resp.clicked()
}

fn filter_pill(ui: &mut egui::Ui, label: &str, selected: bool, p: &MacPalette) -> bool {
    let fill = if selected { p.accent } else { p.bg_card };
    let text_col = if selected {
        Color32::WHITE
    } else {
        p.text_secondary
    };
    let stroke = if selected {
        Stroke::NONE
    } else {
        Stroke::new(1.0_f32, p.border_subtle)
    };
    ui.add(
        Button::new(RichText::new(label).size(11.5).color(text_col))
            .fill(fill)
            .stroke(stroke)
            .corner_radius(CornerRadius::same(12)),
    )
    .clicked()
}

fn truncate_str(s: &str, max_chars: usize) -> String {
    if s.chars().count() <= max_chars {
        s.to_string()
    } else {
        let mut out: String = s.chars().take(max_chars.saturating_sub(1)).collect();
        out.push('…');
        out
    }
}
