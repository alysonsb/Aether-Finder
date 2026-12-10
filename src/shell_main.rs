#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod shell;
mod theme;

use eframe::egui;
use egui::{ViewportBuilder, WindowLevel};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};

use crate::shell::win_shell::primary_screen_metrics;
use crate::shell::AetherShellApp;
use crate::theme::{apply_macos_style, ThemeMode};

fn main() -> eframe::Result<()> {
    let screen = primary_screen_metrics();
    let dock_h = 54.0_f32;
    let dock_w = (screen.width - 28.0).max(760.0);
    let x = ((screen.width - dock_w) * 0.5).max(0.0);
    let y = (screen.height - dock_h - 8.0).max(0.0);

    let viewport = ViewportBuilder::default()
        .with_title("WinGlass Dock")
        .with_inner_size([dock_w, dock_h])
        .with_position([x, y])
        .with_decorations(false)
        .with_transparent(true)
        .with_taskbar(false)
        .with_resizable(false)
        .with_always_on_top()
        .with_window_level(WindowLevel::AlwaysOnTop);

    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    eframe::run_native(
        "WinGlass Dock",
        options,
        Box::new(|cc| {
            apply_macos_style(&cc.egui_ctx, ThemeMode::Dark);
            cc.egui_ctx.options_mut(|o| o.zoom_with_keyboard = false);

            let mut hwnd_opt = None;
            if let Ok(wh) = cc.window_handle() {
                if let RawWindowHandle::Win32(h) = wh.as_raw() {
                    hwnd_opt = Some(h.hwnd.get());
                }
            }

            Ok(Box::new(AetherShellApp::new(hwnd_opt)))
        }),
    )
}
