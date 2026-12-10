use egui::{
    vec2, Color32, CornerRadius, Frame, Key, Margin, RichText, ScrollArea, Sense, Stroke, TextEdit,
    ViewportBuilder, ViewportId, WindowLevel,
};
use std::path::Path;

use crate::shell::win_shell::{
    apply_rounded_window_region, launch_aether_finder, launch_command, SpotlightApp,
};
use crate::shell::AetherShellApp;
use crate::theme::MacPalette;

pub fn render_spotlight_viewport(app: &mut AetherShellApp, ctx: &egui::Context, p: &MacPalette) {
    if !app.spotlight_open {
        return;
    }

    let w = 560.0_f32;
    let h = 390.0_f32;
    let x = ((app.screen.width - w) * 0.5).max(0.0);
    let y = (app.screen.height * 0.18).max(48.0);

    let vp_id = ViewportId::from_hash_of("aether_spotlight");
    let builder = ViewportBuilder::default()
        .with_title("Spotlight")
        .with_inner_size([w, h])
        .with_position([x, y])
        .with_decorations(false)
        .with_transparent(false)
        .with_taskbar(false)
        .with_resizable(false)
        .with_always_on_top()
        .with_window_level(WindowLevel::AlwaysOnTop);

    ctx.show_viewport_immediate(vp_id, builder, |sp_ctx, _class| {
        let ppp = sp_ctx.pixels_per_point();
        apply_rounded_window_region(
            "Spotlight",
            (w * ppp).round() as i32,
            (h * ppp).round() as i32,
            (28.0 * ppp).round() as i32,
        );
        if sp_ctx.input(|i| i.key_pressed(Key::Escape)) {
            app.spotlight_open = false;
            app.spotlight_query.clear();
            return;
        }

        let outer = Frame::NONE
            .fill(p.bg_popup)
            .corner_radius(CornerRadius::same(14))
            .inner_margin(Margin::same(14))
            .stroke(Stroke::new(1.0_f32, p.border_strong));

        egui::CentralPanel::default().frame(outer).show(sp_ctx, |ui| {
            // Search input bar
            let input_frame = Frame::NONE
                .fill(p.bg_input)
                .corner_radius(CornerRadius::same(10))
                .inner_margin(Margin::symmetric(12, 8));

            input_frame.show(ui, |ui| {
                ui.horizontal(|ui| {
                    let (r, _) = ui.allocate_exact_size(vec2(14.0, 14.0), Sense::hover());
                    ui.painter().circle_filled(r.center(), 5.0, p.accent);
                    let resp = ui.add(
                        TextEdit::singleline(&mut app.spotlight_query)
                            .desired_width(f32::INFINITY)
                            .frame(false)
                            .font(egui::FontId::proportional(16.0))
                            .hint_text("Buscar aplicativos, pastas ou ferramentas..."),
                    );
                    if app.spotlight_focus {
                        resp.request_focus();
                        app.spotlight_focus = false;
                    }
                });
            });

            ui.add_space(10.0);

            let q = app.spotlight_query.trim().to_lowercase();
            let matches: Vec<SpotlightApp> = app
                .spotlight_apps
                .iter()
                .filter(|a| q.is_empty() || a.name.to_lowercase().contains(&q))
                .take(12)
                .cloned()
                .collect();

            if app.spotlight_selected >= matches.len() && !matches.is_empty() {
                app.spotlight_selected = 0;
            }

            if sp_ctx.input(|i| i.key_pressed(Key::ArrowDown)) && !matches.is_empty() {
                app.spotlight_selected = (app.spotlight_selected + 1) % matches.len();
            }
            if sp_ctx.input(|i| i.key_pressed(Key::ArrowUp)) && !matches.is_empty() {
                app.spotlight_selected =
                    (app.spotlight_selected + matches.len() - 1) % matches.len();
            }

            let mut launch_item: Option<SpotlightApp> = None;
            if sp_ctx.input(|i| i.key_pressed(Key::Enter)) {
                if let Some(sel) = matches.get(app.spotlight_selected) {
                    launch_item = Some(sel.clone());
                }
            }

            ScrollArea::vertical().show(ui, |ui| {
                if matches.is_empty() {
                    ui.add_space(32.0);
                    ui.vertical_centered(|ui| {
                        ui.label(
                            RichText::new("Nenhum resultado encontrado.")
                                .size(13.0)
                                .color(p.text_muted),
                        );
                    });
                    return;
                }

                for (idx, item) in matches.iter().enumerate() {
                    let is_sel = idx == app.spotlight_selected;
                    let (rect, resp) =
                        ui.allocate_exact_size(vec2(ui.available_width(), 38.0), Sense::click());

                    if is_sel {
                        ui.painter()
                            .rect_filled(rect, CornerRadius::same(8), p.bg_selected);
                    } else if resp.hovered() {
                        ui.painter()
                            .rect_filled(rect, CornerRadius::same(8), p.bg_hover);
                    }

                    let title_col = if is_sel {
                        Color32::WHITE
                    } else {
                        p.text_primary
                    };
                    let sub_col = if is_sel {
                        Color32::from_rgba_unmultiplied(255, 255, 255, 200)
                    } else {
                        p.text_muted
                    };

                    ui.painter().text(
                        rect.min + vec2(12.0, 12.0),
                        egui::Align2::LEFT_CENTER,
                        &item.name,
                        egui::FontId::proportional(13.5),
                        title_col,
                    );
                    ui.painter().text(
                        rect.min + vec2(12.0, 27.0),
                        egui::Align2::LEFT_CENTER,
                        &item.subtitle,
                        egui::FontId::proportional(11.0),
                        sub_col,
                    );

                    if resp.clicked() {
                        launch_item = Some(item.clone());
                    }
                }
            });

            if let Some(item) = launch_item {
                if item.target == "__AETHER_FINDER__" {
                    launch_aether_finder(None);
                } else if item.is_folder {
                    launch_aether_finder(Some(Path::new(&item.target)));
                } else {
                    launch_command(&item.target, &[]);
                }
                app.spotlight_open = false;
                app.spotlight_query.clear();
            }
        });
    });
}
