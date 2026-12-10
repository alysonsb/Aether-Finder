use egui::{
    pos2, vec2, Align, Align2, Button, Color32, CornerRadius, FontId, Frame, Layout, Margin,
    ProgressBar, RichText, ScrollArea, Sense, Stroke, StrokeKind, TextEdit,
};
use std::path::PathBuf;

use crate::fs_engine::format_size;
use crate::i18n::tr;
use crate::recovery::{
    launch_winfr_deep_scan, open_winfr_in_ms_store, spawn_install_winfr, spawn_restore_items,
    DeepFileFilter, DeletedItem,
};
use crate::state::AetherApp;
use crate::theme::MacPalette;

pub fn render_recovery_view(app: &mut AetherApp, ctx: &egui::Context, p: &MacPalette) {
    if let Some(done) = app.recovery.poll() {
        let msg = if done.failed > 0 {
            format!(
                "{} arquivo(s) restaurado(s) ({} não puderam ser movidos).",
                done.restored, done.failed
            )
        } else {
            format!("{} arquivo(s) restaurado(s) com sucesso!", done.restored)
        };
        app.set_toast(msg, done.restored == 0 && done.failed > 0);
        app.refresh_all();
        app.recovery.start_scan(ctx);
    }
    if app.recovery.report.is_none() && !app.recovery.scanning {
        app.recovery.start_scan(ctx);
    }

    let mut trigger_rescan = false;
    let mut restore_req: Option<(Vec<DeletedItem>, Option<PathBuf>)> = None;
    let mut run_deep_scan = false;
    let mut install_winfr = false;
    let mut open_store = false;

    let report_snap = app.recovery.report.clone();
    let sel_items: Vec<DeletedItem> = report_snap
        .as_ref()
        .map(|rep| {
            rep.items
                .iter()
                .filter(|it| app.recovery.selected.contains(&it.id))
                .cloned()
                .collect()
        })
        .unwrap_or_default();
    let sel_count = sel_items.len();
    let sel_bytes: u64 = sel_items.iter().map(|i| i.size_bytes).sum();

    let lang = app.lang();
    // Docked bottom GREEN action bar when 1+ deleted files are selected!
    if sel_count > 0 {
        let green = Color32::from_rgb(40, 185, 86);
        let bar_frame = Frame::NONE
            .fill(p.bg_content)
            .inner_margin(Margin::symmetric(20, 8));
        egui::TopBottomPanel::bottom("recovery_restore_bar")
            .show_separator_line(false)
            .frame(bar_frame)
            .show(ctx, |ui| {
                Frame::NONE
                    .fill(green)
                    .corner_radius(CornerRadius::same(12))
                    .inner_margin(Margin::symmetric(16, 10))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(format!(
                                    "{} item(ns) selecionado(s)  •  {}",
                                    sel_count,
                                    format_size(sel_bytes)
                                ))
                                .strong()
                                .size(13.0)
                                .color(Color32::WHITE),
                            );

                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                ui.spacing_mut().item_spacing.x = 8.0;
                                if ui
                                    .add_enabled(
                                        !app.recovery.restoring,
                                        Button::new(
                                            RichText::new(tr(lang, "Restaurar no Local Original", "Restore to Original Location"))
                                                .strong()
                                                .size(12.0)
                                                .color(green),
                                        )
                                        .fill(Color32::WHITE)
                                        .corner_radius(CornerRadius::same(8)),
                                    )
                                    .clicked()
                                {
                                    restore_req = Some((sel_items.clone(), None));
                                }

                                if ui
                                    .add_enabled(
                                        !app.recovery.restoring,
                                        Button::new(
                                            RichText::new(tr(lang, "Salvar na Mesa", "Save to Desktop"))
                                                .size(12.0)
                                                .color(Color32::WHITE),
                                        )
                                        .fill(Color32::from_rgba_unmultiplied(0, 0, 0, 48))
                                        .corner_radius(CornerRadius::same(8)),
                                    )
                                    .clicked()
                                {
                                    let desk = dirs::desktop_dir()
                                        .unwrap_or_else(|| PathBuf::from("C:\\"))
                                        .join("ArquivosRecuperados");
                                    restore_req = Some((sel_items.clone(), Some(desk)));
                                }

                                if ui
                                    .add(
                                        Button::new(
                                            RichText::new("Limpar seleção")
                                                .size(11.5)
                                                .color(Color32::WHITE),
                                        )
                                        .fill(Color32::TRANSPARENT)
                                        .frame(false),
                                    )
                                    .clicked()
                                {
                                    app.recovery.selected.clear();
                                }
                            });
                        });
                    });
            });
    }

    let content_frame = Frame::NONE
        .fill(p.bg_content)
        .inner_margin(Margin::symmetric(20, 10));

    egui::CentralPanel::default()
        .frame(content_frame)
        .show(ctx, |ui| {
            // Header
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new(tr(lang, "Recuperar Arquivos Apagados", "Recover Deleted Files"))
                            .size(20.0)
                            .strong()
                            .color(p.text_primary),
                    );
                    ui.label(
                        RichText::new(tr(
                            lang,
                            "Restaure itens da Lixeira com 1 clique ou faça varredura profunda em discos e pendrives.",
                            "Restore Recycle Bin items in 1 click or run a deep scan on drives and USB sticks.",
                        ))
                        .size(12.0)
                        .color(p.text_muted),
                    );
                });

                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui
                        .add_enabled(
                            !app.recovery.scanning,
                            Button::new(
                                RichText::new(if app.recovery.scanning {
                                    tr(lang, "Analisando...", "Scanning...")
                                } else {
                                    tr(lang, "Atualizar", "Refresh")
                                })
                                .size(12.0)
                                .color(p.text_primary),
                            )
                            .fill(p.bg_card)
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

            ScrollArea::vertical()
                .id_salt("recovery_main_scroll")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    // SECTION 1: Quick Restore from $Recycle.Bin
                    Frame::NONE
                        .fill(p.bg_card)
                        .corner_radius(CornerRadius::same(14))
                        .inner_margin(Margin::symmetric(16, 14))
                        .stroke(Stroke::new(1.0_f32, p.border_subtle))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                let (cnt, bytes) = report_snap
                                    .as_ref()
                                    .map(|r| (r.items.len(), r.total_bytes))
                                    .unwrap_or((0, 0));
                                ui.label(
                                    RichText::new(tr(lang, "Recuperação Rápida (Lixeira)", "Quick Recovery (Recycle Bin)"))
                                        .strong()
                                        .size(14.5)
                                        .color(p.text_primary),
                                );
                                ui.add_space(6.0);
                                ui.label(
                                    RichText::new(format!(
                                        "{} {}  •  {}",
                                        cnt,
                                        tr(lang, "itens", "items"),
                                        format_size(bytes)
                                    ))
                                    .size(12.0)
                                    .color(p.text_muted),
                                );

                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    Frame::NONE
                                        .fill(p.bg_input)
                                        .corner_radius(CornerRadius::same(10))
                                        .inner_margin(Margin::symmetric(10, 4))
                                        .stroke(Stroke::new(1.0_f32, p.border_subtle))
                                        .show(ui, |ui| {
                                            ui.add(
                                                TextEdit::singleline(
                                                    &mut app.recovery.search_query,
                                                )
                                                .id(egui::Id::new("recovery_search_input"))
                                                .desired_width(175.0)
                                                .frame(false)
                                                .hint_text(tr(lang, "Filtrar arquivos apagados...", "Filter deleted files...")),
                                            );
                                        });
                                });
                            });

                            ui.add_space(10.0);

                            if app.recovery.scanning && report_snap.is_none() {
                                ui.horizontal(|ui| {
                                    ui.spinner();
                                    ui.label(
                                        RichText::new("Lendo arquivos apagados...")
                                            .size(12.5)
                                            .color(p.text_muted),
                                    );
                                });
                            } else if let Some(rep) = &report_snap {
                                let q = app.recovery.search_query.trim().to_lowercase();
                                let filtered: Vec<_> = rep
                                    .items
                                    .iter()
                                    .filter(|it| {
                                        q.is_empty()
                                            || it.name.to_lowercase().contains(&q)
                                            || it
                                                .original_path
                                                .to_string_lossy()
                                                .to_lowercase()
                                                .contains(&q)
                                    })
                                    .collect();

                                if filtered.is_empty() {
                                    ui.label(
                                        RichText::new(tr(
                                            lang,
                                            "Nenhum arquivo apagado encontrado na Lixeira.",
                                            "No deleted files found in the Recycle Bin.",
                                        ))
                                        .size(12.5)
                                        .color(p.text_muted),
                                    );
                                } else {
                                    ScrollArea::vertical()
                                        .id_salt("recovery_items_list")
                                        .max_height(250.0)
                                        .auto_shrink([false, true])
                                        .show(ui, |ui| {
                                            ui.spacing_mut().item_spacing.y = 4.0;
                                            let tw = ui.available_width();
                                            for item in filtered {
                                                let is_sel =
                                                    app.recovery.selected.contains(&item.id);
                                                let (r, resp) = ui.allocate_exact_size(
                                                    vec2(tw, 42.0),
                                                    Sense::click(),
                                                );
                                                let bg = if is_sel {
                                                    Color32::from_rgba_unmultiplied(
                                                        48, 209, 88, 28,
                                                    )
                                                } else if resp.hovered() {
                                                    p.bg_hover
                                                } else {
                                                    p.bg_content_alt
                                                };
                                                ui.painter().rect_filled(
                                                    r,
                                                    CornerRadius::same(9),
                                                    bg,
                                                );
                                                if is_sel {
                                                    ui.painter().rect_stroke(
                                                        r,
                                                        CornerRadius::same(9),
                                                        Stroke::new(
                                                            1.2_f32,
                                                            Color32::from_rgb(48, 209, 88),
                                                        ),
                                                        StrokeKind::Inside,
                                                    );
                                                }

                                                // Selection circle
                                                let c = pos2(r.min.x + 16.0, r.center().y);
                                                if is_sel {
                                                    ui.painter().circle_filled(
                                                        c,
                                                        6.5,
                                                        Color32::from_rgb(48, 209, 88),
                                                    );
                                                } else {
                                                    ui.painter().circle_stroke(
                                                        c,
                                                        6.5,
                                                        Stroke::new(1.3_f32, p.text_muted),
                                                    );
                                                }

                                                let x_text = r.min.x + 32.0;
                                                let max_w = (tw - 240.0).max(140.0);
                                                let max_ch = (max_w / 7.0) as usize;
                                                let title = if item.is_dir {
                                                    format!("{} (Pasta)", item.name)
                                                } else {
                                                    item.name.clone()
                                                };
                                                ui.painter().text(
                                                    pos2(x_text, r.min.y + 13.5),
                                                    Align2::LEFT_CENTER,
                                                    trunc(&title, max_ch),
                                                    FontId::proportional(12.5),
                                                    p.text_primary,
                                                );
                                                let orig = item
                                                    .original_path
                                                    .parent()
                                                    .map(|d| d.to_string_lossy().to_string())
                                                    .unwrap_or_default();
                                                ui.painter().text(
                                                    pos2(x_text, r.min.y + 29.5),
                                                    Align2::LEFT_CENTER,
                                                    trunc(&orig, max_ch + 8),
                                                    FontId::proportional(10.5),
                                                    p.text_muted,
                                                );

                                                ui.painter().text(
                                                    pos2(r.max.x - 105.0, r.center().y),
                                                    Align2::RIGHT_CENTER,
                                                    &item.deleted_date,
                                                    FontId::proportional(11.0),
                                                    p.text_secondary,
                                                );
                                                ui.painter().text(
                                                    pos2(r.max.x - 14.0, r.center().y),
                                                    Align2::RIGHT_CENTER,
                                                    format_size(item.size_bytes),
                                                    FontId::proportional(11.5),
                                                    p.text_primary,
                                                );

                                                if resp.clicked() {
                                                    if is_sel {
                                                        app.recovery.selected.remove(&item.id);
                                                    } else {
                                                        app.recovery
                                                            .selected
                                                            .insert(item.id.clone());
                                                    }
                                                }
                                            }
                                        });
                                }
                            }
                        });

                    ui.add_space(14.0);

                    // SECTION 2: Deep Disk Recovery (Windows File Recovery / winfr)
                    let has_winfr = report_snap.as_ref().map(|r| r.has_winfr).unwrap_or(false);
                    Frame::NONE
                        .fill(p.bg_card)
                        .corner_radius(CornerRadius::same(14))
                        .inner_margin(Margin::symmetric(16, 14))
                        .stroke(Stroke::new(1.0_f32, p.border_subtle))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new(tr(
                                        lang,
                                        "Varredura Profunda (Excluídos Permanentemente / Pendrive Formatado)",
                                        "Deep Scan (Permanently Deleted / Formatted Drive)",
                                    ))
                                    .strong()
                                    .size(14.5)
                                    .color(p.text_primary),
                                );
                            });
                            ui.add_space(4.0);
                            ui.label(
                                RichText::new(tr(
                                    lang,
                                    "Usa o motor oficial Windows File Recovery (Microsoft) para recuperar arquivos já esvaziados da Lixeira ou de unidades formatadas.",
                                    "Uses Microsoft's official Windows File Recovery engine to recover permanently deleted files or formatted drives.",
                                ))
                                .size(11.5)
                                .color(p.text_muted),
                            );
                            ui.add_space(10.0);

                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new(tr(lang, "Unidade de origem:", "Source drive:"))
                                        .size(12.0)
                                        .color(p.text_secondary),
                                );
                                for drv in &app.drives {
                                    let sel = app
                                        .recovery
                                        .deep_source_drive
                                        .eq_ignore_ascii_case(&drv.letter);
                                    if ui
                                        .add(
                                            Button::new(
                                                RichText::new(&drv.letter).size(11.5).color(
                                                    if sel {
                                                        Color32::WHITE
                                                    } else {
                                                        p.text_secondary
                                                    },
                                                ),
                                            )
                                            .fill(if sel { p.accent } else { p.bg_input })
                                            .corner_radius(CornerRadius::same(7)),
                                        )
                                        .clicked()
                                    {
                                        app.recovery.deep_source_drive = drv.letter.clone();
                                    }
                                }
                            });

                            ui.add_space(8.0);
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new(tr(lang, "Salvar recuperados em:", "Save recovered to:"))
                                        .size(12.0)
                                        .color(p.text_secondary),
                                );
                                ui.add(
                                    TextEdit::singleline(&mut app.recovery.deep_dest_dir)
                                        .id(egui::Id::new("deep_dest_input"))
                                        .desired_width((ui.available_width() - 10.0).max(200.0))
                                        .hint_text("Escolha uma unidade diferente da origem"),
                                );
                            });

                            ui.add_space(8.0);
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new(tr(lang, "Tipo de arquivo:", "File type:"))
                                        .size(12.0)
                                        .color(p.text_secondary),
                                );
                                for f in DeepFileFilter::ALL {
                                    let sel = app.recovery.deep_filter == f;
                                    if ui
                                        .add(
                                            Button::new(
                                                RichText::new(f.label_lang(lang)).size(11.5).color(if sel {
                                                    Color32::WHITE
                                                } else {
                                                    p.text_secondary
                                                }),
                                            )
                                            .fill(if sel { p.accent } else { p.bg_input })
                                            .corner_radius(CornerRadius::same(7)),
                                        )
                                        .clicked()
                                    {
                                        app.recovery.deep_filter = f;
                                    }
                                }
                            });

                            ui.add_space(8.0);
                            ui.checkbox(
                                &mut app.recovery.deep_extensive,
                                tr(
                                    lang,
                                    "Modo Profundo (/extensive — recomendado para pendrives FAT32/exFAT ou discos formatados)",
                                    "Deep Mode (/extensive — recommended for FAT32/exFAT USB or formatted drives)",
                                ),
                            );

                            ui.add_space(10.0);
                            let is_installing_winfr = app.recovery.winfr_install_rx.is_some();
                            if is_installing_winfr {
                                if let Some(st) = &app.recovery.winfr_install_status {
                                    ui.horizontal(|ui| {
                                        ui.spinner();
                                        ui.add_space(6.0);
                                        ui.label(
                                            RichText::new(&st.status)
                                                .size(12.5)
                                                .strong()
                                                .color(p.text_primary),
                                        );
                                        ui.with_layout(
                                            Layout::right_to_left(Align::Center),
                                            |ui| {
                                                ui.label(
                                                    RichText::new(format!(
                                                        "{:.0}%",
                                                        st.progress * 100.0
                                                    ))
                                                    .size(11.5)
                                                    .color(p.text_muted),
                                                );
                                            },
                                        );
                                    });
                                    ui.add_space(6.0);
                                    ui.add(
                                        ProgressBar::new(st.progress)
                                            .desired_height(7.0)
                                            .fill(p.accent)
                                            .corner_radius(CornerRadius::same(4))
                                            .animate(true),
                                    );
                                }
                            } else if has_winfr {
                                ui.horizontal(|ui| {
                                    if ui
                                        .add(
                                            Button::new(
                                                RichText::new(tr(lang, "Iniciar Varredura Profunda", "Start Deep Scan"))
                                                    .strong()
                                                    .color(Color32::WHITE),
                                            )
                                            .fill(p.accent)
                                            .corner_radius(CornerRadius::same(8)),
                                        )
                                        .clicked()
                                    {
                                        run_deep_scan = true;
                                    }
                                });
                            } else {
                                ui.horizontal(|ui| {
                                    if ui
                                        .add(
                                            Button::new(
                                                RichText::new(tr(
                                                    lang,
                                                    "Baixar e Instalar Windows File Recovery",
                                                    "Download & Install Windows File Recovery",
                                                ))
                                                .strong()
                                                .color(Color32::WHITE),
                                            )
                                            .fill(p.accent)
                                            .corner_radius(CornerRadius::same(8)),
                                        )
                                        .clicked()
                                    {
                                        install_winfr = true;
                                    }
                                    ui.add_space(6.0);
                                    if ui
                                        .add(
                                            Button::new(
                                                RichText::new(tr(lang, "Abrir na Microsoft Store", "Open in Microsoft Store"))
                                                    .size(11.5)
                                                    .color(p.text_primary),
                                            )
                                            .fill(p.bg_input)
                                            .stroke(Stroke::new(1.0_f32, p.border_subtle))
                                            .corner_radius(CornerRadius::same(8)),
                                        )
                                        .clicked()
                                    {
                                        open_store = true;
                                    }
                                });
                                if let Some(st) = &app.recovery.winfr_install_status {
                                    if let Some(err) = &st.error {
                                        ui.add_space(6.0);
                                        ui.label(RichText::new(err).size(11.5).color(p.danger));
                                    }
                                }
                            }
                        });
                });
        });

    if trigger_rescan {
        app.recovery.start_scan(ctx);
    }
    if let Some((items, custom_dest)) = restore_req {
        app.recovery.restoring = true;
        app.recovery.restore_rx = Some(spawn_restore_items(items, custom_dest, ctx.clone()));
    }
    if run_deep_scan {
        match launch_winfr_deep_scan(
            &app.recovery.deep_source_drive,
            &app.recovery.deep_dest_dir,
            app.recovery.deep_filter,
            app.recovery.deep_extensive,
        ) {
            Ok(()) => app.set_toast("Varredura profunda iniciada (modo administrador).", false),
            Err(e) => app.set_toast(e, true),
        }
    }
    if install_winfr {
        app.recovery.winfr_install_rx = Some(spawn_install_winfr(ctx.clone()));
    }
    if open_store {
        if let Err(e) = open_winfr_in_ms_store() {
            app.set_toast(e, true);
        }
    }
}

fn trunc(s: &str, max_chars: usize) -> String {
    if s.chars().count() <= max_chars {
        s.to_string()
    } else {
        let mut out: String = s.chars().take(max_chars.saturating_sub(1)).collect();
        out.push('…');
        out
    }
}
