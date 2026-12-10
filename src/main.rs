#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod archive;
mod cleaner;
mod config;
mod disks;
mod fs_engine;
mod i18n;
mod icons;
mod installed;
mod preview;
mod recovery;
mod state;
mod theme;
mod ui;
mod watcher;
mod win_native;

use eframe::egui;
use raw_window_handle::{HasWindowHandle, RawWindowHandle};

use crate::config::AppConfig;
use crate::state::AetherApp;
use crate::theme::apply_macos_style;
use crate::win_native::{apply_dwm_window_style, build_app_icon};

impl eframe::App for AetherApp {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        let bg = crate::theme::MacPalette::from_mode(self.theme).bg_window;
        egui::Rgba::from(bg).to_array()
    }

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        ui::render_app(self, ctx);
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.config.save();
    }
}

fn main() -> eframe::Result<()> {
    let config = AppConfig::load();
    let initial_theme = config.theme_mode();
    let initial_accent = config.accent_rgb;
    let initial_dir = std::env::args().nth(1).map(std::path::PathBuf::from);

    let viewport = egui::ViewportBuilder::default()
        .with_title("Aether Finder")
        .with_inner_size([config.window_width, config.window_height])
        .with_min_inner_size([760.0, 480.0])
        .with_decorations(false)
        .with_transparent(false)
        .with_icon(build_app_icon());

    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    eframe::run_native(
        "Aether Finder",
        options,
        Box::new(move |cc| {
            apply_macos_style(&cc.egui_ctx, initial_theme, initial_accent);
            cc.egui_ctx.options_mut(|o| o.zoom_with_keyboard = false);

            let mut hwnd_opt = None;
            if let Ok(wh) = cc.window_handle() {
                if let RawWindowHandle::Win32(h) = wh.as_raw() {
                    let hwnd_val = h.hwnd.get();
                    hwnd_opt = Some(hwnd_val);
                    apply_dwm_window_style(hwnd_val, config.dark_mode);
                }
            }

            Ok(Box::new(AetherApp::new(hwnd_opt, config, initial_dir)))
        }),
    )
}
