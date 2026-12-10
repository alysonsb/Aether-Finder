use egui::{
    text::LayoutJob, vec2, Align2, Button, Color32, CornerRadius, FontId, Frame, Key, Margin,
    RichText, ScrollArea, Stroke, TextEdit, TextFormat, Window,
};
use std::path::PathBuf;

use crate::config::{ACCENT_SWATCHES, TAG_COLOR_SWATCHES};
use crate::fs_engine::{create_folder, format_size, format_time, rename_item, FileKind};
use crate::i18n::{tr, LangPref};
use crate::icons::paint_file_icon;
use crate::preview::PreviewContent;
use crate::state::{ActiveDialog, AetherApp, ViewMode};
use crate::theme::{apply_macos_style, MacPalette, ThemeMode};
use crate::win_native::{
    apply_dwm_window_style, enable_aether_as_default_explorer, open_with_default_app,
    restore_windows_explorer_default,
};

pub fn render_dialogs(app: &mut AetherApp, ctx: &egui::Context, p: &MacPalette) {
    if !matches!(app.dialog, ActiveDialog::None) && ctx.input(|i| i.key_pressed(Key::Escape)) {
        app.dialog = ActiveDialog::None;
        app.preview.clear_quicklook();
        return;
    }

    let dialog = app.dialog.clone();
    match dialog {
        ActiveDialog::None => {}
        ActiveDialog::NewFolder { parent, mut name } => {
            let mut close = false;
            let mut confirm = false;

            Window::new("Nova Pasta")
                .collapsible(false)
                .resizable(false)
                .anchor(Align2::CENTER_CENTER, vec2(0.0, 0.0))
                .fixed_size(vec2(340.0, 110.0))
                .show(ctx, |ui| {
                    ui.label(
                        RichText::new(format!("Criar em: {}", parent.display()))
                            .size(11.5)
                            .color(p.text_muted),
                    );
                    ui.add_space(8.0);
                    let te = ui.add(
                        TextEdit::singleline(&mut name)
                            .desired_width(f32::INFINITY)
                            .hint_text("Nome da pasta"),
                    );
                    te.request_focus();
                    if ui.input(|i| i.key_pressed(Key::Enter)) {
                        confirm = true;
                    }
                    ui.add_space(12.0);
                    ui.horizontal(|ui| {
                        if ui.button("Cancelar").clicked() {
                            close = true;
                        }
                        if ui
                            .add(
                                Button::new(RichText::new("Criar").color(p.text_on_accent))
                                    .fill(p.accent)
                                    .corner_radius(CornerRadius::same(7)),
                            )
                            .clicked()
                        {
                            confirm = true;
                        }
                    });
                });

            if confirm {
                match create_folder(&parent, &name) {
                    Ok(_) => {
                        app.dialog = ActiveDialog::None;
                        app.refresh_all();
                        app.set_toast(format!("Pasta \"{}\" criada.", name.trim()), false);
                    }
                    Err(e) => app.set_toast(e, true),
                }
            } else if close {
                app.dialog = ActiveDialog::None;
            } else {
                app.dialog = ActiveDialog::NewFolder { parent, name };
            }
        }
        ActiveDialog::Rename { target, mut name } => {
            let mut close = false;
            let mut confirm = false;

            Window::new("Renomear")
                .collapsible(false)
                .resizable(false)
                .anchor(Align2::CENTER_CENTER, vec2(0.0, 0.0))
                .fixed_size(vec2(360.0, 105.0))
                .show(ctx, |ui| {
                    let te = ui.add(
                        TextEdit::singleline(&mut name)
                            .desired_width(f32::INFINITY)
                            .hint_text("Novo nome"),
                    );
                    te.request_focus();
                    if ui.input(|i| i.key_pressed(Key::Enter)) {
                        confirm = true;
                    }
                    ui.add_space(12.0);
                    ui.horizontal(|ui| {
                        if ui.button("Cancelar").clicked() {
                            close = true;
                        }
                        if ui
                            .add(
                                Button::new(RichText::new("Renomear").color(p.text_on_accent))
                                    .fill(p.accent)
                                    .corner_radius(CornerRadius::same(7)),
                            )
                            .clicked()
                        {
                            confirm = true;
                        }
                    });
                });

            if confirm {
                match rename_item(&target, &name) {
                    Ok(_) => {
                        app.dialog = ActiveDialog::None;
                        app.refresh_all();
                        app.set_toast("Item renomeado.", false);
                    }
                    Err(e) => app.set_toast(e, true),
                }
            } else if close {
                app.dialog = ActiveDialog::None;
            } else {
                app.dialog = ActiveDialog::Rename { target, name };
            }
        }
        ActiveDialog::EditPath { mut input } => {
            let mut close = false;
            let mut confirm = false;

            Window::new("Ir para Pasta")
                .collapsible(false)
                .resizable(false)
                .anchor(Align2::CENTER_TOP, vec2(0.0, 80.0))
                .fixed_size(vec2(480.0, 95.0))
                .show(ctx, |ui| {
                    let te = ui.add(
                        TextEdit::singleline(&mut input)
                            .desired_width(f32::INFINITY)
                            .hint_text("Ex: C:\\Users\\..."),
                    );
                    te.request_focus();
                    if ui.input(|i| i.key_pressed(Key::Enter)) {
                        confirm = true;
                    }
                    ui.add_space(10.0);
                    ui.horizontal(|ui| {
                        if ui.button("Cancelar").clicked() {
                            close = true;
                        }
                        if ui
                            .add(
                                Button::new(RichText::new("Ir").color(p.text_on_accent))
                                    .fill(p.accent)
                                    .corner_radius(CornerRadius::same(7)),
                            )
                            .clicked()
                        {
                            confirm = true;
                        }
                    });
                });

            if confirm {
                let pb = PathBuf::from(input.trim());
                if pb.exists() && pb.is_dir() {
                    let h = app.show_hidden;
                    app.current_tab_mut().navigate_to(pb, h);
                    app.dialog = ActiveDialog::None;
                } else {
                    app.set_toast("Caminho inválido ou não é uma pasta.", true);
                }
            } else if close {
                app.dialog = ActiveDialog::None;
            } else {
                app.dialog = ActiveDialog::EditPath { input };
            }
        }
        ActiveDialog::EditTags {
            mut new_name,
            mut new_rgb,
            mut picking_color_for,
        } => {
            let lang = app.lang();
            let mut close = false;
            let mut config_dirty = false;
            let mut delete_id: Option<String> = None;
            let mut add_new = false;
            let mut reset_defaults = false;

            Window::new(tr(lang, "Personalizar Etiquetas", "Customize Tags"))
                .collapsible(false)
                .resizable(false)
                .anchor(Align2::CENTER_CENTER, vec2(0.0, 0.0))
                .fixed_size(vec2(410.0, 420.0))
                .show(ctx, |ui| {
                    ui.label(
                        RichText::new(tr(
                            lang,
                            "Renomeie, troque cores ou crie novas etiquetas:",
                            "Rename, change colors, or create new tags:",
                        ))
                            .size(12.0)
                            .color(p.text_muted),
                    );
                    ui.add_space(10.0);

                    ScrollArea::vertical()
                        .id_salt("edit_tags_scroll")
                        .max_height(235.0)
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            ui.spacing_mut().item_spacing.y = 6.0;
                            let total = app.config.tag_defs.len();
                            for idx in 0..total {
                                let tag_id = app.config.tag_defs[idx].id.clone();
                                let tag_col = app.config.tag_defs[idx].color();
                                let is_picking = picking_color_for.as_deref() == Some(tag_id.as_str());

                                Frame::NONE
                                    .fill(p.bg_card)
                                    .corner_radius(CornerRadius::same(10))
                                    .inner_margin(Margin::symmetric(10, 6))
                                    .stroke(Stroke::new(
                                        1.0_f32,
                                        if is_picking { p.accent } else { p.border_subtle },
                                    ))
                                    .show(ui, |ui| {
                                        ui.horizontal(|ui| {
                                            // Clickable color circle
                                            let (dot_r, dot_resp) = ui.allocate_exact_size(
                                                vec2(20.0, 20.0),
                                                egui::Sense::click(),
                                            );
                                            ui.painter().circle_filled(dot_r.center(), 7.5, tag_col);
                                            ui.painter().circle_stroke(
                                                dot_r.center(),
                                                8.5,
                                                Stroke::new(
                                                    1.2_f32,
                                                    if dot_resp.hovered() || is_picking {
                                                        p.text_primary
                                                    } else {
                                                        p.border_strong
                                                    },
                                                ),
                                            );
                                            if dot_resp
                                                .on_hover_text("Clique para mudar a cor")
                                                .clicked()
                                            {
                                                if is_picking {
                                                    picking_color_for = None;
                                                } else {
                                                    picking_color_for = Some(tag_id.clone());
                                                }
                                            }

                                            ui.add_space(4.0);

                                            // Inline editable label
                                            let te = TextEdit::singleline(
                                                &mut app.config.tag_defs[idx].label,
                                            )
                                            .id(egui::Id::new(("edit_tag_name", &tag_id)))
                                            .desired_width((ui.available_width() - 32.0).max(120.0))
                                            .frame(false);
                                            if ui.add(te).changed() {
                                                config_dirty = true;
                                            }

                                            // Delete tag button
                                            let del_btn = ui
                                                .add(
                                                    Button::new(
                                                        RichText::new("×")
                                                            .size(14.0)
                                                            .color(p.text_muted),
                                                    )
                                                    .fill(Color32::TRANSPARENT)
                                                    .frame(false),
                                                )
                                                .on_hover_text("Remover etiqueta");
                                            if del_btn.clicked() {
                                                delete_id = Some(tag_id.clone());
                                            }
                                        });

                                        // Inline 10-color macOS swatch strip when color dot is clicked
                                        if is_picking {
                                            ui.add_space(6.0);
                                            ui.horizontal(|ui| {
                                                ui.spacing_mut().item_spacing.x = 6.0;
                                                for (rgb, cname) in TAG_COLOR_SWATCHES {
                                                    let c = Color32::from_rgb(rgb[0], rgb[1], rgb[2]);
                                                    let selected = app.config.tag_defs[idx].rgb == rgb;
                                                    let (sr, sresp) = ui.allocate_exact_size(
                                                        vec2(20.0, 20.0),
                                                        egui::Sense::click(),
                                                    );
                                                    ui.painter().circle_filled(sr.center(), 7.5, c);
                                                    if selected || sresp.hovered() {
                                                        ui.painter().circle_stroke(
                                                            sr.center(),
                                                            9.2,
                                                            Stroke::new(
                                                                1.6_f32,
                                                                if selected {
                                                                    p.text_primary
                                                                } else {
                                                                    p.border_strong
                                                                },
                                                            ),
                                                        );
                                                    }
                                                    if sresp.on_hover_text(cname).clicked() {
                                                        app.config.tag_defs[idx].rgb = rgb;
                                                        config_dirty = true;
                                                        picking_color_for = None;
                                                    }
                                                }
                                            });
                                        }
                                    });
                            }
                        });

                    ui.add_space(10.0);
                    ui.separator();
                    ui.add_space(8.0);

                    // Create new custom tag
                    ui.label(
                        RichText::new(tr(lang, "Nova Etiqueta", "New Tag"))
                            .strong()
                            .size(12.0)
                            .color(p.text_primary),
                    );
                    ui.add_space(6.0);

                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 6.0;
                        for (rgb, cname) in TAG_COLOR_SWATCHES {
                            let c = Color32::from_rgb(rgb[0], rgb[1], rgb[2]);
                            let sel = new_rgb == rgb;
                            let (sr, sresp) =
                                ui.allocate_exact_size(vec2(18.0, 18.0), egui::Sense::click());
                            ui.painter().circle_filled(sr.center(), 6.8, c);
                            if sel || sresp.hovered() {
                                ui.painter().circle_stroke(
                                    sr.center(),
                                    8.5,
                                    Stroke::new(1.6_f32, p.text_primary),
                                );
                            }
                            if sresp.on_hover_text(cname).clicked() {
                                new_rgb = rgb;
                            }
                        }
                    });
                    ui.add_space(6.0);

                    ui.horizontal(|ui| {
                        let te = ui.add(
                            TextEdit::singleline(&mut new_name)
                                .id(egui::Id::new("new_tag_name_input"))
                                .desired_width((ui.available_width() - 96.0).max(140.0))
                                .hint_text(tr(lang, "Ex.: Urgente, Financeiro...", "e.g. Urgent, Finance...")),
                        );
                        if te.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                            add_new = true;
                        }
                        if ui
                            .add_enabled(
                                !new_name.trim().is_empty(),
                                Button::new(RichText::new(tr(lang, "+ Adicionar", "+ Add")).color(p.text_on_accent))
                                    .fill(p.accent)
                                    .corner_radius(CornerRadius::same(8)),
                            )
                            .clicked()
                        {
                            add_new = true;
                        }
                    });

                    ui.add_space(12.0);
                    ui.horizontal(|ui| {
                        if ui
                            .add(
                                Button::new(
                                    RichText::new(tr(lang, "Restaurar Padrão", "Reset Defaults"))
                                        .size(11.5)
                                        .color(p.text_secondary),
                                )
                                .fill(p.bg_card)
                                .stroke(Stroke::new(1.0_f32, p.border_subtle))
                                .corner_radius(CornerRadius::same(8)),
                            )
                            .clicked()
                        {
                            reset_defaults = true;
                        }

                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui
                                .add(
                                    Button::new(
                                        RichText::new(tr(lang, "Concluir", "Done"))
                                            .strong()
                                            .color(p.text_on_accent),
                                    )
                                    .fill(p.accent)
                                    .corner_radius(CornerRadius::same(8)),
                                )
                                .clicked()
                            {
                                close = true;
                            }
                        });
                    });
                });

            if let Some(del_id) = delete_id {
                app.config.delete_tag_def(&del_id);
                if app.current_tab().active_tag_filter.as_deref() == Some(del_id.as_str()) {
                    app.current_tab_mut().active_tag_filter = None;
                }
                if picking_color_for.as_deref() == Some(del_id.as_str()) {
                    picking_color_for = None;
                }
            }
            if add_new && !new_name.trim().is_empty() {
                app.config.add_custom_tag(new_name.trim().to_string(), new_rgb);
                new_name.clear();
            }
            if reset_defaults {
                app.config.reset_tag_defs();
                picking_color_for = None;
                app.set_toast("Etiquetas restauradas para o padrão.", false);
            }
            if config_dirty {
                app.config.save();
            }

            if close {
                app.config.save();
                app.dialog = ActiveDialog::None;
            } else {
                app.dialog = ActiveDialog::EditTags {
                    new_name,
                    new_rgb,
                    picking_color_for,
                };
            }
        }
        ActiveDialog::Settings => {
            let lang = app.lang();
            let mut close = false;
            let mut open_tags = false;
            let mut set_default_req = false;
            let mut restore_explorer_req = false;

            Window::new(tr(lang, "Ajustes", "Settings"))
                .collapsible(false)
                .resizable(false)
                .anchor(Align2::CENTER_CENTER, vec2(0.0, 0.0))
                .fixed_size(vec2(435.0, 585.0))
                .show(ctx, |ui| {
                    // Section 1: Aparência / Appearance
                    ui.label(
                        RichText::new(tr(lang, "APARÊNCIA", "APPEARANCE"))
                            .size(10.5)
                            .strong()
                            .color(p.text_muted),
                    );
                    ui.add_space(6.0);

                    Frame::NONE
                        .fill(p.bg_card)
                        .corner_radius(CornerRadius::same(12))
                        .inner_margin(Margin::symmetric(14, 10))
                        .stroke(Stroke::new(1.0_f32, p.border_subtle))
                        .show(ui, |ui| {
                            // Idioma / Language (Auto detects Windows OS locale!)
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new(tr(lang, "Idioma", "Language"))
                                        .size(13.0)
                                        .color(p.text_primary),
                                );
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        let cur_lp = app.config.lang_pref();
                                        for (lp, lbl) in [
                                            (LangPref::En, "English"),
                                            (LangPref::Pt, "Português"),
                                            (LangPref::Auto, "Auto"),
                                        ] {
                                            let sel = cur_lp == lp;
                                            if ui
                                                .add(
                                                    Button::new(
                                                        RichText::new(lbl).size(11.5).color(
                                                            if sel {
                                                                Color32::WHITE
                                                            } else {
                                                                p.text_secondary
                                                            },
                                                        ),
                                                    )
                                                    .fill(if sel { p.accent } else { p.bg_input })
                                                    .corner_radius(CornerRadius::same(8)),
                                                )
                                                .clicked()
                                            {
                                                app.config.language = lp.as_str().to_string();
                                                app.config.save();
                                            }
                                        }
                                    },
                                );
                            });

                            ui.add_space(8.0);
                            ui.separator();
                            ui.add_space(8.0);

                            // Tema Escuro / Claro
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new(tr(lang, "Tema da interface", "Interface theme"))
                                        .size(13.0)
                                        .color(p.text_primary),
                                );
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        let mut new_theme: Option<ThemeMode> = None;
                                        for (mode, lbl) in [
                                            (ThemeMode::Light, tr(lang, "Claro", "Light")),
                                            (ThemeMode::Dark, tr(lang, "Escuro", "Dark")),
                                        ] {
                                            let sel = app.theme == mode;
                                            if ui
                                                .add(
                                                    Button::new(
                                                        RichText::new(lbl).size(11.5).color(
                                                            if sel {
                                                                Color32::WHITE
                                                            } else {
                                                                p.text_secondary
                                                            },
                                                        ),
                                                    )
                                                    .fill(if sel { p.accent } else { p.bg_input })
                                                    .corner_radius(CornerRadius::same(8)),
                                                )
                                                .clicked()
                                            {
                                                new_theme = Some(mode);
                                            }
                                        }
                                        if let Some(m) = new_theme {
                                            if m != app.theme {
                                                app.theme = m;
                                                app.config.dark_mode = m == ThemeMode::Dark;
                                                app.config.save();
                                                apply_macos_style(ctx, m, app.config.accent_rgb);
                                                if let Some(hwnd) = app.hwnd {
                                                    apply_dwm_window_style(
                                                        hwnd,
                                                        m == ThemeMode::Dark,
                                                    );
                                                }
                                            }
                                        }
                                    },
                                );
                            });

                            ui.add_space(8.0);
                            ui.separator();
                            ui.add_space(8.0);

                            // Cor predominante (Accent Color)
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new(tr(lang, "Cor predominante", "Accent color"))
                                        .size(13.0)
                                        .color(p.text_primary),
                                );
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        ui.spacing_mut().item_spacing.x = 6.0;
                                        for (rgb, cname) in ACCENT_SWATCHES.into_iter().rev() {
                                            let c = Color32::from_rgb(rgb[0], rgb[1], rgb[2]);
                                            let sel = app.config.accent_rgb == rgb;
                                            let (sr, sresp) = ui.allocate_exact_size(
                                                vec2(19.0, 19.0),
                                                egui::Sense::click(),
                                            );
                                            ui.painter().circle_filled(sr.center(), 7.2, c);
                                            if sel || sresp.hovered() {
                                                ui.painter().circle_stroke(
                                                    sr.center(),
                                                    9.0,
                                                    Stroke::new(
                                                        1.6_f32,
                                                        if sel {
                                                            p.text_primary
                                                        } else {
                                                            p.border_strong
                                                        },
                                                    ),
                                                );
                                            }
                                            if sresp.on_hover_text(cname).clicked() {
                                                app.config.accent_rgb = rgb;
                                                app.config.save();
                                                apply_macos_style(ctx, app.theme, rgb);
                                            }
                                        }
                                    },
                                );
                            });

                            ui.add_space(8.0);
                            ui.separator();
                            ui.add_space(8.0);

                            // Visualização padrão
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new(tr(lang, "Visualização padrão", "Default view"))
                                        .size(13.0)
                                        .color(p.text_primary),
                                );
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        let cur_def = app.config.view_mode();
                                        for (vm, lbl) in [
                                            (ViewMode::Columns, tr(lang, "Colunas", "Columns")),
                                            (ViewMode::Grid, tr(lang, "Grade", "Grid")),
                                            (ViewMode::List, tr(lang, "Lista", "List")),
                                        ] {
                                            let sel = cur_def == vm;
                                            if ui
                                                .add(
                                                    Button::new(
                                                        RichText::new(lbl).size(11.5).color(
                                                            if sel {
                                                                Color32::WHITE
                                                            } else {
                                                                p.text_secondary
                                                            },
                                                        ),
                                                    )
                                                    .fill(if sel { p.accent } else { p.bg_input })
                                                    .corner_radius(CornerRadius::same(8)),
                                                )
                                                .clicked()
                                            {
                                                app.config.set_view_mode(vm);
                                                app.config.save();
                                                app.current_tab_mut().view_mode = vm;
                                            }
                                        }
                                    },
                                );
                            });
                        });

                    ui.add_space(14.0);

                    // Section 2: Arquivos e Pastas
                    ui.label(
                        RichText::new(tr(lang, "ARQUIVOS E PASTAS", "FILES & FOLDERS"))
                            .size(10.5)
                            .strong()
                            .color(p.text_muted),
                    );
                    ui.add_space(6.0);

                    Frame::NONE
                        .fill(p.bg_card)
                        .corner_radius(CornerRadius::same(12))
                        .inner_margin(Margin::symmetric(14, 10))
                        .stroke(Stroke::new(1.0_f32, p.border_subtle))
                        .show(ui, |ui| {
                            if settings_toggle_row(
                                ui,
                                tr(lang, "Mostrar pastas e arquivos ocultos", "Show hidden files & folders"),
                                tr(lang, "Atalho rápido: Ctrl+H", "Quick shortcut: Ctrl+H"),
                                app.show_hidden,
                                p,
                            ) {
                                app.show_hidden = !app.show_hidden;
                                app.config.show_hidden = app.show_hidden;
                                app.config.save();
                                app.apply_listing_prefs();
                            }

                            ui.add_space(6.0);
                            ui.separator();
                            ui.add_space(6.0);

                            if settings_toggle_row(
                                ui,
                                tr(lang, "Mostrar extensões de arquivos", "Show file extensions"),
                                tr(lang, "Exibe .pdf, .png, .exe ao lado do nome", "Shows .pdf, .png, .exe next to file names"),
                                app.config.show_extensions,
                                p,
                            ) {
                                app.config.show_extensions = !app.config.show_extensions;
                                app.config.save();
                            }

                            ui.add_space(6.0);
                            ui.separator();
                            ui.add_space(6.0);

                            if settings_toggle_row(
                                ui,
                                tr(lang, "Pastas sempre primeiro", "Keep folders on top"),
                                tr(lang, "Mantém pastas no topo antes dos arquivos", "Shows folders before files when sorting"),
                                app.config.folders_first,
                                p,
                            ) {
                                app.config.folders_first = !app.config.folders_first;
                                app.config.save();
                                app.apply_listing_prefs();
                            }
                        });

                    ui.add_space(12.0);

                    // Section 3: Integração com o Windows (Padrão + Restaurar Explorer)
                    ui.label(
                        RichText::new(tr(lang, "INTEGRAÇÃO COM O WINDOWS", "WINDOWS INTEGRATION"))
                            .size(10.5)
                            .strong()
                            .color(p.text_muted),
                    );
                    ui.add_space(6.0);

                    Frame::NONE
                        .fill(p.bg_card)
                        .corner_radius(CornerRadius::same(12))
                        .inner_margin(Margin::symmetric(14, 10))
                        .stroke(Stroke::new(1.0_f32, p.border_subtle))
                        .show(ui, |ui| {
                            ui.label(
                                RichText::new(tr(
                                    lang,
                                    "Defina o Aether como gerenciador padrão ao abrir pastas (atalho nativo Ctrl+Alt+E) ou restaure o Windows Explorer.",
                                    "Set Aether as your default folder handler (native shortcut Ctrl+Alt+E) or restore Windows Explorer.",
                                ))
                                .size(11.0)
                                .color(p.text_muted),
                            );
                            ui.add_space(8.0);
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 8.0;
                                if ui
                                    .add(
                                        Button::new(
                                            RichText::new(tr(lang, "Definir como Padrão", "Set as Default"))
                                                .size(11.5)
                                                .color(p.text_primary),
                                        )
                                        .fill(p.bg_input)
                                        .stroke(Stroke::new(1.0_f32, p.border_subtle))
                                        .corner_radius(CornerRadius::same(8)),
                                    )
                                    .clicked()
                                {
                                    set_default_req = true;
                                }

                                if ui
                                    .add(
                                        Button::new(
                                            RichText::new(tr(lang, "Restaurar Explorer Padrão", "Restore Windows Explorer"))
                                                .size(11.5)
                                                .color(p.danger),
                                        )
                                        .fill(Color32::from_rgba_unmultiplied(255, 69, 58, 22))
                                        .stroke(Stroke::new(
                                            1.0_f32,
                                            Color32::from_rgba_unmultiplied(255, 69, 58, 70),
                                        ))
                                        .corner_radius(CornerRadius::same(8)),
                                    )
                                    .on_hover_text(tr(
                                        lang,
                                        "Remove do Registro e devolve o padrão para o Windows Explorer",
                                        "Removes Registry keys and restores default Windows Explorer",
                                    ))
                                    .clicked()
                                {
                                    restore_explorer_req = true;
                                }
                            });
                        });

                    ui.add_space(12.0);

                    // Footer: Personalizar Etiquetas + Concluir
                    ui.horizontal(|ui| {
                        if ui
                            .add(
                                Button::new(
                                    RichText::new(tr(lang, "Personalizar Etiquetas...", "Customize Tags..."))
                                        .size(12.0)
                                        .color(p.text_primary),
                                )
                                .fill(p.bg_card)
                                .stroke(Stroke::new(1.0_f32, p.border_subtle))
                                .corner_radius(CornerRadius::same(8)),
                            )
                            .clicked()
                        {
                            open_tags = true;
                        }

                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui
                                .add(
                                    Button::new(
                                        RichText::new(tr(lang, "Concluir", "Done"))
                                            .strong()
                                            .color(p.text_on_accent),
                                    )
                                    .fill(p.accent)
                                    .corner_radius(CornerRadius::same(8)),
                                )
                                .clicked()
                            {
                                close = true;
                            }
                        });
                    });
                });

            if set_default_req {
                match enable_aether_as_default_explorer() {
                    Ok(()) => app.set_toast(
                        "Aether Finder definido como padrão (pastas e atalho Win+E).",
                        false,
                    ),
                    Err(e) => app.set_toast(e, true),
                }
            }
            if restore_explorer_req {
                match restore_windows_explorer_default() {
                    Ok(()) => app.set_toast(
                        "Registro limpo! Atalho Win+E e pastas voltaram para o Windows Explorer.",
                        false,
                    ),
                    Err(e) => app.set_toast(e, true),
                }
            }
            if open_tags {
                app.dialog = ActiveDialog::EditTags {
                    new_name: String::new(),
                    new_rgb: [104, 90, 238],
                    picking_color_for: None,
                };
            } else if close {
                app.dialog = ActiveDialog::None;
            }
        }
        ActiveDialog::QuickLook { entry, mut zoom } => {
            let mut close = false;
            if ctx.input(|i| i.key_pressed(Key::Space)) {
                close = true;
            }

            // Ctrl + Mouse Wheel (or touchpad pinch) continuous zoom for images
            if entry.kind == FileKind::Image {
                let (zoom_factor, raw_scroll, key_zoom) = ctx.input(|i| {
                    let z = i.zoom_delta();
                    let raw = if i.modifiers.ctrl {
                        i.raw_scroll_delta.y
                    } else {
                        0.0
                    };
                    let kz = if i.modifiers.ctrl && (i.key_pressed(Key::Plus) || i.key_pressed(Key::Equals)) {
                        1.25_f32
                    } else if i.modifiers.ctrl && i.key_pressed(Key::Minus) {
                        0.8_f32
                    } else if i.modifiers.ctrl && i.key_pressed(Key::Num0) {
                        0.0_f32 // reset sentinel
                    } else {
                        1.0_f32
                    };
                    (z, raw, kz)
                });

                if (zoom_factor - 1.0).abs() > 0.001 {
                    zoom = (zoom * zoom_factor).clamp(0.25, 5.0);
                } else if raw_scroll.abs() > 0.1 {
                    let step = if raw_scroll > 0.0 { 1.12 } else { 1.0 / 1.12 };
                    zoom = (zoom * step).clamp(0.25, 5.0);
                }

                if key_zoom == 0.0 {
                    zoom = 1.0;
                } else if (key_zoom - 1.0).abs() > 0.001 {
                    zoom = (zoom * key_zoom).clamp(0.25, 5.0);
                }
            }

            let title = format!("Quick Look — {}", entry.name);
            let is_dark = app.theme == ThemeMode::Dark;

            Window::new(title)
                .collapsible(false)
                .resizable(true)
                .anchor(Align2::CENTER_CENTER, vec2(0.0, 0.0))
                .default_size(vec2(760.0, 560.0))
                .show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(format!(
                                "{} • {} • Modificado em {}",
                                entry.kind.label_pt(),
                                format_size(entry.size),
                                format_time(entry.modified)
                            ))
                            .size(12.0)
                            .color(p.text_secondary),
                        );

                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.button("Fechar (Esc)").clicked() {
                                close = true;
                            }
                            if ui
                                .add(
                                    Button::new(RichText::new("Abrir App").color(p.text_on_accent))
                                        .fill(p.accent)
                                        .corner_radius(CornerRadius::same(6)),
                                )
                                .clicked()
                            {
                                let _ = open_with_default_app(&entry.path);
                                close = true;
                            }
                            if entry.kind == FileKind::Image {
                                if ui.button("+").on_hover_text("Ampliar").clicked() {
                                    zoom = (zoom * 1.25).min(5.0);
                                }
                                if ui
                                    .button(format!("{}%", (zoom * 100.0).round() as i32))
                                    .on_hover_text("Resetar zoom")
                                    .clicked()
                                {
                                    zoom = 1.0;
                                }
                                if ui.button("−").on_hover_text("Reduzir").clicked() {
                                    zoom = (zoom / 1.25).max(0.25);
                                }
                            }
                        });
                    });

                    ui.separator();
                    ui.add_space(6.0);

                    match app.preview.quicklook_content() {
                        PreviewContent::Loading => {
                            ui.centered_and_justified(|ui| {
                                ui.spinner();
                            });
                        }
                        PreviewContent::Image {
                            texture,
                            orig_w,
                            orig_h,
                        } => {
                            let avail = ui.available_size() - vec2(12.0, 28.0);
                            let orig = texture.size_vec2();
                            let fit_scale = (avail.x / orig.x).min(avail.y / orig.y).min(1.0);
                            let display_size = orig * fit_scale * zoom;

                            ScrollArea::both()
                                .id_salt("ql_img_scroll")
                                .max_height(avail.y.max(200.0))
                                .show(ui, |ui| {
                                    ui.vertical_centered(|ui| {
                                        ui.add(
                                            egui::Image::new(texture)
                                                .fit_to_exact_size(display_size)
                                                .corner_radius(CornerRadius::same(8)),
                                        );
                                    });
                                });
                            ui.add_space(4.0);
                            ui.vertical_centered(|ui| {
                                ui.label(
                                    RichText::new(format!(
                                        "{} × {} px  •  Ctrl+Scroll para zoom",
                                        orig_w, orig_h
                                    ))
                                    .size(11.5)
                                    .color(p.text_muted),
                                );
                            });
                        }
                        PreviewContent::Text { content, truncated } => {
                            let is_code = entry.kind == FileKind::Code;
                            Frame::NONE
                                .fill(p.bg_content)
                                .corner_radius(CornerRadius::same(8))
                                .inner_margin(Margin::same(10))
                                .stroke(Stroke::new(1.0_f32, p.border_subtle))
                                .show(ui, |ui| {
                                    ScrollArea::both()
                                        .auto_shrink([false, false])
                                        .show(ui, |ui| {
                                            if is_code {
                                                let job = highlight_code_job(content, is_dark, p);
                                                ui.add(egui::Label::new(job).selectable(true));
                                            } else {
                                                ui.add(
                                                    egui::Label::new(
                                                        RichText::new(content)
                                                            .monospace()
                                                            .size(12.5)
                                                            .color(p.text_primary),
                                                    )
                                                    .selectable(true),
                                                );
                                            }
                                            if *truncated {
                                                ui.add_space(8.0);
                                                ui.label(
                                                    RichText::new(
                                                        "— Preview truncado nos primeiros 64 KB —",
                                                    )
                                                    .size(11.5)
                                                    .color(p.warning),
                                                );
                                            }
                                        });
                                });
                        }
                        PreviewContent::MetadataOnly => {
                            ui.vertical_centered(|ui| {
                                ui.add_space(36.0);
                                let (r, _) =
                                    ui.allocate_exact_size(vec2(96.0, 96.0), egui::Sense::hover());
                                paint_file_icon(ui.painter(), r, entry.kind, p);
                                ui.add_space(12.0);
                                ui.label(RichText::new(&entry.name).strong().size(16.0));
                                ui.label(
                                    RichText::new(entry.path.to_string_lossy().to_string())
                                        .size(12.0)
                                        .color(p.text_muted),
                                );
                            });
                        }
                        PreviewContent::Error(err) => {
                            ui.centered_and_justified(|ui| {
                                ui.label(RichText::new(err).color(p.danger));
                            });
                        }
                    }
                });

            if close {
                app.dialog = ActiveDialog::None;
                app.preview.clear_quicklook();
            } else {
                app.dialog = ActiveDialog::QuickLook { entry, zoom };
            }
        }
    }
}

/// Lightweight zero-dependency Xcode-inspired syntax highlighter for Quick Look.
fn highlight_code_job(code: &str, dark: bool, p: &MacPalette) -> LayoutJob {
    let mut job = LayoutJob::default();
    let font = FontId::monospace(12.5);

    let col_plain = p.text_primary;
    let col_comment = if dark {
        Color32::from_rgb(122, 136, 150)
    } else {
        Color32::from_rgb(106, 115, 125)
    };
    let col_string = if dark {
        Color32::from_rgb(252, 106, 93)
    } else {
        Color32::from_rgb(196, 26, 22)
    };
    let col_keyword = if dark {
        Color32::from_rgb(252, 95, 163)
    } else {
        Color32::from_rgb(173, 61, 164)
    };
    let col_number = if dark {
        Color32::from_rgb(208, 191, 105)
    } else {
        Color32::from_rgb(28, 0, 207)
    };

    const KEYWORDS: &[&str] = &[
        "fn", "let", "mut", "pub", "struct", "enum", "impl", "trait", "for", "while", "loop",
        "if", "else", "match", "return", "use", "mod", "const", "static", "async", "await",
        "true", "false", "None", "Some", "Ok", "Err", "self", "Self", "def", "class", "import",
        "from", "function", "var", "export", "default", "interface", "type", "public", "private",
        "void", "int", "float", "bool", "string", "null", "undefined",
    ];

    for (line_idx, line) in code.lines().enumerate() {
        if line_idx > 0 {
            job.append("\n", 0.0, TextFormat::simple(font.clone(), col_plain));
        }

        let trimmed = line.trim_start();
        if trimmed.starts_with("//") || trimmed.starts_with('#') || trimmed.starts_with("--") {
            job.append(line, 0.0, TextFormat::simple(font.clone(), col_comment));
            continue;
        }

        let bytes = line.as_bytes();
        let mut i = 0;
        while i < bytes.len() {
            // Inline comment //
            if i + 1 < bytes.len() && bytes[i] == b'/' && bytes[i + 1] == b'/' {
                job.append(
                    &line[i..],
                    0.0,
                    TextFormat::simple(font.clone(), col_comment),
                );
                break;
            }
            // String literal "..." or '...'
            if bytes[i] == b'"' || bytes[i] == b'\'' {
                let quote = bytes[i];
                let start = i;
                i += 1;
                while i < bytes.len() {
                    if bytes[i] == b'\\' && i + 1 < bytes.len() {
                        i += 2;
                        continue;
                    }
                    if bytes[i] == quote {
                        i += 1;
                        break;
                    }
                    i += 1;
                }
                job.append(
                    &line[start..i],
                    0.0,
                    TextFormat::simple(font.clone(), col_string),
                );
                continue;
            }
            // Identifier or keyword
            if bytes[i].is_ascii_alphabetic() || bytes[i] == b'_' {
                let start = i;
                while i < bytes.len() && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
                    i += 1;
                }
                let word = &line[start..i];
                let color = if KEYWORDS.contains(&word) {
                    col_keyword
                } else {
                    col_plain
                };
                job.append(word, 0.0, TextFormat::simple(font.clone(), color));
                continue;
            }
            // Number
            if bytes[i].is_ascii_digit() {
                let start = i;
                while i < bytes.len()
                    && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'.' || bytes[i] == b'_')
                {
                    i += 1;
                }
                job.append(
                    &line[start..i],
                    0.0,
                    TextFormat::simple(font.clone(), col_number),
                );
                continue;
            }
            // Single UTF-8 char
            let ch = line[i..].chars().next().unwrap();
            let end = i + ch.len_utf8();
            job.append(
                &line[i..end],
                0.0,
                TextFormat::simple(font.clone(), col_plain),
            );
            i = end;
        }
    }

    job
}

fn settings_toggle_row(
    ui: &mut egui::Ui,
    title: &str,
    subtitle: &str,
    on: bool,
    p: &MacPalette,
) -> bool {
    let mut toggled = false;
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 1.0;
            ui.label(RichText::new(title).size(13.0).color(p.text_primary));
            ui.label(RichText::new(subtitle).size(11.0).color(p.text_muted));
        });

        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let (rect, resp) = ui.allocate_exact_size(vec2(38.0, 22.0), egui::Sense::click());
            let track_col = if on { p.accent } else { p.bg_input };
            ui.painter()
                .rect_filled(rect, CornerRadius::same(11), track_col);
            if !on {
                ui.painter().rect_stroke(
                    rect,
                    CornerRadius::same(11),
                    Stroke::new(1.0_f32, p.border_strong),
                    egui::StrokeKind::Inside,
                );
            }
            let knob_x = if on {
                rect.max.x - 11.0
            } else {
                rect.min.x + 11.0
            };
            ui.painter()
                .circle_filled(egui::pos2(knob_x, rect.center().y), 8.2, Color32::WHITE);
            if resp.clicked() {
                toggled = true;
            }
        });
    });
    toggled
}
