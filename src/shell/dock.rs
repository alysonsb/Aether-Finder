use chrono::{Datelike, Local};
use egui::{
    pos2, vec2, Align2, Color32, CornerRadius, FontId, Frame, Key, Margin, Mesh, Painter, Rect,
    RichText, Sense, Shape, Stroke, StrokeKind, ViewportBuilder, ViewportCommand, ViewportId,
    WindowLevel,
};

use crate::shell::win_shell::{
    apply_liquid_glass_style, apply_rounded_window_region, cursor_pos_px, foreground_overlaps_dock,
    launch_aether_finder, launch_command, move_hwnd_no_activate, set_windows_taskbar_visible,
    toggle_hwnd_window, toggle_running_app_window, OpenAppWindow,
};
use crate::shell::AetherShellApp;
use crate::theme::MacPalette;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DockIconKind {
    Finder,
    Browser,
    Terminal,
    Code,
    Notes,
    Calculator,
}

#[derive(Debug, Clone)]
pub struct DockItem {
    pub label: String,
    pub command: String,
    pub process_hint: String,
    pub icon: DockIconKind,
    pub current_scale: f32,
    pub bounce_t: f32,
}

impl DockItem {
    pub fn default_items() -> Vec<Self> {
        let browser_cmd = detect_browser();
        let browser_proc = if browser_cmd.to_lowercase().contains("chrome") {
            "chrome.exe"
        } else if browser_cmd.to_lowercase().contains("firefox") {
            "firefox.exe"
        } else {
            "msedge.exe"
        };

        vec![
            Self {
                label: "Aether Finder".into(),
                command: "__AETHER_FINDER__".into(),
                process_hint: "aether-finder.exe".into(),
                icon: DockIconKind::Finder,
                current_scale: 1.0,
                bounce_t: 0.0,
            },
            Self {
                label: "Navegador".into(),
                command: browser_cmd,
                process_hint: browser_proc.into(),
                icon: DockIconKind::Browser,
                current_scale: 1.0,
                bounce_t: 0.0,
            },
            Self {
                label: "Terminal".into(),
                command: "wt.exe".into(),
                process_hint: "windowsterminal.exe".into(),
                icon: DockIconKind::Terminal,
                current_scale: 1.0,
                bounce_t: 0.0,
            },
            Self {
                label: "VS Code".into(),
                command: detect_vscode(),
                process_hint: "code.exe".into(),
                icon: DockIconKind::Code,
                current_scale: 1.0,
                bounce_t: 0.0,
            },
            Self {
                label: "Notas".into(),
                command: "notepad.exe".into(),
                process_hint: "notepad.exe".into(),
                icon: DockIconKind::Notes,
                current_scale: 1.0,
                bounce_t: 0.0,
            },
            Self {
                label: "Calculadora".into(),
                command: "calc.exe".into(),
                process_hint: "calculatorapp.exe".into(),
                icon: DockIconKind::Calculator,
                current_scale: 1.0,
                bounce_t: 0.0,
            },
        ]
    }
}

fn detect_vscode() -> String {
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        let p = std::path::PathBuf::from(local).join("Programs\\Microsoft VS Code\\Code.exe");
        if p.exists() {
            return p.to_string_lossy().to_string();
        }
    }
    let prog = r"C:\Program Files\Microsoft VS Code\Code.exe";
    if std::path::Path::new(prog).exists() {
        return prog.to_string();
    }
    "notepad.exe".to_string()
}

fn detect_browser() -> String {
    let candidates = [
        r"C:\Program Files\Google\Chrome\Application\chrome.exe",
        r"C:\Program Files (x86)\Google\Chrome\Application\chrome.exe",
        r"C:\Program Files\Mozilla Firefox\firefox.exe",
        r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe",
    ];
    for c in candidates {
        if std::path::Path::new(c).exists() {
            return c.to_string();
        }
    }
    "msedge.exe".to_string()
}

pub fn render_winglass_dock(app: &mut AetherShellApp, ctx: &egui::Context, _p: &MacPalette) {
    let ppp = ctx.pixels_per_point().max(1.0);
    let screen_w_px = app.screen.width.round() as i32;
    let screen_h_px = app.screen.height.round() as i32;
    let screen_w = app.screen.width / ppp;

    let dock_h = 54.0_f32;
    let dock_w = (screen_w - 28.0).max(760.0);
    let dock_w_px = (dock_w * ppp).round() as i32;
    let dock_h_px = (dock_h * ppp).round() as i32;
    let x_px = ((screen_w_px - dock_w_px) / 2).max(0);
    let bottom_margin_px = (8.0 * ppp).round() as i32;
    let y_shown_px = (screen_h_px - dock_h_px - bottom_margin_px).max(0);
    let y_hidden_px = screen_h_px + 6;

    // Apply Windows 11 Liquid Glass Acrylic + rounded pill region ONCE
    if !app.glass_applied {
        if let Some(hwnd) = app.main_hwnd {
            ctx.send_viewport_cmd(ViewportCommand::InnerSize(vec2(dock_w, dock_h)));
            apply_liquid_glass_style(hwnd, dock_w_px, dock_h_px, dock_h_px);
            move_hwnd_no_activate(hwnd, x_px, y_shown_px);
            app.last_dock_y_px = y_shown_px;
            app.glass_applied = true;
        }
    }

    // Smart Auto-Hide (slides down smoothly when maximized app overlaps, pops up at bottom edge)
    let (cx, cy) = cursor_pos_px();
    let near_bottom = cy >= screen_h_px - 6;
    let inside_dock = app.dock_slide < 0.75
        && cy >= y_shown_px - 16
        && cx >= x_px - 12
        && cx <= x_px + dock_w_px + 12;

    let should_show = if !app.dock_auto_hide || app.menu_open || app.spotlight_open {
        true
    } else if near_bottom || inside_dock {
        true
    } else {
        !foreground_overlaps_dock(screen_h_px, dock_h_px + 14)
    };

    let target_slide = if should_show { 0.0_f32 } else { 1.0_f32 };
    let dt = ctx.input(|i| i.stable_dt).clamp(0.001, 0.05);
    let slide_diff = target_slide - app.dock_slide;
    if slide_diff.abs() > 0.003 {
        app.dock_slide += slide_diff * (1.0 - (-16.0 * dt).exp());
        ctx.request_repaint();
    } else {
        app.dock_slide = target_slide;
    }

    let cur_y_px =
        (y_shown_px as f32 + (y_hidden_px - y_shown_px) as f32 * app.dock_slide).round() as i32;
    if app.last_dock_y_px != cur_y_px {
        if let Some(hwnd) = app.main_hwnd {
            move_hwnd_no_activate(hwnd, x_px, cur_y_px);
        }
        app.last_dock_y_px = cur_y_px;
    }

    // Collect dynamically open Windows apps not already pinned
    let pinned_exes: std::collections::HashSet<&str> = app
        .dock_items
        .iter()
        .filter(|i| !i.process_hint.is_empty())
        .map(|i| i.process_hint.as_str())
        .collect();
    let dynamic_apps: Vec<OpenAppWindow> = app
        .open_windows
        .iter()
        .filter(|w| !pinned_exes.contains(w.exe_name.as_str()))
        .take(8)
        .cloned()
        .collect();

    let panel_frame = Frame::NONE
        .fill(Color32::TRANSPARENT)
        .inner_margin(Margin::same(0));

    egui::CentralPanel::default()
        .frame(panel_frame)
        .show(ctx, |ui| {
            let full = ui.max_rect();
            let radius = (full.height() * 0.5).round() as u8;

            // Liquid Glass multi-stop horizontal backdrop (vibrant glass tint left -> deep obsidian right)
            paint_liquid_glass_bar(ui.painter(), full, radius);

            // =================================================================
            // 1. LEFT ZONE: Liquid Glass Widget Bubbles (Start, Date, CPU, Finder, Settings)
            // =================================================================
            let mut lx = full.min.x + 10.0;
            let cy_bar = full.center().y;

            // (a) Start / WinGlass Menu capsule (58 x 36)
            let start_rect = Rect::from_min_size(pos2(lx, cy_bar - 18.0), vec2(58.0, 36.0));
            let start_resp = ui.interact(start_rect, egui::Id::new("wg_start"), Sense::click());
            paint_glass_bubble(
                ui.painter(),
                start_rect,
                18,
                start_resp.hovered() || app.menu_open,
            );
            // Glossy purple-blue orb inside left of capsule
            let orb = Rect::from_min_size(start_rect.min + vec2(6.0, 5.0), vec2(26.0, 26.0));
            paint_squircle_base(
                ui.painter(),
                orb,
                Color32::from_rgb(138, 128, 255),
                Color32::from_rgb(76, 118, 255),
            );
            // 4 tiny status dots (WinGlass signature!)
            for i in 0..4 {
                let dx = start_rect.min.x + 37.0 + i as f32 * 4.2;
                let dy = start_rect.max.y - 12.0;
                ui.painter().rect_filled(
                    Rect::from_min_size(pos2(dx, dy), vec2(2.6, 4.5)),
                    CornerRadius::same(1),
                    Color32::from_rgba_unmultiplied(245, 245, 255, 220),
                );
            }
            if start_resp.clicked() {
                app.menu_open = !app.menu_open;
                app.spotlight_open = false;
            }
            lx += 64.0;

            // (b) Date capsule ("9 Dez")
            let now = Local::now();
            let date_rect = Rect::from_min_size(pos2(lx, cy_bar - 18.0), vec2(58.0, 36.0));
            let date_resp = ui.interact(date_rect, egui::Id::new("wg_date"), Sense::click());
            paint_glass_bubble(ui.painter(), date_rect, 18, date_resp.hovered());
            ui.painter().text(
                pos2(date_rect.min.x + 16.0, cy_bar),
                Align2::CENTER_CENTER,
                now.day().to_string(),
                FontId::proportional(13.0),
                Color32::from_rgb(106, 186, 255),
            );
            ui.painter().text(
                pos2(date_rect.min.x + 39.0, cy_bar),
                Align2::CENTER_CENTER,
                month_pt_short(now.month()),
                FontId::proportional(12.0),
                Color32::from_rgb(240, 242, 250),
            );
            if date_resp.clicked() {
                app.menu_open = false;
                app.spotlight_open = !app.spotlight_open;
                app.spotlight_focus = app.spotlight_open;
            }
            lx += 64.0;

            // (c) Live CPU / RAM Equalizer circle (36 x 36)
            let stat_rect = Rect::from_min_size(pos2(lx, cy_bar - 18.0), vec2(36.0, 36.0));
            let stat_resp = ui.interact(stat_rect, egui::Id::new("wg_stats"), Sense::click());
            paint_glass_bubble(ui.painter(), stat_rect, 18, stat_resp.hovered());
            let cpu_h = (4.0 + (app.stats.cpu_percent / 100.0) * 11.0).clamp(4.0, 15.0);
            let ram_h = (4.0 + (app.stats.ram_percent / 100.0) * 11.0).clamp(4.0, 15.0);
            let bars = [
                (stat_rect.center().x - 6.0, cpu_h, Color32::from_rgb(112, 168, 255)),
                (stat_rect.center().x - 1.0, ram_h, Color32::from_rgb(96, 138, 255)),
                (
                    stat_rect.center().x + 4.0,
                    ((cpu_h + ram_h) * 0.55).clamp(5.0, 15.0),
                    Color32::from_rgb(64, 224, 152),
                ),
            ];
            let base_y = stat_rect.center().y + 7.0;
            for (bx, bh, col) in bars {
                ui.painter().rect_filled(
                    Rect::from_min_size(pos2(bx, base_y - bh), vec2(3.2, bh)),
                    CornerRadius::same(1),
                    col,
                );
            }
            if stat_resp.clicked() {
                launch_command("taskmgr.exe", &[]);
            }
            lx += 42.0;

            // (d) Aether Finder quick circle (36 x 36)
            let doc_rect = Rect::from_min_size(pos2(lx, cy_bar - 18.0), vec2(36.0, 36.0));
            let doc_resp = ui.interact(doc_rect, egui::Id::new("wg_finder_btn"), Sense::click());
            paint_glass_bubble(ui.painter(), doc_rect, 18, doc_resp.hovered());
            let mini_doc = Rect::from_center_size(doc_rect.center(), vec2(12.0, 15.0));
            ui.painter().rect_stroke(
                mini_doc,
                CornerRadius::same(2),
                Stroke::new(1.4_f32, Color32::from_rgb(255, 178, 72)),
                StrokeKind::Inside,
            );
            ui.painter().line_segment(
                [
                    pos2(mini_doc.min.x + 3.0, mini_doc.center().y - 1.5),
                    pos2(mini_doc.max.x - 3.0, mini_doc.center().y - 1.5),
                ],
                Stroke::new(1.2_f32, Color32::from_rgb(255, 178, 72)),
            );
            ui.painter().line_segment(
                [
                    pos2(mini_doc.min.x + 3.0, mini_doc.center().y + 2.5),
                    pos2(mini_doc.max.x - 4.0, mini_doc.center().y + 2.5),
                ],
                Stroke::new(1.2_f32, Color32::from_rgb(255, 178, 72)),
            );
            if doc_resp.clicked() {
                launch_aether_finder(None);
            }
            lx += 42.0;

            // (e) Settings / Focus circle (36 x 36)
            let cfg_rect = Rect::from_min_size(pos2(lx, cy_bar - 18.0), vec2(36.0, 36.0));
            let cfg_resp = ui.interact(cfg_rect, egui::Id::new("wg_cfg"), Sense::click());
            paint_glass_bubble(ui.painter(), cfg_rect, 18, cfg_resp.hovered());
            ui.painter().circle_stroke(
                cfg_rect.center(),
                7.0,
                Stroke::new(1.4_f32, Color32::from_rgba_unmultiplied(240, 242, 250, 220)),
            );
            ui.painter().line_segment(
                [cfg_rect.center(), cfg_rect.center() + vec2(0.0, -4.0)],
                Stroke::new(1.4_f32, Color32::WHITE),
            );
            ui.painter().line_segment(
                [cfg_rect.center(), cfg_rect.center() + vec2(3.0, 2.0)],
                Stroke::new(1.4_f32, Color32::WHITE),
            );
            if cfg_resp.clicked() {
                launch_command("ms-settings:", &[]);
            }

            // =================================================================
            // 2. CENTER ZONE: Glossy Pinned + Dynamic Open Windows Apps
            // =================================================================
            let base_size = 33.0_f32;
            let spacing = 9.0_f32;
            let hover_pos = ctx.pointer_hover_pos();
            let total_apps = app.dock_items.len() + dynamic_apps.len();
            let sep_w = if dynamic_apps.is_empty() { 0.0 } else { 12.0 };
            let total_base_w = total_apps as f32 * (base_size + spacing) - spacing + sep_w;
            let base_start_x = full.center().x - total_base_w * 0.5;

            let mut animating = hover_pos.is_some();
            let smooth_k = 1.0 - (-22.0 * dt).exp();

            for (idx, item) in app.dock_items.iter_mut().enumerate() {
                let approx_cx = base_start_x + idx as f32 * (base_size + spacing) + base_size * 0.5;
                let target_scale = hover_scale(hover_pos, approx_cx);
                let diff = target_scale - item.current_scale;
                if diff.abs() > 0.002 {
                    item.current_scale += diff * smooth_k;
                    animating = true;
                } else {
                    item.current_scale = target_scale;
                }
                if item.bounce_t > 0.0 {
                    item.bounce_t = (item.bounce_t - dt * 2.5).max(0.0);
                    animating = true;
                }
            }

            for (d_idx, win) in dynamic_apps.iter().enumerate() {
                let approx_cx = base_start_x
                    + (app.dock_items.len() + d_idx) as f32 * (base_size + spacing)
                    + sep_w
                    + base_size * 0.5;
                let target_scale = hover_scale(hover_pos, approx_cx);
                let entry = app
                    .dynamic_scales
                    .entry(win.exe_name.clone())
                    .or_insert((1.0, 0.0));
                let diff = target_scale - entry.0;
                if diff.abs() > 0.002 {
                    entry.0 += diff * smooth_k;
                    animating = true;
                } else {
                    entry.0 = target_scale;
                }
                if entry.1 > 0.0 {
                    entry.1 = (entry.1 - dt * 2.5).max(0.0);
                    animating = true;
                }
            }

            if animating {
                ctx.request_repaint();
            }

            // Compute exact centered width
            let mut content_w = 0.0_f32;
            for item in &app.dock_items {
                content_w += base_size * item.current_scale + spacing;
            }
            if !dynamic_apps.is_empty() {
                content_w += 12.0;
                for win in &dynamic_apps {
                    let sc = app
                        .dynamic_scales
                        .get(&win.exe_name)
                        .map(|v| v.0)
                        .unwrap_or(1.0);
                    content_w += base_size * sc + spacing;
                }
            }
            content_w = (content_w - spacing).max(0.0);

            let mut cursor_x = full.center().x - content_w * 0.5;
            let mut clicked_pinned: Option<usize> = None;
            let mut clicked_dynamic: Option<(String, isize)> = None;

            for (idx, item) in app.dock_items.iter().enumerate() {
                let sz = base_size * item.current_scale;
                let bounce = if item.bounce_t > 0.0 {
                    (item.bounce_t * std::f32::consts::PI).sin().abs() * 5.0
                } else {
                    0.0
                };
                let icon_rect = Rect::from_center_size(
                    pos2(cursor_x + sz * 0.5, cy_bar - bounce),
                    vec2(sz, sz),
                );
                let hit_rect = Rect::from_min_max(
                    pos2(cursor_x - 3.0, full.min.y + 2.0),
                    pos2(cursor_x + sz + 3.0, full.max.y - 2.0),
                );
                let resp = ui.interact(hit_rect, egui::Id::new(("wg_pin", idx)), Sense::click());
                paint_dock_icon(ui.painter(), icon_rect, item.icon);

                if !item.process_hint.is_empty() && app.running_procs.contains(&item.process_hint) {
                    let pill = Rect::from_center_size(
                        pos2(icon_rect.center().x, full.max.y - 4.0),
                        vec2(10.0, 2.5),
                    );
                    ui.painter().rect_filled(
                        pill,
                        CornerRadius::same(2),
                        Color32::from_rgb(120, 200, 255),
                    );
                }

                if resp.clicked() {
                    clicked_pinned = Some(idx);
                }
                cursor_x += sz + spacing;
            }

            if !dynamic_apps.is_empty() {
                let sep_x = cursor_x + 2.0;
                ui.painter().line_segment(
                    [pos2(sep_x, full.min.y + 13.0), pos2(sep_x, full.max.y - 13.0)],
                    Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 42)),
                );
                cursor_x += 12.0;

                for (d_idx, win) in dynamic_apps.iter().enumerate() {
                    let (sc, bt) = app
                        .dynamic_scales
                        .get(&win.exe_name)
                        .copied()
                        .unwrap_or((1.0, 0.0));
                    let sz = base_size * sc;
                    let bounce = if bt > 0.0 {
                        (bt * std::f32::consts::PI).sin().abs() * 5.0
                    } else {
                        0.0
                    };
                    let icon_rect = Rect::from_center_size(
                        pos2(cursor_x + sz * 0.5, cy_bar - bounce),
                        vec2(sz, sz),
                    );
                    let hit_rect = Rect::from_min_max(
                        pos2(cursor_x - 3.0, full.min.y + 2.0),
                        pos2(cursor_x + sz + 3.0, full.max.y - 2.0),
                    );
                    let resp = ui.interact(
                        hit_rect,
                        egui::Id::new(("wg_dyn", d_idx, &win.exe_name)),
                        Sense::click(),
                    );
                    paint_dynamic_app_icon(ui.painter(), icon_rect, &win.friendly_name);

                    let pill = Rect::from_center_size(
                        pos2(icon_rect.center().x, full.max.y - 4.0),
                        vec2(10.0, 2.5),
                    );
                    ui.painter().rect_filled(
                        pill,
                        CornerRadius::same(2),
                        Color32::from_rgb(235, 240, 255),
                    );

                    if resp.clicked() {
                        clicked_dynamic = Some((win.exe_name.clone(), win.hwnd));
                    }
                    cursor_x += sz + spacing;
                }
            }

            // =================================================================
            // 3. RIGHT ZONE: Windows 11 Liquid Glass Stacked Clock & Date
            // =================================================================
            let clock_rect = Rect::from_min_max(
                pos2(full.max.x - 104.0, full.min.y + 4.0),
                pos2(full.max.x - 16.0, full.max.y - 4.0),
            );
            let clock_resp = ui.interact(clock_rect, egui::Id::new("wg_clock"), Sense::click());
            if clock_resp.hovered() {
                ui.painter().rect_filled(
                    clock_rect,
                    CornerRadius::same(14),
                    Color32::from_rgba_unmultiplied(255, 255, 255, 20),
                );
            }
            ui.painter().text(
                pos2(clock_rect.max.x - 6.0, cy_bar - 7.5),
                Align2::RIGHT_CENTER,
                now.format("%H:%M").to_string(),
                FontId::proportional(13.0),
                Color32::WHITE,
            );
            ui.painter().text(
                pos2(clock_rect.max.x - 6.0, cy_bar + 8.0),
                Align2::RIGHT_CENTER,
                now.format("%d/%m/%Y").to_string(),
                FontId::proportional(10.5),
                Color32::from_rgba_unmultiplied(220, 224, 236, 200),
            );
            if clock_resp.clicked() {
                app.menu_open = !app.menu_open;
            }

            // Execute clicks
            if let Some(idx) = clicked_pinned {
                app.menu_open = false;
                app.dock_items[idx].bounce_t = 1.0;
                ctx.request_repaint();
                let cmd = app.dock_items[idx].command.clone();
                let proc_hint = app.dock_items[idx].process_hint.clone();
                if !proc_hint.is_empty() && toggle_running_app_window(&proc_hint) {
                    // Toggled existing window
                } else if cmd == "__AETHER_FINDER__" {
                    launch_aether_finder(None);
                } else {
                    launch_command(&cmd, &[]);
                }
            }
            if let Some((exe, hwnd)) = clicked_dynamic {
                app.menu_open = false;
                if let Some(entry) = app.dynamic_scales.get_mut(&exe) {
                    entry.1 = 1.0;
                }
                ctx.request_repaint();
                toggle_hwnd_window(hwnd);
            }
        });
}

/// Floating WinGlass Quick Menu above the left Start capsule.
pub fn render_winglass_menu(app: &mut AetherShellApp, ctx: &egui::Context, p: &MacPalette) {
    if !app.menu_open {
        return;
    }

    let ppp = ctx.pixels_per_point().max(1.0);
    let screen_h = app.screen.height / ppp;
    let w = 250.0_f32;
    let h = 236.0_f32;
    let x = 18.0_f32;
    let y = (screen_h - 54.0 - 16.0 - h).max(20.0);

    let vp_id = ViewportId::from_hash_of("winglass_quick_menu");
    let builder = ViewportBuilder::default()
        .with_title("WinGlass Menu")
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
        let m_ppp = m_ctx.pixels_per_point();
        apply_rounded_window_region(
            "WinGlass Menu",
            (w * m_ppp).round() as i32,
            (h * m_ppp).round() as i32,
            (28.0 * m_ppp).round() as i32,
        );

        if m_ctx.input(|i| i.key_pressed(Key::Escape)) {
            app.menu_open = false;
            return;
        }

        let frame = Frame::NONE
            .fill(Color32::from_rgb(26, 24, 34))
            .corner_radius(CornerRadius::same(14))
            .inner_margin(Margin::same(10))
            .stroke(Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 48)));

        egui::CentralPanel::default().frame(frame).show(m_ctx, |ui| {
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 3.0;
                ui.label(
                    RichText::new("WinGlass Dock  •  Liquid Glass")
                        .strong()
                        .size(11.5)
                        .color(Color32::from_rgb(176, 174, 198)),
                );
                ui.separator();

                if glass_menu_btn(ui, "Abrir Aether Finder", p) {
                    launch_aether_finder(None);
                    app.menu_open = false;
                }
                if glass_menu_btn(ui, "Busca Rápida (Spotlight)", p) {
                    app.menu_open = false;
                    app.spotlight_open = true;
                    app.spotlight_focus = true;
                }
                if glass_menu_btn(ui, "Downloads (Aether Finder)", p) {
                    launch_aether_finder(dirs::download_dir().as_deref());
                    app.menu_open = false;
                }
                ui.separator();
                let ah_lbl = if app.dock_auto_hide {
                    "Auto-ocultar Dock: Ligado"
                } else {
                    "Auto-ocultar Dock: Desligado"
                };
                if glass_menu_btn(ui, ah_lbl, p) {
                    app.dock_auto_hide = !app.dock_auto_hide;
                    app.menu_open = false;
                }
                let tb_lbl = if app.taskbar_hidden {
                    "Mostrar Barra do Windows"
                } else {
                    "Ocultar Barra do Windows"
                };
                if glass_menu_btn(ui, tb_lbl, p) {
                    app.taskbar_hidden = !app.taskbar_hidden;
                    set_windows_taskbar_visible(!app.taskbar_hidden);
                    app.menu_open = false;
                }
                ui.separator();
                if glass_menu_danger(ui, "Sair do WinGlass Dock", p) {
                    app.cleanup_shell();
                    app.menu_open = false;
                    close_app = true;
                }
            });
        });
    });

    if close_app {
        ctx.send_viewport_cmd(ViewportCommand::Close);
    }
}

fn glass_menu_btn(ui: &mut egui::Ui, label: &str, p: &MacPalette) -> bool {
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 27.0), Sense::click());
    if resp.hovered() {
        ui.painter()
            .rect_filled(rect, CornerRadius::same(8), p.accent);
    }
    ui.painter().text(
        rect.min + vec2(10.0, rect.height() * 0.5),
        Align2::LEFT_CENTER,
        label,
        FontId::proportional(12.5),
        Color32::WHITE,
    );
    resp.clicked()
}

fn glass_menu_danger(ui: &mut egui::Ui, label: &str, p: &MacPalette) -> bool {
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 27.0), Sense::click());
    if resp.hovered() {
        ui.painter()
            .rect_filled(rect, CornerRadius::same(8), p.danger);
    }
    ui.painter().text(
        rect.min + vec2(10.0, rect.height() * 0.5),
        Align2::LEFT_CENTER,
        label,
        FontId::proportional(12.5),
        if resp.hovered() { Color32::WHITE } else { p.danger },
    );
    resp.clicked()
}

/// Paints the Liquid Glass horizontal gradient pill + specular glass rims.
fn paint_liquid_glass_bar(painter: &Painter, rect: Rect, radius: u8) {
    // Horizontal translucent gradient mesh (vibrant violet-magenta glass on left -> deep smoked glass on right)
    let left_col = Color32::from_rgba_unmultiplied(118, 42, 134, 214);
    let mid_col = Color32::from_rgba_unmultiplied(44, 28, 58, 224);
    let right_col = Color32::from_rgba_unmultiplied(18, 18, 26, 232);

    let mut mesh = Mesh::default();
    let mid_x = rect.min.x + rect.width() * 0.44;

    let v0 = mesh.vertices.len() as u32;
    mesh.colored_vertex(rect.left_top(), left_col);
    mesh.colored_vertex(pos2(mid_x, rect.min.y), mid_col);
    mesh.colored_vertex(rect.right_top(), right_col);
    mesh.colored_vertex(rect.left_bottom(), left_col);
    mesh.colored_vertex(pos2(mid_x, rect.max.y), mid_col);
    mesh.colored_vertex(rect.right_bottom(), right_col);

    mesh.add_triangle(v0, v0 + 1, v0 + 4);
    mesh.add_triangle(v0, v0 + 4, v0 + 3);
    mesh.add_triangle(v0 + 1, v0 + 2, v0 + 5);
    mesh.add_triangle(v0 + 1, v0 + 5, v0 + 4);
    painter.add(Shape::mesh(mesh));

    // Luminous Liquid Glass border
    painter.rect_stroke(
        rect.shrink(0.5),
        CornerRadius::same(radius),
        Stroke::new(1.2_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 58)),
        StrokeKind::Inside,
    );
    // Crisp specular top reflection line
    painter.line_segment(
        [
            pos2(rect.min.x + radius as f32, rect.min.y + 1.2),
            pos2(rect.max.x - radius as f32, rect.min.y + 1.2),
        ],
        Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 85)),
    );
}

fn paint_glass_bubble(painter: &Painter, rect: Rect, radius: u8, hovered: bool) {
    let fill = if hovered {
        Color32::from_rgba_unmultiplied(255, 255, 255, 54)
    } else {
        Color32::from_rgba_unmultiplied(255, 255, 255, 30)
    };
    let stroke = if hovered {
        Color32::from_rgba_unmultiplied(255, 255, 255, 115)
    } else {
        Color32::from_rgba_unmultiplied(255, 255, 255, 68)
    };
    painter.rect_filled(rect, CornerRadius::same(radius), fill);
    painter.rect_stroke(
        rect,
        CornerRadius::same(radius),
        Stroke::new(1.0_f32, stroke),
        StrokeKind::Inside,
    );
}

fn hover_scale(hover_pos: Option<egui::Pos2>, approx_cx: f32) -> f32 {
    if let Some(hp) = hover_pos {
        let dist = (hp.x - approx_cx).abs();
        let radius = 92.0_f32;
        if dist < radius {
            let t = (dist / radius) * std::f32::consts::FRAC_PI_2;
            return 1.0 + 0.30 * t.cos().powi(2);
        }
    }
    1.0
}

fn month_pt_short(m: u32) -> &'static str {
    match m {
        1 => "Jan",
        2 => "Fev",
        3 => "Mar",
        4 => "Abr",
        5 => "Mai",
        6 => "Jun",
        7 => "Jul",
        8 => "Ago",
        9 => "Set",
        10 => "Out",
        11 => "Nov",
        _ => "Dez",
    }
}

fn paint_squircle_base(painter: &Painter, rect: Rect, top_col: Color32, bot_col: Color32) {
    let r = (rect.width() * 0.25).round() as u8;
    painter.rect_filled(
        rect.translate(vec2(0.0, 2.0)),
        CornerRadius::same(r),
        Color32::from_rgba_unmultiplied(0, 0, 0, 72),
    );
    painter.rect_filled(rect, CornerRadius::same(r), bot_col);
    let top_half = Rect::from_min_size(rect.min, vec2(rect.width(), rect.height() * 0.54));
    painter.rect_filled(
        top_half,
        CornerRadius {
            nw: r,
            ne: r,
            sw: 0,
            se: 0,
        },
        top_col,
    );
    painter.rect_stroke(
        rect,
        CornerRadius::same(r),
        Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 72)),
        StrokeKind::Inside,
    );
}

fn paint_dock_icon(painter: &Painter, rect: Rect, kind: DockIconKind) {
    let w = rect.width();
    let c = rect.center();
    let r = (w * 0.25).round() as u8;

    match kind {
        DockIconKind::Finder => {
            paint_squircle_base(
                painter,
                rect,
                Color32::from_rgb(76, 178, 255),
                Color32::from_rgb(24, 118, 240),
            );
            // Sleek geometric hourglass/bowtie Liquid Glass Finder glyph
            let p1 = pos2(rect.min.x + w * 0.16, rect.min.y + w * 0.18);
            let p2 = pos2(rect.max.x - w * 0.16, rect.min.y + w * 0.18);
            let p3 = pos2(rect.min.x + w * 0.16, rect.max.y - w * 0.18);
            let p4 = pos2(rect.max.x - w * 0.16, rect.max.y - w * 0.18);
            painter.add(Shape::convex_polygon(
                vec![p1, p2, c],
                Color32::from_rgba_unmultiplied(255, 255, 255, 210),
                Stroke::NONE,
            ));
            painter.add(Shape::convex_polygon(
                vec![p3, p4, c],
                Color32::from_rgba_unmultiplied(190, 232, 255, 210),
                Stroke::NONE,
            ));
        }
        DockIconKind::Browser => {
            paint_squircle_base(
                painter,
                rect,
                Color32::from_rgb(164, 112, 138),
                Color32::from_rgb(108, 72, 92),
            );
            let rad = w * 0.28;
            painter.circle_stroke(c, rad, Stroke::new(1.8_f32, Color32::WHITE));
            painter.line_segment(
                [pos2(c.x - rad, c.y), pos2(c.x + rad, c.y)],
                Stroke::new(1.3_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 190)),
            );
        }
        DockIconKind::Terminal => {
            paint_squircle_base(
                painter,
                rect,
                Color32::from_rgb(255, 200, 92),
                Color32::from_rgb(255, 148, 52),
            );
            painter.text(
                c,
                Align2::CENTER_CENTER,
                ">_",
                FontId::monospace((w * 0.36).max(11.0)),
                Color32::from_rgb(42, 26, 12),
            );
        }
        DockIconKind::Code => {
            paint_squircle_base(
                painter,
                rect,
                Color32::from_rgb(92, 224, 196),
                Color32::from_rgb(44, 178, 224),
            );
            let s = Stroke::new((w * 0.085).max(2.4), Color32::WHITE);
            painter.line_segment(
                [pos2(c.x - w * 0.20, c.y - w * 0.14), pos2(c.x + w * 0.16, c.y + w * 0.20)],
                s,
            );
            painter.line_segment(
                [pos2(c.x - w * 0.20, c.y + w * 0.14), pos2(c.x + w * 0.16, c.y - w * 0.20)],
                s,
            );
        }
        DockIconKind::Notes => {
            paint_squircle_base(
                painter,
                rect,
                Color32::from_rgb(218, 138, 255),
                Color32::from_rgb(164, 92, 240),
            );
            for i in 0..3 {
                let y = rect.min.y + w * (0.34 + i as f32 * 0.17);
                painter.line_segment(
                    [pos2(rect.min.x + w * 0.22, y), pos2(rect.max.x - w * 0.22, y)],
                    Stroke::new(1.5_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 220)),
                );
            }
        }
        DockIconKind::Calculator => {
            paint_squircle_base(
                painter,
                rect,
                Color32::from_rgb(112, 108, 118),
                Color32::from_rgb(66, 64, 72),
            );
            let _ = r;
            let b_sz = w * 0.24;
            let gap = w * 0.08;
            let btns = [
                (pos2(c.x - b_sz * 0.5 - gap * 0.5, c.y - b_sz * 0.5 - gap * 0.5), Color32::from_rgb(150, 148, 160)),
                (pos2(c.x + b_sz * 0.5 + gap * 0.5, c.y - b_sz * 0.5 - gap * 0.5), Color32::from_rgb(150, 148, 160)),
                (pos2(c.x - b_sz * 0.5 - gap * 0.5, c.y + b_sz * 0.5 + gap * 0.5), Color32::from_rgb(150, 148, 160)),
                (pos2(c.x + b_sz * 0.5 + gap * 0.5, c.y + b_sz * 0.5 + gap * 0.5), Color32::from_rgb(255, 166, 48)),
            ];
            for (center, col) in btns {
                painter.circle_filled(center, b_sz * 0.52, col);
            }
        }
    }
}

fn paint_dynamic_app_icon(painter: &Painter, rect: Rect, name: &str) {
    let hash: usize = name
        .bytes()
        .fold(0usize, |acc, b| acc.wrapping_mul(31).wrapping_add(b as usize));
    let palettes: [(Color32, Color32); 6] = [
        (Color32::from_rgb(184, 118, 255), Color32::from_rgb(122, 62, 224)),
        (Color32::from_rgb(78, 218, 164), Color32::from_rgb(36, 158, 134)),
        (Color32::from_rgb(255, 132, 118), Color32::from_rgb(220, 68, 72)),
        (Color32::from_rgb(255, 192, 82), Color32::from_rgb(224, 126, 36)),
        (Color32::from_rgb(92, 186, 255), Color32::from_rgb(42, 118, 232)),
        (Color32::from_rgb(255, 118, 188), Color32::from_rgb(208, 56, 136)),
    ];
    let (top, bot) = palettes[hash % palettes.len()];
    paint_squircle_base(painter, rect, top, bot);

    let monogram: String = name
        .split_whitespace()
        .filter_map(|w| w.chars().next())
        .take(2)
        .collect::<String>()
        .to_uppercase();
    let label = if monogram.len() < 2 {
        name.chars().take(2).collect::<String>().to_uppercase()
    } else {
        monogram
    };
    painter.text(
        rect.center(),
        Align2::CENTER_CENTER,
        label,
        FontId::proportional((rect.width() * 0.38).max(11.0)),
        Color32::WHITE,
    );
}
