pub mod dock;
pub mod spotlight;
pub mod win_shell;

use std::collections::{HashMap, HashSet};
use std::time::{Duration, Instant};

use crate::shell::dock::DockItem;
use crate::shell::win_shell::{
    list_open_app_windows, primary_screen_metrics, running_process_names, scan_spotlight_apps,
    set_windows_taskbar_visible, CpuTracker, OpenAppWindow, ScreenMetrics, SpotlightApp,
    SystemStats,
};
use crate::theme::{MacPalette, ThemeMode};

pub struct AetherShellApp {
    pub theme: ThemeMode,
    pub screen: ScreenMetrics,
    pub main_hwnd: Option<isize>,
    pub glass_applied: bool,
    pub dock_auto_hide: bool,
    pub dock_slide: f32, // 0.0 = visible, 1.0 = hidden below screen
    pub last_dock_y_px: i32,
    pub dock_items: Vec<DockItem>,
    pub dynamic_scales: HashMap<String, (f32, f32)>,
    pub open_windows: Vec<OpenAppWindow>,
    pub last_win_poll: Instant,
    pub taskbar_hidden: bool,
    pub cpu_tracker: CpuTracker,
    pub stats: SystemStats,
    pub running_procs: HashSet<String>,
    pub last_poll: Instant,
    pub spotlight_open: bool,
    pub spotlight_focus: bool,
    pub spotlight_query: String,
    pub spotlight_selected: usize,
    pub spotlight_apps: Vec<SpotlightApp>,
    pub menu_open: bool,
}

impl AetherShellApp {
    pub fn new(main_hwnd: Option<isize>) -> Self {
        let mut cpu_tracker = CpuTracker::new();
        let stats = cpu_tracker.sample();
        Self {
            theme: ThemeMode::Dark,
            screen: primary_screen_metrics(),
            main_hwnd,
            glass_applied: false,
            dock_auto_hide: true,
            dock_slide: 0.0,
            last_dock_y_px: -9999,
            dock_items: DockItem::default_items(),
            dynamic_scales: HashMap::new(),
            open_windows: list_open_app_windows(),
            last_win_poll: Instant::now(),
            taskbar_hidden: false,
            cpu_tracker,
            stats,
            running_procs: running_process_names(),
            last_poll: Instant::now(),
            spotlight_open: false,
            spotlight_focus: false,
            spotlight_query: String::new(),
            spotlight_selected: 0,
            spotlight_apps: scan_spotlight_apps(),
            menu_open: false,
        }
    }

    pub fn cleanup_shell(&mut self) {
        if self.taskbar_hidden {
            set_windows_taskbar_visible(true);
            self.taskbar_hidden = false;
        }
    }
}

impl Drop for AetherShellApp {
    fn drop(&mut self) {
        self.cleanup_shell();
    }
}

impl eframe::App for AetherShellApp {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        egui::Rgba::TRANSPARENT.to_array()
    }

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if self.last_win_poll.elapsed() >= Duration::from_millis(400) {
            self.open_windows = list_open_app_windows();
            self.last_win_poll = Instant::now();
        }
        if self.last_poll.elapsed() >= Duration::from_secs(1) {
            self.stats = self.cpu_tracker.sample();
            self.running_procs = running_process_names();
            self.last_poll = Instant::now();
        }
        let repaint_ms = if self.dock_auto_hide { 33 } else { 500 };
        ctx.request_repaint_after(Duration::from_millis(repaint_ms));

        let p = MacPalette::from_mode(self.theme);

        // 1. Main viewport: WinGlass Liquid Glass Full-Width Floating Dock
        dock::render_winglass_dock(self, ctx, &p);

        // 2. Quick Settings / Actions floating popup (above left pill)
        dock::render_winglass_menu(self, ctx, &p);

        // 3. Spotlight Search floating viewport
        spotlight::render_spotlight_viewport(self, ctx, &p);
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.cleanup_shell();
    }
}
