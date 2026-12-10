use egui::{
    pos2, vec2, Align, Button, Color32, CornerRadius, Frame, Layout, Margin, Rect, RichText,
    ScrollArea, Sense, Stroke, TextEdit,
};
use std::path::PathBuf;

use crate::disks::{
    pick_image_file_dialog, spawn_create_vhdx, spawn_diskpart_format, spawn_eject_volume,
    spawn_mount_image, spawn_rename_volume, spawn_repair_volume, FormatDraft, FormatFs,
    PartitionScheme,
};
use crate::fs_engine::format_size;
use crate::i18n::tr;
use crate::state::AetherApp;
use crate::theme::MacPalette;

pub fn render_disks_view(app: &mut AetherApp, ctx: &egui::Context, p: &MacPalette) {
    if let Some(res) = app.disks.poll() {
        app.set_toast(res.message, res.is_error);
        app.refresh_all();
        app.disks.start_scan(ctx);
        if let Some(dir) = res.open_dir {
            if dir.exists() {
                app.close_all_tools();
                let h = app.show_hidden;
                app.current_tab_mut().navigate_to(dir, h);
                return;
            }
        }
    }
    if app.disks.report.is_none() && !app.disks.scanning {
        app.disks.start_scan(ctx);
    }

    let mut open_drive_dir: Option<PathBuf> = None;
    let mut trigger_rescan = false;
    let mut eject_letter: Option<String> = None;
    let mut repair_letter: Option<String> = None;
    let mut rename_submit: Option<(String, String)> = None;
    let mut format_confirm: Option<FormatDraft> = None;
    let mut format_cancel = false;
    let mut mount_req: Option<PathBuf> = None;
    let mut create_vhdx_req: Option<(PathBuf, u32, FormatFs)> = None;

    let content_frame = Frame::NONE
        .fill(p.bg_content)
        .inner_margin(Margin::symmetric(20, 10));

    egui::CentralPanel::default()
        .frame(content_frame)
        .show(ctx, |ui| {
            let lang = app.lang();
            // Header row
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new(tr(lang, "Utilitário de Disco", "Disk Utility"))
                            .size(20.0)
                            .strong()
                            .color(p.text_primary),
                    );
                    ui.label(
                        RichText::new(tr(
                            lang,
                            "Gerencie discos internos, pendrives, formatação DiskPart e imagens ISO / VHDX.",
                            "Manage internal drives, USB sticks, DiskPart formatting and ISO / VHDX images.",
                        ))
                        .size(12.0)
                        .color(p.text_muted),
                    );
                });

                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui
                        .add_enabled(
                            !app.disks.scanning,
                            Button::new(
                                RichText::new(if app.disks.scanning {
                                    tr(lang, "Atualizando...", "Refreshing...")
                                } else {
                                    tr(lang, "Atualizar Discos", "Refresh Disks")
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

            if let Some(busy) = &app.disks.busy_msg {
                ui.add_space(8.0);
                Frame::NONE
                    .fill(p.accent_soft)
                    .corner_radius(CornerRadius::same(10))
                    .inner_margin(Margin::symmetric(12, 7))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.spinner();
                            ui.add_space(6.0);
                            ui.label(RichText::new(busy).size(12.5).color(p.text_primary));
                        });
                    });
            }

            ui.add_space(12.0);

            ScrollArea::vertical()
                .id_salt("disks_utility_scroll")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    // Inline Format / DiskPart panel if open
                    if let Some(draft) = &mut app.disks.format_draft {
                        Frame::NONE
                            .fill(p.bg_card)
                            .corner_radius(CornerRadius::same(14))
                            .inner_margin(Margin::symmetric(16, 14))
                            .stroke(Stroke::new(1.5_f32, p.danger))
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.label(
                                        RichText::new(format!(
                                            "Formatar / DiskPart — Disco {} ({})",
                                            draft.disk_number, draft.disk_name
                                        ))
                                        .strong()
                                        .size(14.5)
                                        .color(p.danger),
                                    );
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        ui.label(
                                            RichText::new(format_size(draft.disk_size_bytes))
                                                .strong()
                                                .size(13.0)
                                                .color(p.text_primary),
                                        );
                                    });
                                });
                                ui.add_space(4.0);
                                ui.label(
                                    RichText::new(tr(
                                        lang,
                                        "ATENÇÃO: Todos os arquivos deste armazenamento externo serão apagados permanentemente.",
                                        "WARNING: All files on this external storage will be permanently erased.",
                                    ))
                                    .size(11.5)
                                    .color(p.text_secondary),
                                );
                                ui.add_space(10.0);

                                ui.horizontal(|ui| {
                                    ui.label(RichText::new(tr(lang, "Nome:", "Name:")).size(12.0).color(p.text_muted));
                                    ui.add(
                                        TextEdit::singleline(&mut draft.label)
                                            .id(egui::Id::new("disk_format_label"))
                                            .desired_width(140.0)
                                            .hint_text("EXTERNO"),
                                    );
                                    ui.add_space(10.0);
                                    ui.label(
                                        RichText::new(tr(lang, "Sistema:", "File system:")).size(12.0).color(p.text_muted),
                                    );
                                    for fs_opt in [FormatFs::ExFat, FormatFs::Ntfs, FormatFs::Fat32]
                                    {
                                        let sel = draft.fs == fs_opt;
                                        if ui
                                            .add(
                                                Button::new(
                                                    RichText::new(fs_opt.as_str()).size(11.5).color(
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
                                            draft.fs = fs_opt;
                                        }
                                    }

                                    ui.add_space(10.0);
                                    ui.label(
                                        RichText::new(tr(lang, "Tabela:", "Scheme:")).size(12.0).color(p.text_muted),
                                    );
                                    for sch in [PartitionScheme::Gpt, PartitionScheme::Mbr] {
                                        let sel = draft.scheme == sch;
                                        if ui
                                            .add(
                                                Button::new(
                                                    RichText::new(sch.as_str()).size(11.5).color(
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
                                            draft.scheme = sch;
                                        }
                                    }
                                });

                                ui.add_space(8.0);
                                ui.horizontal(|ui| {
                                    ui.checkbox(&mut draft.quick, tr(lang, "Formatação rápida", "Quick format"));
                                    ui.add_space(12.0);
                                    ui.checkbox(
                                        &mut draft.diskpart_clean,
                                        tr(
                                            lang,
                                            "Limpeza profunda DiskPart (clean + recriar partição)",
                                            "Deep DiskPart clean (clean + recreate partition)",
                                        ),
                                    );
                                });

                                ui.add_space(10.0);
                                ui.horizontal(|ui| {
                                    if ui
                                        .add(
                                            Button::new(
                                                RichText::new(tr(lang, "Confirmar e Formatar", "Confirm & Format"))
                                                    .strong()
                                                    .color(Color32::WHITE),
                                            )
                                            .fill(p.danger)
                                            .corner_radius(CornerRadius::same(8)),
                                        )
                                        .clicked()
                                    {
                                        format_confirm = Some(FormatDraft {
                                            disk_number: draft.disk_number,
                                            disk_name: draft.disk_name.clone(),
                                            disk_size_bytes: draft.disk_size_bytes,
                                            label: draft.label.clone(),
                                            fs: draft.fs,
                                            scheme: draft.scheme,
                                            quick: draft.quick,
                                            diskpart_clean: draft.diskpart_clean,
                                        });
                                    }
                                    if ui
                                        .add(
                                            Button::new(
                                                RichText::new(tr(lang, "Cancelar", "Cancel")).color(p.text_secondary),
                                            )
                                            .fill(p.bg_input)
                                            .corner_radius(CornerRadius::same(8)),
                                        )
                                        .clicked()
                                    {
                                        format_cancel = true;
                                    }
                                });
                            });
                        ui.add_space(12.0);
                    }

                    // 1. Physical Disks List
                    ui.label(
                        RichText::new(tr(
                            lang,
                            "DISCOS E ARMAZENAMENTO EXTERNO",
                            "DISKS & EXTERNAL STORAGE",
                        ))
                            .size(11.0)
                            .strong()
                            .color(p.text_muted),
                    );
                    ui.add_space(8.0);

                    if let Some(rep) = app.disks.report.clone() {
                        if rep.disks.is_empty() {
                            ui.label(
                                RichText::new("Nenhum disco detectado.")
                                    .size(13.0)
                                    .color(p.text_muted),
                            );
                        }
                        for disk in &rep.disks {
                            Frame::NONE
                                .fill(p.bg_card)
                                .corner_radius(CornerRadius::same(14))
                                .inner_margin(Margin::symmetric(16, 12))
                                .stroke(Stroke::new(1.0_f32, p.border_subtle))
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        ui.label(
                                            RichText::new(format!(
                                                "Disco {}  •  {}",
                                                disk.number, disk.friendly_name
                                            ))
                                            .strong()
                                            .size(14.0)
                                            .color(p.text_primary),
                                        );
                                        ui.add_space(6.0);
                                        pill_tag(
                                            ui,
                                            &disk.bus_type,
                                            if disk.is_removable {
                                                Color32::from_rgb(56, 189, 248)
                                            } else if disk.is_virtual {
                                                Color32::from_rgb(191, 90, 242)
                                            } else {
                                                p.accent
                                            },
                                        );
                                        pill_tag(
                                            ui,
                                            &disk.partition_style,
                                            p.text_muted,
                                        );
                                        let healthy =
                                            disk.health_status.eq_ignore_ascii_case("Healthy");
                                        pill_tag(
                                            ui,
                                            if healthy {
                                                tr(lang, "Saudável", "Healthy")
                                            } else {
                                                &disk.health_status
                                            },
                                            if healthy {
                                                Color32::from_rgb(48, 209, 88)
                                            } else {
                                                p.warning
                                            },
                                        );
                                        if disk.is_system {
                                            pill_tag(
                                                ui,
                                                tr(lang, "Sistema (Protegido)", "System (Protected)"),
                                                Color32::from_rgb(255, 159, 10),
                                            );
                                        }

                                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                            if !disk.is_system {
                                                if ui
                                                    .add(
                                                        Button::new(
                                                            RichText::new(tr(lang, "Formatar / DiskPart", "Format / DiskPart"))
                                                                .size(11.5)
                                                                .color(p.danger),
                                                        )
                                                        .fill(Color32::from_rgba_unmultiplied(
                                                            255, 69, 58, 22,
                                                        ))
                                                        .stroke(Stroke::new(
                                                            1.0_f32,
                                                            Color32::from_rgba_unmultiplied(
                                                                255, 69, 58, 70,
                                                            ),
                                                        ))
                                                        .corner_radius(CornerRadius::same(8)),
                                                    )
                                                    .clicked()
                                                {
                                                    let cur_lbl = disk
                                                        .volumes
                                                        .first()
                                                        .map(|v| v.label.clone())
                                                        .filter(|s| !s.is_empty())
                                                        .unwrap_or_else(|| "EXTERNO".into());
                                                    app.disks.format_draft = Some(FormatDraft {
                                                        disk_number: disk.number,
                                                        disk_name: disk.friendly_name.clone(),
                                                        disk_size_bytes: disk.size_bytes,
                                                        label: cur_lbl,
                                                        fs: FormatFs::ExFat,
                                                        scheme: PartitionScheme::Gpt,
                                                        quick: true,
                                                        diskpart_clean: true,
                                                    });
                                                }
                                                ui.add_space(6.0);
                                            }
                                            ui.label(
                                                RichText::new(format_size(disk.size_bytes))
                                                    .strong()
                                                    .size(13.0)
                                                    .color(p.text_secondary),
                                            );
                                        });
                                    });

                                    if !disk.volumes.is_empty() {
                                        ui.add_space(8.0);
                                        for vol in &disk.volumes {
                                            Frame::NONE
                                                .fill(p.bg_content_alt)
                                                .corner_radius(CornerRadius::same(10))
                                                .inner_margin(Margin::symmetric(12, 8))
                                                .show(ui, |ui| {
                                                    ui.horizontal(|ui| {
                                                        let vtitle = if vol.label.is_empty() {
                                                            format!("{} ({})", tr(lang, "Disco Local", "Local Disk"), vol.letter)
                                                        } else {
                                                            format!("{} ({})", vol.label, vol.letter)
                                                        };
                                                        ui.label(
                                                            RichText::new(vtitle)
                                                                .strong()
                                                                .size(12.5)
                                                                .color(p.text_primary),
                                                        );
                                                        ui.label(
                                                            RichText::new(format!(
                                                                "{}  •  {} {} {}",
                                                                vol.fs_type,
                                                                format_size(vol.free_bytes),
                                                                tr(lang, "livres de", "free of"),
                                                                format_size(vol.total_bytes)
                                                            ))
                                                            .size(11.5)
                                                            .color(p.text_muted),
                                                        );

                                                        ui.with_layout(
                                                            Layout::right_to_left(Align::Center),
                                                            |ui| {
                                                                ui.spacing_mut().item_spacing.x = 6.0;
                                                                if disk.is_removable
                                                                    || disk.is_virtual
                                                                {
                                                                    if small_btn(
                                                                        ui,
                                                                        tr(lang, "Ejetar", "Eject"),
                                                                        p,
                                                                    ) {
                                                                        eject_letter =
                                                                            Some(vol.letter.clone());
                                                                    }
                                                                }
                                                                if !disk.is_system {
                                                                    if small_btn(
                                                                        ui,
                                                                        tr(lang, "Reparar", "Repair"),
                                                                        p,
                                                                    ) {
                                                                        repair_letter =
                                                                            Some(vol.letter.clone());
                                                                    }
                                                                }
                                                                if small_btn(ui, tr(lang, "Renomear", "Rename"), p) {
                                                                    app.disks.rename_target = Some((
                                                                        vol.letter.clone(),
                                                                        vol.label.clone(),
                                                                    ));
                                                                }
                                                                if small_btn(ui, tr(lang, "Abrir", "Open"), p) {
                                                                    open_drive_dir = Some(
                                                                        PathBuf::from(format!(
                                                                            "{}\\",
                                                                            vol.letter
                                                                        )),
                                                                    );
                                                                }
                                                            },
                                                        );
                                                    });

                                                    // Usage bar
                                                    ui.add_space(6.0);
                                                    let used = vol
                                                        .total_bytes
                                                        .saturating_sub(vol.free_bytes);
                                                    let frac = if vol.total_bytes > 0 {
                                                        (used as f32 / vol.total_bytes as f32)
                                                            .clamp(0.0, 1.0)
                                                    } else {
                                                        0.0
                                                    };
                                                    let (br, _) = ui.allocate_exact_size(
                                                        vec2(ui.available_width(), 5.0),
                                                        Sense::hover(),
                                                    );
                                                    ui.painter().rect_filled(
                                                        br,
                                                        CornerRadius::same(3),
                                                        p.bg_input,
                                                    );
                                                    let fill_c = if frac > 0.88 {
                                                        p.danger
                                                    } else {
                                                        p.accent
                                                    };
                                                    ui.painter().rect_filled(
                                                        Rect::from_min_size(
                                                            br.min,
                                                            vec2(br.width() * frac, br.height()),
                                                        ),
                                                        CornerRadius::same(3),
                                                        fill_c,
                                                    );

                                                    // Inline rename bar if active for this volume
                                                    if let Some((ref rlet, ref mut rval)) =
                                                        app.disks.rename_target
                                                    {
                                                        if rlet == &vol.letter {
                                                            ui.add_space(6.0);
                                                            let mut save_r = false;
                                                            let mut cancel_r = false;
                                                            ui.horizontal(|ui| {
                                                                ui.label(
                                                                    RichText::new(tr(lang, "Novo nome:", "New name:"))
                                                                        .size(11.5)
                                                                        .color(p.text_muted),
                                                                );
                                                                ui.add(
                                                                    TextEdit::singleline(rval)
                                                                        .id(egui::Id::new((
                                                                            "rename_vol",
                                                                            rlet,
                                                                        )))
                                                                        .desired_width(160.0),
                                                                );
                                                                if ui
                                                                    .add(
                                                                        Button::new(
                                                                            RichText::new(tr(lang, "Salvar", "Save"))
                                                                                .size(11.0)
                                                                                .color(Color32::WHITE),
                                                                        )
                                                                        .fill(p.accent)
                                                                        .corner_radius(
                                                                            CornerRadius::same(6),
                                                                        ),
                                                                    )
                                                                    .clicked()
                                                                {
                                                                    save_r = true;
                                                                }
                                                                if ui
                                                                    .button(tr(lang, "Cancelar", "Cancel"))
                                                                    .clicked()
                                                                {
                                                                    cancel_r = true;
                                                                }
                                                            });
                                                            if save_r {
                                                                rename_submit = Some((
                                                                    rlet.clone(),
                                                                    rval.clone(),
                                                                ));
                                                            }
                                                            if save_r || cancel_r {
                                                                app.disks.rename_target = None;
                                                            }
                                                        }
                                                    }
                                                });
                                            ui.add_space(6.0);
                                        }
                                    }
                                });
                            ui.add_space(10.0);
                        }
                    } else {
                        ui.horizontal(|ui| {
                            ui.spinner();
                            ui.label(
                                RichText::new(tr(lang, "Carregando discos...", "Loading disks..."))
                                    .size(13.0)
                                    .color(p.text_muted),
                            );
                        });
                    }

                    ui.add_space(8.0);

                    // 2. Disk Images Section (Mount ISO/IMG/VHDX + Create VHDX)
                    ui.label(
                        RichText::new(tr(
                            lang,
                            "IMAGENS DE DISCO (.ISO, .IMG, .VHDX)",
                            "DISK IMAGES (.ISO, .IMG, .VHDX)",
                        ))
                            .size(11.0)
                            .strong()
                            .color(p.text_muted),
                    );
                    ui.add_space(8.0);

                    ui.columns(2, |cols| {
                        // Left card: Montar Imagem
                        Frame::NONE
                            .fill(p.bg_card)
                            .corner_radius(CornerRadius::same(14))
                            .inner_margin(Margin::symmetric(16, 14))
                            .stroke(Stroke::new(1.0_f32, p.border_subtle))
                            .show(&mut cols[0], |ui| {
                                ui.label(
                                    RichText::new(tr(lang, "Montar Imagem", "Mount Image"))
                                        .strong()
                                        .size(14.0)
                                        .color(p.text_primary),
                                );
                                ui.label(
                                    RichText::new(tr(
                                        lang,
                                        "Monte arquivos .iso, .img, .vhd ou .vhdx como unidade virtual.",
                                        "Mount .iso, .img, .vhd or .vhdx files as a virtual drive.",
                                    ))
                                    .size(11.5)
                                    .color(p.text_muted),
                                );
                                ui.add_space(10.0);
                                ui.horizontal(|ui| {
                                    ui.add(
                                        TextEdit::singleline(&mut app.disks.mount_path_input)
                                            .id(egui::Id::new("mount_iso_input"))
                                            .desired_width((ui.available_width() - 95.0).max(120.0))
                                            .hint_text("C:\\path\\image.iso"),
                                    );
                                    if ui
                                        .add(
                                            Button::new(
                                                RichText::new(tr(lang, "Procurar...", "Browse..."))
                                                    .size(11.5)
                                                    .color(p.text_primary),
                                            )
                                            .fill(p.bg_input)
                                            .corner_radius(CornerRadius::same(7)),
                                        )
                                        .clicked()
                                    {
                                        if let Some(p_sel) = pick_image_file_dialog() {
                                            app.disks.mount_path_input =
                                                p_sel.to_string_lossy().to_string();
                                        }
                                    }
                                });
                                ui.add_space(10.0);
                                let valid = !app.disks.mount_path_input.trim().is_empty();
                                if ui
                                    .add_enabled(
                                        valid,
                                        Button::new(
                                            RichText::new(tr(lang, "Montar Imagem", "Mount Image"))
                                                .strong()
                                                .color(Color32::WHITE),
                                        )
                                        .fill(p.accent)
                                        .corner_radius(CornerRadius::same(8)),
                                    )
                                    .clicked()
                                {
                                    mount_req =
                                        Some(PathBuf::from(app.disks.mount_path_input.trim()));
                                }
                            });

                        // Right card: Criar Disco Virtual (.vhdx)
                        Frame::NONE
                            .fill(p.bg_card)
                            .corner_radius(CornerRadius::same(14))
                            .inner_margin(Margin::symmetric(16, 14))
                            .stroke(Stroke::new(1.0_f32, p.border_subtle))
                            .show(&mut cols[1], |ui| {
                                ui.label(
                                    RichText::new(tr(lang, "Criar Disco Virtual (.vhdx)", "Create Virtual Disk (.vhdx)"))
                                        .strong()
                                        .size(14.0)
                                        .color(p.text_primary),
                                );
                                ui.label(
                                    RichText::new(tr(
                                        lang,
                                        "Cria uma imagem expansível já formatada e montada no Windows.",
                                        "Creates a dynamically expanding virtual disk formatted and mounted in Windows.",
                                    ))
                                    .size(11.5)
                                    .color(p.text_muted),
                                );
                                ui.add_space(10.0);
                                ui.add(
                                    TextEdit::singleline(&mut app.disks.vhdx_path_input)
                                        .id(egui::Id::new("create_vhdx_path"))
                                        .desired_width(f32::INFINITY)
                                        .hint_text("C:\\...\\VirtualDisk.vhdx"),
                                );
                                ui.add_space(8.0);
                                ui.horizontal(|ui| {
                                    ui.label(
                                        RichText::new(tr(lang, "Tamanho:", "Size:")).size(11.5).color(p.text_muted),
                                    );
                                    for gb in [2_u32, 5, 10, 20] {
                                        let sel = app.disks.vhdx_size_gb == gb;
                                        if ui
                                            .add(
                                                Button::new(
                                                    RichText::new(format!("{} GB", gb))
                                                        .size(11.0)
                                                        .color(if sel {
                                                            Color32::WHITE
                                                        } else {
                                                            p.text_secondary
                                                        }),
                                                )
                                                .fill(if sel { p.accent } else { p.bg_input })
                                                .corner_radius(CornerRadius::same(6)),
                                            )
                                            .clicked()
                                        {
                                            app.disks.vhdx_size_gb = gb;
                                        }
                                    }
                                    ui.add_space(6.0);
                                    for fs_opt in [FormatFs::Ntfs, FormatFs::ExFat] {
                                        let sel = app.disks.vhdx_fs == fs_opt;
                                        if ui
                                            .add(
                                                Button::new(
                                                    RichText::new(fs_opt.as_str()).size(11.0).color(
                                                        if sel {
                                                            Color32::WHITE
                                                        } else {
                                                            p.text_secondary
                                                        },
                                                    ),
                                                )
                                                .fill(if sel { p.accent } else { p.bg_input })
                                                .corner_radius(CornerRadius::same(6)),
                                            )
                                            .clicked()
                                        {
                                            app.disks.vhdx_fs = fs_opt;
                                        }
                                    }
                                });
                                ui.add_space(8.0);
                                let valid = !app.disks.vhdx_path_input.trim().is_empty();
                                if ui
                                    .add_enabled(
                                        valid,
                                        Button::new(
                                            RichText::new(tr(lang, "Criar e Montar", "Create & Mount"))
                                                .strong()
                                                .color(Color32::WHITE),
                                        )
                                        .fill(p.accent)
                                        .corner_radius(CornerRadius::same(8)),
                                    )
                                    .clicked()
                                {
                                    create_vhdx_req = Some((
                                        PathBuf::from(app.disks.vhdx_path_input.trim()),
                                        app.disks.vhdx_size_gb,
                                        app.disks.vhdx_fs,
                                    ));
                                }
                            });
                    });
                });
        });

    if trigger_rescan {
        app.disks.start_scan(ctx);
    }
    if format_cancel {
        app.disks.format_draft = None;
    }
    if let Some(draft) = format_confirm {
        app.disks.format_draft = None;
        app.disks.busy_msg = Some(format!("Formatando Disco {} via DiskPart...", draft.disk_number));
        app.disks.action_rx = Some(spawn_diskpart_format(draft, ctx.clone()));
    }
    if let Some(dir) = open_drive_dir {
        app.close_all_tools();
        let h = app.show_hidden;
        app.current_tab_mut().navigate_to(dir, h);
    }
    if let Some(letter) = eject_letter {
        app.disks.busy_msg = Some(format!("Ejetando unidade {}...", letter));
        app.disks.action_rx = Some(spawn_eject_volume(letter, ctx.clone()));
    }
    if let Some(letter) = repair_letter {
        app.disks.action_rx = Some(spawn_repair_volume(letter, ctx.clone()));
    }
    if let Some((letter, lbl)) = rename_submit {
        app.disks.busy_msg = Some(format!("Renomeando volume {}...", letter));
        app.disks.action_rx = Some(spawn_rename_volume(letter, lbl, ctx.clone()));
    }
    if let Some(img) = mount_req {
        app.disks.busy_msg = Some("Montando imagem de disco...".into());
        app.disks.action_rx = Some(spawn_mount_image(img, ctx.clone()));
    }
    if let Some((out_p, gb, fs)) = create_vhdx_req {
        app.disks.busy_msg = Some(format!("Criando disco virtual ({} GB)...", gb));
        app.disks.action_rx = Some(spawn_create_vhdx(out_p, gb, fs, ctx.clone()));
    }
}

fn pill_tag(ui: &mut egui::Ui, text: &str, color: Color32) {
    Frame::NONE
        .fill(Color32::from_rgba_unmultiplied(
            color.r(),
            color.g(),
            color.b(),
            28,
        ))
        .corner_radius(CornerRadius::same(6))
        .inner_margin(Margin::symmetric(7, 2))
        .show(ui, |ui| {
            ui.label(RichText::new(text).size(10.5).color(color));
        });
}

fn small_btn(ui: &mut egui::Ui, label: &str, p: &MacPalette) -> bool {
    ui.add(
        Button::new(RichText::new(label).size(11.0).color(p.text_primary))
            .fill(p.bg_card)
            .stroke(Stroke::new(1.0_f32, p.border_subtle))
            .corner_radius(CornerRadius::same(7)),
    )
    .clicked()
}
