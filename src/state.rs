use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::mpsc::Receiver;

use crate::archive::ArchiveJobResult;
use crate::cleaner::SmartCleanState;
use crate::config::AppConfig;
use crate::disks::DisksState;
use crate::installed::InstalledState;
use crate::recovery::RecoveryState;
use crate::fs_engine::{
    entry_from_path, read_directory, spawn_paste_job, spawn_recursive_search, CopyProgress,
    FileEntry, SortConfig,
};
use crate::icons::SidebarGlyph;
use crate::preview::PreviewManager;
use crate::theme::ThemeMode;
use crate::watcher::DirWatcher;
use crate::win_native::{list_drives, DriveInfo};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ViewMode {
    Columns, // macOS Miller Columns
    List,    // Details table
    Grid,    // Icon / Thumbnail grid
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PaneLayout {
    Single,    // 1 pane (normal)
    DualSplit, // 2 panes side by side
    Triple,    // 3 panes: Left main + Right top & bottom (FileOS)
    Quad,      // 4 panes: 2x2 grid
}

impl PaneLayout {
    pub fn pane_count(self) -> usize {
        match self {
            PaneLayout::Single => 1,
            PaneLayout::DualSplit => 2,
            PaneLayout::Triple => 3,
            PaneLayout::Quad => 4,
        }
    }
}

#[derive(Debug, Clone)]
pub struct SidebarFavorite {
    pub label: String,
    pub path: PathBuf,
    pub glyph: SidebarGlyph,
}

#[derive(Debug, Clone)]
pub struct MillerColumn {
    pub dir: PathBuf,
    pub entries: Vec<FileEntry>,
    pub selected: Option<PathBuf>,
}

pub struct TabState {
    pub current_dir: PathBuf,
    pub entries: Vec<FileEntry>,
    pub history: Vec<PathBuf>,
    pub history_idx: usize,
    pub selected: HashSet<PathBuf>,
    pub primary_selected: Option<PathBuf>,
    pub view_mode: ViewMode,
    pub sort: SortConfig,
    pub search_query: String,
    pub deep_search_results: Option<Vec<FileEntry>>,
    pub search_rx: Option<Receiver<Vec<FileEntry>>>,
    pub columns: Vec<MillerColumn>,
    pub column_widths: Vec<f32>,
    pub inspector_width: f32,
    pub error_msg: Option<String>,
    pub active_tag_filter: Option<String>,
}

impl TabState {
    pub fn new(start_dir: PathBuf, show_hidden: bool, default_view: ViewMode) -> Self {
        let mut tab = Self {
            current_dir: start_dir.clone(),
            entries: Vec::new(),
            history: vec![start_dir],
            history_idx: 0,
            selected: HashSet::new(),
            primary_selected: None,
            view_mode: default_view,
            sort: SortConfig::default(),
            search_query: String::new(),
            deep_search_results: None,
            search_rx: None,
            columns: Vec::new(),
            column_widths: Vec::new(),
            inspector_width: 270.0,
            error_msg: None,
            active_tag_filter: None,
        };
        tab.reload(show_hidden);
        tab
    }

    pub fn title(&self) -> String {
        if self.active_tag_filter.is_some() {
            return "Etiqueta".to_string();
        }
        if let Some(name) = self.current_dir.file_name().and_then(|n| n.to_str()) {
            if !name.is_empty() {
                return name.to_string();
            }
        }
        self.current_dir.to_string_lossy().to_string()
    }

    pub fn title_with_config(&self, config: &AppConfig) -> String {
        if let Some(tag_id) = &self.active_tag_filter {
            let lbl = config
                .tag_by_id(tag_id)
                .map(|t| t.label.as_str())
                .unwrap_or("Etiqueta");
            return format!("Etiqueta: {}", lbl);
        }
        self.title()
    }

    pub fn navigate_to(&mut self, dir: PathBuf, show_hidden: bool) {
        if !dir.exists() || !dir.is_dir() {
            self.error_msg = Some(format!("Pasta não encontrada: {}", dir.display()));
            return;
        }
        self.active_tag_filter = None;
        if self.current_dir != dir {
            self.history.truncate(self.history_idx + 1);
            self.history.push(dir.clone());
            self.history_idx = self.history.len() - 1;
            self.current_dir = dir;
        }
        self.clear_search();
        self.selected.clear();
        self.primary_selected = None;
        self.reload(show_hidden);
    }

    pub fn go_back(&mut self, show_hidden: bool) {
        if self.history_idx > 0 {
            self.active_tag_filter = None;
            self.history_idx -= 1;
            self.current_dir = self.history[self.history_idx].clone();
            self.clear_search();
            self.selected.clear();
            self.primary_selected = None;
            self.reload(show_hidden);
        }
    }

    pub fn go_forward(&mut self, show_hidden: bool) {
        if self.history_idx + 1 < self.history.len() {
            self.active_tag_filter = None;
            self.history_idx += 1;
            self.current_dir = self.history[self.history_idx].clone();
            self.clear_search();
            self.selected.clear();
            self.primary_selected = None;
            self.reload(show_hidden);
        }
    }

    pub fn go_up(&mut self, show_hidden: bool) {
        if let Some(parent) = self.current_dir.parent() {
            self.navigate_to(parent.to_path_buf(), show_hidden);
        }
    }

    pub fn can_go_back(&self) -> bool {
        self.history_idx > 0
    }

    pub fn can_go_forward(&self) -> bool {
        self.history_idx + 1 < self.history.len()
    }

    pub fn clear_search(&mut self) {
        self.search_query.clear();
        self.deep_search_results = None;
        self.search_rx = None;
    }

    pub fn trigger_deep_search(&mut self, show_hidden: bool, ctx: &egui::Context) {
        let q = self.search_query.trim().to_string();
        if q.len() < 2 {
            self.deep_search_results = None;
            self.search_rx = None;
            return;
        }
        self.search_rx = Some(spawn_recursive_search(
            self.current_dir.clone(),
            q,
            show_hidden,
            ctx.clone(),
        ));
    }

    pub fn poll_search(&mut self) {
        if let Some(rx) = &self.search_rx {
            if let Ok(results) = rx.try_recv() {
                self.deep_search_results = Some(results);
                self.search_rx = None;
            }
        }
    }

    pub fn reload(&mut self, show_hidden: bool) {
        match read_directory(&self.current_dir, show_hidden, self.sort) {
            Ok(entries) => {
                self.entries = entries;
                self.error_msg = None;
            }
            Err(e) => {
                self.entries.clear();
                self.error_msg = Some(e);
            }
        }
        self.rebuild_miller_columns(show_hidden);
    }

    pub fn rebuild_miller_columns(&mut self, show_hidden: bool) {
        let first = MillerColumn {
            dir: self.current_dir.clone(),
            entries: self.entries.clone(),
            selected: self.columns.first().and_then(|c| {
                if c.dir == self.current_dir {
                    c.selected.clone()
                } else {
                    None
                }
            }),
        };

        let mut new_cols = vec![first];
        let mut idx = 0;
        while idx < new_cols.len() {
            let sel = new_cols[idx].selected.clone();
            if let Some(sel_path) = sel {
                if sel_path.is_dir() {
                    if let Ok(entries) = read_directory(&sel_path, show_hidden, self.sort) {
                        let prev_sel = self.columns.get(idx + 1).and_then(|c| {
                            if c.dir == sel_path {
                                c.selected.clone()
                            } else {
                                None
                            }
                        });
                        new_cols.push(MillerColumn {
                            dir: sel_path,
                            entries,
                            selected: prev_sel,
                        });
                    }
                }
            }
            idx += 1;
            if idx >= 8 {
                break;
            }
        }
        self.columns = new_cols;
    }

    pub fn select_in_column(
        &mut self,
        col_idx: usize,
        entry: &FileEntry,
        show_hidden: bool,
        ctrl: bool,
    ) {
        if col_idx >= self.columns.len() {
            return;
        }
        if ctrl {
            if self.selected.contains(&entry.path) {
                self.selected.remove(&entry.path);
            } else {
                self.selected.insert(entry.path.clone());
            }
            self.primary_selected = Some(entry.path.clone());
            return;
        }

        self.columns[col_idx].selected = Some(entry.path.clone());
        self.columns.truncate(col_idx + 1);
        self.selected.clear();
        self.selected.insert(entry.path.clone());
        self.primary_selected = Some(entry.path.clone());

        if entry.is_dir {
            if let Ok(entries) = read_directory(&entry.path, show_hidden, self.sort) {
                self.columns.push(MillerColumn {
                    dir: entry.path.clone(),
                    entries,
                    selected: None,
                });
            }
        }
    }

    /// Handles Single-click, Ctrl+Click (toggle), and Shift+Click (range select).
    pub fn handle_item_click(
        &mut self,
        entries: &[FileEntry],
        clicked_idx: usize,
        ctrl: bool,
        shift: bool,
    ) {
        let Some(entry) = entries.get(clicked_idx) else {
            return;
        };
        if shift {
            if let Some(primary) = &self.primary_selected {
                if let Some(anchor_idx) = entries.iter().position(|e| &e.path == primary) {
                    let (lo, hi) = if anchor_idx <= clicked_idx {
                        (anchor_idx, clicked_idx)
                    } else {
                        (clicked_idx, anchor_idx)
                    };
                    if !ctrl {
                        self.selected.clear();
                    }
                    for e in &entries[lo..=hi] {
                        self.selected.insert(e.path.clone());
                    }
                    return;
                }
            }
        }

        if ctrl {
            if self.selected.contains(&entry.path) {
                self.selected.remove(&entry.path);
            } else {
                self.selected.insert(entry.path.clone());
            }
            self.primary_selected = Some(entry.path.clone());
        } else {
            self.selected.clear();
            self.selected.insert(entry.path.clone());
            self.primary_selected = Some(entry.path.clone());
        }
    }

    pub fn select_all(&mut self, entries: &[FileEntry]) {
        self.selected.clear();
        for e in entries {
            self.selected.insert(e.path.clone());
        }
        if let Some(first) = entries.first() {
            self.primary_selected = Some(first.path.clone());
        }
    }

    pub fn selected_paths_vec(&self) -> Vec<PathBuf> {
        if !self.selected.is_empty() {
            self.selected.iter().cloned().collect()
        } else if let Some(p) = &self.primary_selected {
            vec![p.clone()]
        } else {
            Vec::new()
        }
    }

    pub fn visible_entries(&self, config: &AppConfig) -> Vec<FileEntry> {
        if let Some(tag_id) = &self.active_tag_filter {
            let mut tagged: Vec<FileEntry> = config
                .file_tags
                .iter()
                .filter(|(_, t)| t.as_str() == tag_id.as_str())
                .filter_map(|(path, _)| entry_from_path(path))
                .collect();
            crate::fs_engine::sort_entries(&mut tagged, self.sort);
            return tagged;
        }
        let q = self.search_query.trim().to_lowercase();
        if q.is_empty() {
            return self.entries.clone();
        }
        if let Some(deep) = &self.deep_search_results {
            return deep.clone();
        }
        self.entries
            .iter()
            .filter(|e| e.name.to_lowercase().contains(&q))
            .cloned()
            .collect()
    }

    pub fn selected_entry(&self, config: &AppConfig) -> Option<FileEntry> {
        let target = self.primary_selected.as_ref()?;
        for col in &self.columns {
            if let Some(e) = col.entries.iter().find(|e| &e.path == target) {
                return Some(e.clone());
            }
        }
        if let Some(e) = self.entries.iter().find(|e| &e.path == target) {
            return Some(e.clone());
        }
        if let Some(deep) = &self.deep_search_results {
            if let Some(e) = deep.iter().find(|e| &e.path == target) {
                return Some(e.clone());
            }
        }
        if self.active_tag_filter.is_some() && config.file_tags.contains_key(target) {
            return entry_from_path(target);
        }
        None
    }

    pub fn active_folder_for_actions(&self) -> PathBuf {
        if self.view_mode == ViewMode::Columns {
            if let Some(last) = self.columns.last() {
                return last.dir.clone();
            }
        }
        self.current_dir.clone()
    }
}

#[derive(Debug, Clone)]
pub struct ClipboardState {
    pub paths: Vec<PathBuf>,
    pub is_cut: bool,
}

#[derive(Debug, Clone)]
pub enum ActiveDialog {
    None,
    NewFolder {
        parent: PathBuf,
        name: String,
    },
    Rename {
        target: PathBuf,
        name: String,
    },
    EditPath {
        input: String,
    },
    EditTags {
        new_name: String,
        new_rgb: [u8; 3],
        picking_color_for: Option<String>,
    },
    Settings,
    QuickLook {
        entry: FileEntry,
        zoom: f32,
    },
}

pub struct CopyJobState {
    pub rx: Receiver<CopyProgress>,
    pub latest: CopyProgress,
}

pub struct AetherApp {
    pub config: AppConfig,
    pub theme: ThemeMode,
    pub tabs: Vec<TabState>,
    pub active_tab: usize,
    pub layout: PaneLayout,
    pub panes: Vec<TabState>,
    pub active_pane: usize,
    pub split_h: f32,
    pub split_v_right: f32,
    pub split_v_left: f32,
    pub favorites: Vec<SidebarFavorite>,
    pub drives: Vec<DriveInfo>,
    pub show_hidden: bool,
    pub clipboard: Option<ClipboardState>,
    pub dragging_paths: Option<Vec<PathBuf>>,
    pub copy_job: Option<CopyJobState>,
    pub archive_rx: Option<Receiver<ArchiveJobResult>>,
    pub watcher: DirWatcher,
    pub dialog: ActiveDialog,
    pub toast: Option<(String, std::time::Instant, bool)>,
    pub preview: PreviewManager,
    pub smart_clean_open: bool,
    pub smart_clean: SmartCleanState,
    pub installed_open: bool,
    pub installed: InstalledState,
    pub disks_open: bool,
    pub disks: DisksState,
    pub recovery_open: bool,
    pub recovery: RecoveryState,
    pub focus_search: bool,
    pub hwnd: Option<isize>,
    pub is_maximized: bool,
    pub last_win_size_px: (i32, i32),
    pub last_max_state: bool,
}

impl AetherApp {
    pub fn new(hwnd: Option<isize>, config: AppConfig, initial_dir: Option<PathBuf>) -> Self {
        let home = dirs::home_dir().unwrap_or_else(|| PathBuf::from("C:\\"));
        let start_dir = initial_dir
            .filter(|p| p.exists() && p.is_dir())
            .unwrap_or_else(|| home.clone());
        let mut favorites = Vec::new();

        favorites.push(SidebarFavorite {
            label: "Início".into(),
            path: home.clone(),
            glyph: SidebarGlyph::Home,
        });
        if let Some(p) = dirs::desktop_dir() {
            favorites.push(SidebarFavorite {
                label: "Mesa".into(),
                path: p,
                glyph: SidebarGlyph::Desktop,
            });
        }
        if let Some(p) = dirs::document_dir() {
            favorites.push(SidebarFavorite {
                label: "Documentos".into(),
                path: p,
                glyph: SidebarGlyph::Documents,
            });
        }
        if let Some(p) = dirs::download_dir() {
            favorites.push(SidebarFavorite {
                label: "Downloads".into(),
                path: p,
                glyph: SidebarGlyph::Downloads,
            });
        }
        if let Some(p) = dirs::picture_dir() {
            favorites.push(SidebarFavorite {
                label: "Imagens".into(),
                path: p,
                glyph: SidebarGlyph::Pictures,
            });
        }
        if let Some(p) = dirs::audio_dir() {
            favorites.push(SidebarFavorite {
                label: "Músicas".into(),
                path: p,
                glyph: SidebarGlyph::Music,
            });
        }
        if let Some(p) = dirs::video_dir() {
            favorites.push(SidebarFavorite {
                label: "Vídeos".into(),
                path: p,
                glyph: SidebarGlyph::Videos,
            });
        }

        let drives = list_drives();
        let theme = config.theme_mode();
        let show_hidden = config.show_hidden;
        let default_view = config.view_mode();
        let mut initial_tab = TabState::new(start_dir, show_hidden, default_view);
        initial_tab.sort.folders_first = config.folders_first;
        initial_tab.reload(show_hidden);

        Self {
            config,
            theme,
            tabs: vec![initial_tab],
            active_tab: 0,
            layout: PaneLayout::Single,
            panes: Vec::new(),
            active_pane: 0,
            split_h: 0.54,
            split_v_right: 0.50,
            split_v_left: 0.50,
            favorites,
            drives,
            show_hidden,
            clipboard: None,
            dragging_paths: None,
            copy_job: None,
            archive_rx: None,
            watcher: DirWatcher::new(),
            dialog: ActiveDialog::None,
            toast: None,
            preview: PreviewManager::new(),
            smart_clean_open: false,
            smart_clean: SmartCleanState::new(),
            installed_open: false,
            installed: InstalledState::new(),
            disks_open: false,
            disks: DisksState::new(),
            recovery_open: false,
            recovery: RecoveryState::new(),
            focus_search: false,
            hwnd,
            is_maximized: false,
            last_win_size_px: (0, 0),
            last_max_state: false,
        }
    }

    pub fn lang(&self) -> crate::i18n::Lang {
        self.config.lang()
    }

    pub fn any_tool_open(&self) -> bool {
        self.smart_clean_open || self.installed_open || self.disks_open || self.recovery_open
    }

    pub fn close_all_tools(&mut self) {
        self.smart_clean_open = false;
        self.installed_open = false;
        self.disks_open = false;
        self.recovery_open = false;
    }

    pub fn current_tab(&self) -> &TabState {
        if self.layout != PaneLayout::Single && !self.panes.is_empty() {
            let idx = self.active_pane.min(self.panes.len() - 1);
            &self.panes[idx]
        } else {
            &self.tabs[self.active_tab]
        }
    }

    pub fn current_tab_mut(&mut self) -> &mut TabState {
        if self.layout != PaneLayout::Single && !self.panes.is_empty() {
            let idx = self.active_pane.min(self.panes.len() - 1);
            &mut self.panes[idx]
        } else {
            &mut self.tabs[self.active_tab]
        }
    }

    pub fn set_layout(&mut self, layout: PaneLayout) {
        if self.layout == layout {
            return;
        }
        let was_single = self.layout == PaneLayout::Single;
        self.layout = layout;
        if layout == PaneLayout::Single {
            return;
        }
        let needed = layout.pane_count();
        let home = dirs::home_dir().unwrap_or_else(|| PathBuf::from("C:\\"));
        let cur_dir = if was_single {
            self.tabs[self.active_tab].current_dir.clone()
        } else if let Some(p0) = self.panes.first() {
            p0.current_dir.clone()
        } else {
            home.clone()
        };

        let defaults = [
            (cur_dir.clone(), ViewMode::Grid),
            (
                dirs::document_dir().unwrap_or_else(|| home.clone()),
                ViewMode::List,
            ),
            (
                dirs::desktop_dir().unwrap_or_else(|| home.clone()),
                ViewMode::List,
            ),
            (
                dirs::download_dir().unwrap_or_else(|| home.clone()),
                ViewMode::List,
            ),
        ];

        if self.panes.is_empty() {
            for i in 0..needed {
                let (dir, vm) = defaults[i % defaults.len()].clone();
                self.panes.push(TabState::new(dir, self.show_hidden, vm));
            }
            self.active_pane = 0;
        } else {
            if was_single {
                // Keep Pane 0 synced to the folder the user was just browsing
                if self.panes[0].current_dir != cur_dir {
                    self.panes[0].navigate_to(cur_dir, self.show_hidden);
                }
            }
            while self.panes.len() < needed {
                let idx = self.panes.len();
                let (dir, vm) = defaults[idx % defaults.len()].clone();
                self.panes.push(TabState::new(dir, self.show_hidden, vm));
            }
            if self.active_pane >= needed {
                self.active_pane = 0;
            }
        }
    }

    pub fn cycle_active_pane(&mut self) {
        let count = self.layout.pane_count();
        if count > 1 && !self.panes.is_empty() {
            self.active_pane = (self.active_pane + 1) % count.min(self.panes.len());
        }
    }

    pub fn target_pane_idx(&self) -> Option<usize> {
        let count = self.layout.pane_count();
        if count <= 1 || self.panes.len() < count {
            return None;
        }
        Some((self.active_pane + 1) % count)
    }

    pub fn set_toast(&mut self, msg: impl Into<String>, is_error: bool) {
        self.toast = Some((msg.into(), std::time::Instant::now(), is_error));
    }

    pub fn apply_listing_prefs(&mut self) {
        let h = self.show_hidden;
        let ff = self.config.folders_first;
        for tab in &mut self.tabs {
            tab.sort.folders_first = ff;
            tab.reload(h);
        }
        for pane in &mut self.panes {
            pane.sort.folders_first = ff;
            pane.reload(h);
        }
    }

    pub fn add_tab(&mut self, dir: PathBuf) {
        let view = self.config.view_mode();
        let mut tab = TabState::new(dir, self.show_hidden, view);
        tab.sort.folders_first = self.config.folders_first;
        tab.reload(self.show_hidden);
        self.tabs.push(tab);
        self.active_tab = self.tabs.len() - 1;
    }

    pub fn close_tab(&mut self, idx: usize) {
        if self.tabs.len() <= 1 {
            return;
        }
        self.tabs.remove(idx);
        if self.active_tab >= self.tabs.len() {
            self.active_tab = self.tabs.len() - 1;
        }
    }

    pub fn open_quicklook(&mut self, entry: FileEntry, ctx: &egui::Context) {
        self.preview.request_quicklook(&entry.path, entry.kind, ctx);
        self.dialog = ActiveDialog::QuickLook { entry, zoom: 1.0 };
    }

    pub fn start_async_transfer(
        &mut self,
        sources: Vec<PathBuf>,
        dest_dir: PathBuf,
        is_move: bool,
        ctx: &egui::Context,
    ) {
        if sources.is_empty() {
            return;
        }
        let rx = spawn_paste_job(sources, dest_dir, is_move, ctx.clone());
        self.copy_job = Some(CopyJobState {
            rx,
            latest: CopyProgress {
                current_name: "Preparando...".into(),
                done_items: 0,
                total_items: 1,
                bytes_done: 0,
                bytes_total: 0,
                is_move,
                finished: false,
                error: None,
            },
        });
    }

    pub fn poll_copy_job(&mut self) {
        let mut finished_msg: Option<(String, bool)> = None;
        if let Some(job) = &mut self.copy_job {
            while let Ok(p) = job.rx.try_recv() {
                job.latest = p;
            }
            if job.latest.finished {
                if let Some(err) = &job.latest.error {
                    finished_msg = Some((err.clone(), true));
                } else {
                    let verb = if job.latest.is_move {
                        "movido(s)"
                    } else {
                        "copiado(s)"
                    };
                    finished_msg = Some((
                        format!("{} item(ns) {} com sucesso.", job.latest.done_items, verb),
                        false,
                    ));
                }
            }
        }
        if let Some((msg, is_err)) = finished_msg {
            self.copy_job = None;
            self.refresh_all();
            self.set_toast(msg, is_err);
        }
    }

    pub fn poll_archive_job(&mut self) {
        let mut done: Option<ArchiveJobResult> = None;
        if let Some(rx) = &self.archive_rx {
            if let Ok(res) = rx.try_recv() {
                done = Some(res);
            }
        }
        if let Some(res) = done {
            self.archive_rx = None;
            if !res.is_error {
                self.refresh_all();
            }
            self.set_toast(res.message, res.is_error);
        }
    }

    pub fn refresh_all(&mut self) {
        self.drives = list_drives();
        let hidden = self.show_hidden;
        if self.layout != PaneLayout::Single {
            let count = self.layout.pane_count().min(self.panes.len());
            for pane in &mut self.panes[..count] {
                pane.reload(hidden);
            }
        } else {
            self.current_tab_mut().reload(hidden);
        }
    }

    pub fn drive_for_path(&self, path: &Path) -> Option<&DriveInfo> {
        let p_str = path.to_string_lossy().to_uppercase();
        self.drives
            .iter()
            .find(|d| p_str.starts_with(&d.letter.to_uppercase()))
    }
}
