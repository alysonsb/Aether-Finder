use chrono::Local;
use egui::{
    vec2, Align, Button, Color32, CornerRadius, Frame, Key, Layout, Margin, RichText, Sense,
    Stroke, ViewportBuilder, ViewportCommand, ViewportId, WindowLevel,
};

use crate::shell::win_shell::{
    apply_rounded_window_region, close_hwnd_window, focus_hwnd_window, launch_aether_finder,
    launch_command, minimize_hwnd_window, set_windows_taskbar_visible, toggle_maximize_hwnd_window,
};
use crate::shell::AetherShellApp;
use crate::theme::{apply_macos_style, MacPalette, ThemeMode};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TopMenuKind {
    Aether,
    ActiveApp,
    Arquivo,
    Janela,
    Ir,
    Visualizar,
}

pub fn render_topbar(app: &mut AetherShellApp, ctx: &egui::Context, p: &MacPalette) {
    let bar_bg = match app.theme {
        ThemeMode::Dark => Color32::from_rgb(24, 24, 29),
        ThemeMode::Light => Color32::from_rgb(242, 242, 247),
    };

    let frame = Frame::NONE
        .fill(bar_bg)
        .inner_margin(Margin::symmetric(12, 0))
        .stroke(Stroke::new(1.0_f32, p.border_subtle));

    egui::CentralPanel::default().frame(frame).show(ctx, |ui| {
        ui.horizontal_centered(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;

            // 1. Aether brand button (drawn circle + text, zero missing glyphs)
            let is_aether_open = matches!(app.active_menu, Some((TopMenuKind::Aether, _)));
            let (a_rect, a_resp) = ui.allocate_exact_size(vec2(72.0, 22.0), Sense::click());
            if is_aether_open {
                ui.painter()
                    .rect_filled(a_rect, CornerRadius::same(5), p.bg_selected);
            } else if a_resp.hovered() {
                ui.painter()
                    .rect_filled(a_rect, CornerRadius::same(5), p.bg_hover);
            }
            ui.painter().circle_filled(
                a_rect.min + vec2(12.0, a_rect.height() * 0.5),
                4.5,
                if is_aether_open { Color32::WHITE } else { p.accent },
            );
            ui.painter().text(
                a_rect.min + vec2(23.0, a_rect.height() * 0.5),
                egui::Align2::LEFT_CENTER,
                "Aether",
                egui::FontId::proportional(12.5),
                if is_aether_open {
                    Color32::WHITE
                } else {
                    p.text_primary
                },
            );
            if a_resp.clicked() {
                toggle_menu(app, TopMenuKind::Aether, a_rect.min.x);
            }

            // Bold dynamic Active App menu button (updates automatically as you switch apps, just like macOS!)
            ui.add_space(4.0);
            let active_name = app
                .active_app
                .as_ref()
                .map(|a| a.friendly_name.as_str())
                .unwrap_or("Aether Finder");
            let is_app_open = matches!(app.active_menu, Some((TopMenuKind::ActiveApp, _)));
            let app_resp = ui.add(
                Button::new(
                    RichText::new(active_name)
                        .strong()
                        .size(12.5)
                        .color(if is_app_open {
                            Color32::WHITE
                        } else {
                            p.text_primary
                        }),
                )
                .fill(if is_app_open {
                    p.bg_selected
                } else {
                    Color32::TRANSPARENT
                })
                .corner_radius(CornerRadius::same(5)),
            );
            if app_resp.clicked() {
                toggle_menu(app, TopMenuKind::ActiveApp, app_resp.rect.min.x);
            } else if app_resp.hovered() && app.active_menu.is_some() && !is_app_open {
                app.active_menu = Some((TopMenuKind::ActiveApp, app_resp.rect.min.x));
            }
            ui.add_space(4.0);

            // Top menu buttons (drop DOWN in their own floating viewport)
            for (kind, label) in [
                (TopMenuKind::Arquivo, "Arquivo"),
                (TopMenuKind::Janela, "Janela"),
                (TopMenuKind::Ir, "Ir"),
                (TopMenuKind::Visualizar, "Visualizar"),
            ] {
                let is_open = matches!(app.active_menu, Some((k, _)) if k == kind);
                let fill = if is_open {
                    p.bg_selected
                } else {
                    Color32::TRANSPARENT
                };
                let text_col = if is_open {
                    Color32::WHITE
                } else {
                    p.text_primary
                };
                let resp = ui.add(
                    Button::new(RichText::new(label).size(12.5).color(text_col))
                        .fill(fill)
                        .corner_radius(CornerRadius::same(5)),
                );
                if resp.clicked() {
                    toggle_menu(app, kind, resp.rect.min.x);
                } else if resp.hovered() && app.active_menu.is_some() && !is_open {
                    // macOS behavior: hovering another menu switches immediately while open
                    app.active_menu = Some((kind, resp.rect.min.x));
                }
            }

            // Right side: Clock, Spotlight, Theme, System stats
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 12.0;

                let now = Local::now();
                let clock = format_pt_clock(&now);
                ui.label(
                    RichText::new(clock)
                        .size(12.5)
                        .strong()
                        .color(p.text_primary),
                );

                if ui
                    .add(
                        Button::new(RichText::new("Spotlight").size(12.0).color(p.text_primary))
                            .fill(p.bg_card)
                            .corner_radius(CornerRadius::same(6)),
                    )
                    .on_hover_text("Abrir Busca Spotlight")
                    .clicked()
                {
                    app.active_menu = None;
                    app.spotlight_open = !app.spotlight_open;
                    app.spotlight_focus = app.spotlight_open;
                }

                let theme_lbl = match app.theme {
                    ThemeMode::Dark => "Claro",
                    ThemeMode::Light => "Escuro",
                };
                if ui
                    .add(
                        Button::new(RichText::new(theme_lbl).size(11.5).color(p.text_secondary))
                            .fill(Color32::TRANSPARENT)
                            .frame(false),
                    )
                    .on_hover_text("Alternar Dark / Light Mode")
                    .clicked()
                {
                    app.theme = match app.theme {
                        ThemeMode::Dark => ThemeMode::Light,
                        ThemeMode::Light => ThemeMode::Dark,
                    };
                    apply_macos_style(ctx, app.theme);
                }

                let stats = app.stats;
                let pill_text = format!(
                    "CPU {:.0}%  •  RAM {:.1}/{:.0} GB",
                    stats.cpu_percent, stats.ram_used_gb, stats.ram_total_gb
                );
                Frame::NONE
                    .fill(p.bg_card)
                    .corner_radius(CornerRadius::same(6))
                    .inner_margin(Margin::symmetric(8, 2))
                    .show(ui, |ui| {
                        ui.label(
                            RichText::new(pill_text)
                                .size(11.0)
                                .color(p.text_secondary),
                        );
                    });
            });
        });
    });
}

fn toggle_menu(app: &mut AetherShellApp, kind: TopMenuKind, x: f32) {
    if matches!(app.active_menu, Some((k, _)) if k == kind) {
        app.active_menu = None;
    } else {
        app.spotlight_open = false;
        app.active_menu = Some((kind, x));
    }
}

/// Renders the active Top Bar dropdown menu in its own floating viewport right below the bar (y = 32).
pub fn render_dropdown_viewport(app: &mut AetherShellApp, ctx: &egui::Context, p: &MacPalette) {
    let Some((kind, menu_x)) = app.active_menu else {
        return;
    };

    let open_count = app.open_windows.len().min(8) as f32;
    let (w, h) = match kind {
        TopMenuKind::Aether => (240.0_f32, 232.0_f32),
        TopMenuKind::ActiveApp => (225.0_f32, 154.0_f32),
        TopMenuKind::Arquivo => (210.0_f32, 118.0_f32),
        TopMenuKind::Janela => (240.0_f32, (108.0 + open_count * 29.0).max(110.0)),
        TopMenuKind::Ir => (195.0_f32, 168.0_f32),
        TopMenuKind::Visualizar => (240.0_f32, 118.0_f32),
    };
    let x = menu_x.clamp(6.0, (app.screen.width - w - 6.0).max(6.0));
    let y = 32.0_f32;

    let vp_id = ViewportId::from_hash_of("aether_topbar_dropdown");
    let builder = ViewportBuilder::default()
        .with_title("Aether Menu")
        .with_inner_size([w, h])
        .with_position([x, y])
        .with_decorations(false)
        .with_transparent(false)
        .with_taskbar(false)
        .with_resizable(false)
        .with_always_on_top()
        .with_window_level(WindowLevel::AlwaysOnTop);

    let mut close_app = false;

    ctx.show_viewport_immediate(vp_id, builder, |m_ctx, _class| {
        let ppp = m_ctx.pixels_per_point();
        apply_rounded_window_region(
            "Aether Menu",
            (w * ppp).round() as i32,
            (h * ppp).round() as i32,
            (20.0 * ppp).round() as i32,
        );

        if m_ctx.input(|i| i.key_pressed(Key::Escape)) {
            app.active_menu = None;
            return;
        }

        let frame = Frame::NONE
            .fill(p.bg_popup)
            .corner_radius(CornerRadius::same(10))
            .inner_margin(Margin::same(8))
            .stroke(Stroke::new(1.0_f32, p.border_strong));

        egui::CentralPanel::default().frame(frame).show(m_ctx, |ui| {
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 3.0;
                match kind {
                    TopMenuKind::Aether => {
                        ui.label(
                            RichText::new("Aether Shell v0.2 (Rust)")
                                .strong()
                                .size(11.5)
                                .color(p.text_muted),
                        );
                        ui.separator();
                        if menu_item(ui, "Abrir Aether Finder", p) {
                            launch_aether_finder(None);
                            app.active_menu = None;
                        }
                        if menu_item(ui, "Busca Spotlight", p) {
                            app.active_menu = None;
                            app.spotlight_open = true;
                            app.spotlight_focus = true;
                        }
                        ui.separator();
                        let tb_lbl = if app.taskbar_hidden {
                            "Mostrar Barra de Tarefas"
                        } else {
                            "Ocultar Barra de Tarefas"
                        };
                        if menu_item(ui, tb_lbl, p) {
                            app.taskbar_hidden = !app.taskbar_hidden;
                            set_windows_taskbar_visible(!app.taskbar_hidden);
                            app.active_menu = None;
                        }
                        if menu_item(ui, "Configurações do Windows", p) {
                            launch_command("ms-settings:", &[]);
                            app.active_menu = None;
                        }
                        if menu_item(ui, "Gerenciador de Tarefas", p) {
                            launch_command("taskmgr.exe", &[]);
                            app.active_menu = None;
                        }
                        ui.separator();
                        if menu_item_danger(ui, "Sair do Aether Shell", p) {
                            set_windows_taskbar_visible(true);
                            app.active_menu = None;
                            close_app = true;
                        }
                    }
                    TopMenuKind::ActiveApp => {
                        if let Some(active) = app.active_app.clone() {
                            ui.label(
                                RichText::new(format!("App ativo: {}", active.friendly_name))
                                    .strong()
                                    .size(11.5)
                                    .color(p.text_muted),
                            );
                            ui.separator();
                            if menu_item(ui, "Trazer para Frente", p) {
                                focus_hwnd_window(active.hwnd);
                                app.active_menu = None;
                            }
                            if menu_item(ui, "Minimizar Janela", p) {
                                minimize_hwnd_window(active.hwnd);
                                app.active_menu = None;
                            }
                            if menu_item(ui, "Maximizar / Restaurar", p) {
                                toggle_maximize_hwnd_window(active.hwnd);
                                app.active_menu = None;
                            }
                            ui.separator();
                            if menu_item_danger(
                                ui,
                                &format!("Fechar {}", active.friendly_name),
                                p,
                            ) {
                                close_hwnd_window(active.hwnd);
                                app.active_menu = None;
                            }
                        } else {
                            if menu_item(ui, "Abrir Aether Finder", p) {
                                launch_aether_finder(None);
                                app.active_menu = None;
                            }
                        }
                    }
                    TopMenuKind::Arquivo => {
                        if menu_item(ui, "Nova Janela do Finder", p) {
                            launch_aether_finder(None);
                            app.active_menu = None;
                        }
                        if menu_item(ui, "Abrir Terminal", p) {
                            launch_command("wt.exe", &[]);
                            app.active_menu = None;
                        }
                        if let Some(active) = app.active_app.clone() {
                            ui.separator();
                            if menu_item_danger(ui, "Fechar Janela Ativa", p) {
                                close_hwnd_window(active.hwnd);
                                app.active_menu = None;
                            }
                        }
                    }
                    TopMenuKind::Janela => {
                        if let Some(active) = app.active_app.clone() {
                            if menu_item(ui, "Minimizar", p) {
                                minimize_hwnd_window(active.hwnd);
                                app.active_menu = None;
                            }
                            if menu_item(ui, "Maximizar / Restaurar", p) {
                                toggle_maximize_hwnd_window(active.hwnd);
                                app.active_menu = None;
                            }
                            ui.separator();
                        }
                        ui.label(
                            RichText::new("Apps Abertos")
                                .strong()
                                .size(11.0)
                                .color(p.text_muted),
                        );
                        let wins = app.open_windows.clone();
                        for w in wins.into_iter().take(8) {
                            let prefix = if w.is_minimized { "(min) " } else { "" };
                            if menu_item(ui, &format!("{}{}", prefix, w.friendly_name), p) {
                                focus_hwnd_window(w.hwnd);
                                app.active_menu = None;
                            }
                        }
                    }
                    TopMenuKind::Ir => {
                        if menu_item(ui, "Início", p) {
                            launch_aether_finder(dirs::home_dir().as_deref());
                            app.active_menu = None;
                        }
                        if menu_item(ui, "Mesa (Desktop)", p) {
                            launch_aether_finder(dirs::desktop_dir().as_deref());
                            app.active_menu = None;
                        }
                        if menu_item(ui, "Documentos", p) {
                            launch_aether_finder(dirs::document_dir().as_deref());
                            app.active_menu = None;
                        }
                        if menu_item(ui, "Downloads", p) {
                            launch_aether_finder(dirs::download_dir().as_deref());
                            app.active_menu = None;
                        }
                        if menu_item(ui, "Imagens", p) {
                            launch_aether_finder(dirs::picture_dir().as_deref());
                            app.active_menu = None;
                        }
                    }
                    TopMenuKind::Visualizar => {
                        let ah_lbl = if app.dock_auto_hide {
                            "Auto-ocultar Dock: Ligado"
                        } else {
                            "Auto-ocultar Dock: Desligado"
                        };
                        if menu_item(ui, ah_lbl, p) {
                            app.dock_auto_hide = !app.dock_auto_hide;
                            app.active_menu = None;
                        }
                        let dock_lbl = if app.dock_visible {
                            "Ocultar Dock"
                        } else {
                            "Mostrar Dock"
                        };
                        if menu_item(ui, dock_lbl, p) {
                            app.dock_visible = !app.dock_visible;
                            app.active_menu = None;
                        }
                        let tb_lbl = if app.taskbar_hidden {
                            "Restaurar Barra de Tarefas"
                        } else {
                            "Ocultar Barra de Tarefas"
                        };
                        if menu_item(ui, tb_lbl, p) {
                            app.taskbar_hidden = !app.taskbar_hidden;
                            set_windows_taskbar_visible(!app.taskbar_hidden);
                            app.active_menu = None;
                        }
                    }
                }
            });
        });
    });

    if close_app {
        ctx.send_viewport_cmd(ViewportCommand::Close);
    }
}

fn menu_item(ui: &mut egui::Ui, label: &str, p: &MacPalette) -> bool {
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 26.0), Sense::click());
    if resp.hovered() {
        ui.painter()
            .rect_filled(rect, CornerRadius::same(6), p.bg_selected);
    }
    ui.painter().text(
        rect.min + vec2(10.0, rect.height() * 0.5),
        egui::Align2::LEFT_CENTER,
        label,
        egui::FontId::proportional(12.5),
        if resp.hovered() {
            Color32::WHITE
        } else {
            p.text_primary
        },
    );
    resp.clicked()
}

fn menu_item_danger(ui: &mut egui::Ui, label: &str, p: &MacPalette) -> bool {
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 26.0), Sense::click());
    if resp.hovered() {
        ui.painter()
            .rect_filled(rect, CornerRadius::same(6), p.danger);
    }
    ui.painter().text(
        rect.min + vec2(10.0, rect.height() * 0.5),
        egui::Align2::LEFT_CENTER,
        label,
        egui::FontId::proportional(12.5),
        if resp.hovered() {
            Color32::WHITE
        } else {
            p.danger
        },
    );
    resp.clicked()
}

fn format_pt_clock(now: &chrono::DateTime<Local>) -> String {
    use chrono::Datelike;
    let weekday = match now.weekday() {
        chrono::Weekday::Mon => "seg.",
        chrono::Weekday::Tue => "ter.",
        chrono::Weekday::Wed => "qua.",
        chrono::Weekday::Thu => "qui.",
        chrono::Weekday::Fri => "sex.",
        chrono::Weekday::Sat => "sáb.",
        chrono::Weekday::Sun => "dom.",
    };
    let month = match now.month() {
        1 => "jan.",
        2 => "fev.",
        3 => "mar.",
        4 => "abr.",
        5 => "mai.",
        6 => "jun.",
        7 => "jul.",
        8 => "ago.",
        9 => "set.",
        10 => "out.",
        11 => "nov.",
        _ => "dez.",
    };
    format!(
        "{}, {} de {}  {}",
        weekday,
        now.day(),
        month,
        now.format("%H:%M")
    )
}
