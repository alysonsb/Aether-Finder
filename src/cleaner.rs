use std::fs;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver};
use std::time::{Duration, SystemTime};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StorageGroup {
    UserFiles,
    AppsAndCaches,
    System,
}

impl StorageGroup {
    pub fn label_lang(self, lang: crate::i18n::Lang) -> &'static str {
        match (lang, self) {
            (crate::i18n::Lang::Pt, StorageGroup::UserFiles) => "Seus arquivos",
            (crate::i18n::Lang::Pt, StorageGroup::AppsAndCaches) => "Apps & Caches",
            (crate::i18n::Lang::Pt, StorageGroup::System) => "Sistema Windows",
            (crate::i18n::Lang::En, StorageGroup::UserFiles) => "Your files",
            (crate::i18n::Lang::En, StorageGroup::AppsAndCaches) => "Apps & Caches",
            (crate::i18n::Lang::En, StorageGroup::System) => "Windows System",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            StorageGroup::UserFiles => "Seus arquivos",
            StorageGroup::AppsAndCaches => "Apps & Caches",
            StorageGroup::System => "Sistema Windows",
        }
    }

    pub fn color(self) -> egui::Color32 {
        match self {
            StorageGroup::UserFiles => egui::Color32::from_rgb(134, 114, 255),
            StorageGroup::AppsAndCaches => egui::Color32::from_rgb(64, 156, 255),
            StorageGroup::System => egui::Color32::from_rgb(245, 166, 35),
        }
    }
}

#[derive(Debug, Clone)]
pub struct StorageUsageItem {
    pub name: String,
    pub path: PathBuf,
    pub size: u64,
    pub group: StorageGroup,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CleanCategoryKind {
    TempFiles,
    DevCaches,
    Installers,
    LargeFiles,
    OldDownloads,
}

impl CleanCategoryKind {
    pub fn title_lang(&self, lang: crate::i18n::Lang) -> &'static str {
        match (lang, self) {
            (crate::i18n::Lang::Pt, Self::TempFiles) => "Temporários do Windows",
            (crate::i18n::Lang::Pt, Self::DevCaches) => "Caches de Desenvolvimento",
            (crate::i18n::Lang::Pt, Self::Installers) => "Instaladores em Downloads",
            (crate::i18n::Lang::Pt, Self::LargeFiles) => "Arquivos Grandes (>100 MB)",
            (crate::i18n::Lang::Pt, Self::OldDownloads) => "Downloads Antigos (>30d)",
            (crate::i18n::Lang::En, Self::TempFiles) => "Windows Temp Files",
            (crate::i18n::Lang::En, Self::DevCaches) => "Developer Caches",
            (crate::i18n::Lang::En, Self::Installers) => "Downloads Installers",
            (crate::i18n::Lang::En, Self::LargeFiles) => "Large Files (>100 MB)",
            (crate::i18n::Lang::En, Self::OldDownloads) => "Old Downloads (>30d)",
        }
    }

    pub fn title(&self) -> &'static str {
        match self {
            Self::TempFiles => "Temporários do Windows",
            Self::DevCaches => "Caches de Desenvolvimento",
            Self::Installers => "Instaladores em Downloads",
            Self::LargeFiles => "Arquivos Grandes (>100 MB)",
            Self::OldDownloads => "Downloads Antigos (>30d)",
        }
    }

    pub fn subtitle(&self) -> &'static str {
        match self {
            Self::TempFiles => "Pasta %TEMP% e arquivos temporários",
            Self::DevCaches => "npm, pip, Cargo e caches de build",
            Self::Installers => "Arquivos .exe, .msi e .iso já baixados",
            Self::LargeFiles => "Itens grandes em Downloads e Documentos",
            Self::OldDownloads => "Arquivos parados há mais de 30 dias",
        }
    }

    pub fn is_safe(&self) -> bool {
        matches!(self, Self::TempFiles | Self::DevCaches | Self::Installers)
    }
}

#[derive(Debug, Clone)]
pub struct CleanItem {
    pub name: String,
    pub path: PathBuf,
    pub size: u64,
    pub is_dir: bool,
    pub selected: bool,
}

#[derive(Debug, Clone)]
pub struct CleanCategory {
    pub kind: CleanCategoryKind,
    pub total_bytes: u64,
    pub items: Vec<CleanItem>,
}

#[derive(Debug, Clone)]
pub struct SmartCleanReport {
    pub categories: Vec<CleanCategory>,
    pub reclaimable_safe_bytes: u64,
    pub reclaimable_call_bytes: u64,
    pub user_files_bytes: u64,
}

#[derive(Debug, Clone)]
pub struct CleanJobOutcome {
    pub removed_count: usize,
    pub removed_bytes: u64,
    pub skipped_in_use: usize,
}

pub struct SmartCleanState {
    pub scanning: bool,
    pub cleaning: bool,
    pub rx: Option<Receiver<SmartCleanReport>>,
    pub clean_rx: Option<Receiver<CleanJobOutcome>>,
    pub report: Option<SmartCleanReport>,
    pub selected_cats: std::collections::HashSet<CleanCategoryKind>,
    pub breakdown_expanded: bool,
    pub breakdown_scanning: bool,
    pub breakdown_filter: Option<StorageGroup>,
    pub breakdown_items: Option<Vec<StorageUsageItem>>,
    pub breakdown_rx: Option<Receiver<Vec<StorageUsageItem>>>,
}

impl SmartCleanState {
    pub fn new() -> Self {
        Self {
            scanning: false,
            cleaning: false,
            rx: None,
            clean_rx: None,
            report: None,
            selected_cats: std::collections::HashSet::new(),
            breakdown_expanded: false,
            breakdown_scanning: false,
            breakdown_filter: None,
            breakdown_items: None,
            breakdown_rx: None,
        }
    }

    pub fn start_breakdown_scan(&mut self, ctx: &egui::Context) {
        if self.breakdown_scanning {
            return;
        }
        self.breakdown_scanning = true;
        let (tx, rx) = mpsc::channel();
        self.breakdown_rx = Some(rx);
        let ctx_clone = ctx.clone();

        std::thread::spawn(move || {
            let items = run_storage_breakdown_scan();
            let _ = tx.send(items);
            ctx_clone.request_repaint();
        });
    }

    pub fn start_scan(&mut self, ctx: &egui::Context) {
        self.scanning = true;
        self.selected_cats.clear();
        let (tx, rx) = mpsc::channel();
        self.rx = Some(rx);
        let ctx_clone = ctx.clone();

        std::thread::spawn(move || {
            let report = run_windows_smart_scan();
            let _ = tx.send(report);
            ctx_clone.request_repaint();
        });
    }

    /// Moves items to the Windows Recycle Bin in a background thread, skipping locked/in-use files gracefully.
    pub fn start_clean_job(&mut self, items: Vec<(PathBuf, u64)>, ctx: &egui::Context) {
        if items.is_empty() || self.cleaning {
            return;
        }
        self.cleaning = true;
        self.selected_cats.clear();
        let (tx, rx) = mpsc::channel();
        self.clean_rx = Some(rx);
        let ctx_clone = ctx.clone();

        std::thread::spawn(move || {
            let mut removed_count = 0usize;
            let mut removed_bytes = 0u64;
            let mut skipped_in_use = 0usize;

            for (path, size) in items {
                if !path.exists() {
                    continue;
                }
                match trash::delete(&path) {
                    Ok(()) => {
                        removed_count += 1;
                        removed_bytes = removed_bytes.saturating_add(size);
                    }
                    Err(_) => {
                        // Locked or currently in use by Windows / another process — skip safely!
                        skipped_in_use += 1;
                    }
                }
            }

            let _ = tx.send(CleanJobOutcome {
                removed_count,
                removed_bytes,
                skipped_in_use,
            });
            ctx_clone.request_repaint();
        });
    }

    pub fn poll(&mut self) -> Option<CleanJobOutcome> {
        if let Some(rx) = &self.rx {
            if let Ok(report) = rx.try_recv() {
                self.report = Some(report);
                self.scanning = false;
                self.rx = None;
            }
        }
        if let Some(rx) = &self.breakdown_rx {
            if let Ok(items) = rx.try_recv() {
                self.breakdown_items = Some(items);
                self.breakdown_scanning = false;
                self.breakdown_rx = None;
            }
        }
        if let Some(rx) = &self.clean_rx {
            if let Ok(outcome) = rx.try_recv() {
                self.cleaning = false;
                self.clean_rx = None;
                return Some(outcome);
            }
        }
        None
    }
}

fn dir_size_capped(path: &Path, depth: usize, max_depth: usize, max_files: &mut usize) -> u64 {
    if *max_files == 0 || depth > max_depth {
        return 0;
    }
    if path.is_file() {
        *max_files = max_files.saturating_sub(1);
        return fs::metadata(path).map(|m| m.len()).unwrap_or(0);
    }
    let mut sum = 0u64;
    if let Ok(read) = fs::read_dir(path) {
        for item in read.flatten() {
            if *max_files == 0 {
                break;
            }
            let p = item.path();
            if let Ok(meta) = item.metadata() {
                if meta.is_dir() {
                    sum = sum.saturating_add(dir_size_capped(&p, depth + 1, max_depth, max_files));
                } else {
                    *max_files = max_files.saturating_sub(1);
                    sum = sum.saturating_add(meta.len());
                }
            }
        }
    }
    sum
}

fn run_windows_smart_scan() -> SmartCleanReport {
    let mut temp_items = Vec::new();
    let mut dev_items = Vec::new();
    let mut installer_items = Vec::new();
    let mut large_items = Vec::new();
    let mut old_dl_items = Vec::new();

    // 1. Windows %TEMP%
    let temp_dir = std::env::temp_dir();
    if let Ok(read) = fs::read_dir(&temp_dir) {
        let mut budget = 1500usize;
        for entry in read.flatten().take(120) {
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().to_string();
            let is_dir = path.is_dir();
            let size = dir_size_capped(&path, 0, 2, &mut budget);
            if size > 1024 {
                temp_items.push(CleanItem {
                    name,
                    path,
                    size,
                    is_dir,
                    selected: true,
                });
            }
        }
    }

    // 2. Developer Caches (npm, pip, Cargo, Gradle, NuGet)
    let mut dev_candidates: Vec<(&str, PathBuf)> = Vec::new();
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        let l = PathBuf::from(&local);
        dev_candidates.push(("npm-cache", l.join("npm-cache")));
        dev_candidates.push(("pip Cache", l.join("pip\\Cache")));
        dev_candidates.push(("NuGet Cache", l.join("NuGet\\v3-cache")));
        dev_candidates.push(("pnpm Store", l.join("pnpm\\store")));
    }
    if let Some(home) = dirs::home_dir() {
        dev_candidates.push(("Cargo Registry Cache", home.join(".cargo\\registry\\cache")));
        dev_candidates.push(("Gradle Caches", home.join(".gradle\\caches")));
    }
    for (label, path) in dev_candidates {
        if path.exists() {
            let mut budget = 2500usize;
            let size = dir_size_capped(&path, 0, 4, &mut budget);
            if size > 1024 * 1024 {
                dev_items.push(CleanItem {
                    name: label.to_string(),
                    path,
                    size,
                    is_dir: true,
                    selected: true,
                });
            }
        }
    }

    // 3, 4, 5. Downloads & Documents scan (Installers, Large Files > 100 MB, Old Downloads > 30 days)
    let now = SystemTime::now();
    let thirty_days = Duration::from_secs(30 * 24 * 3600);
    let mut user_files_bytes = 0u64;

    if let Some(dl_dir) = dirs::download_dir() {
        if let Ok(read) = fs::read_dir(&dl_dir) {
            for entry in read.flatten().take(400) {
                let path = entry.path();
                let Ok(meta) = entry.metadata() else {
                    continue;
                };
                if meta.is_dir() {
                    continue;
                }
                let size = meta.len();
                user_files_bytes = user_files_bytes.saturating_add(size);
                let name = entry.file_name().to_string_lossy().to_string();
                let ext = path
                    .extension()
                    .and_then(|e| e.to_str())
                    .map(|e| e.to_ascii_lowercase())
                    .unwrap_or_default();

                if matches!(ext.as_str(), "exe" | "msi" | "iso" | "msix") {
                    installer_items.push(CleanItem {
                        name: name.clone(),
                        path: path.clone(),
                        size,
                        is_dir: false,
                        selected: true,
                    });
                }

                if size >= 100 * 1024 * 1024 {
                    large_items.push(CleanItem {
                        name: name.clone(),
                        path: path.clone(),
                        size,
                        is_dir: false,
                        selected: false,
                    });
                }

                if let Ok(modified) = meta.modified() {
                    if let Ok(age) = now.duration_since(modified) {
                        if age >= thirty_days && size >= 512 * 1024 {
                            old_dl_items.push(CleanItem {
                                name,
                                path,
                                size,
                                is_dir: false,
                                selected: false,
                            });
                        }
                    }
                }
            }
        }
    }

    // Also measure Documents / Desktop / Pictures / Videos lightly for the storage bar breakdown
    for opt_dir in [
        dirs::document_dir(),
        dirs::desktop_dir(),
        dirs::picture_dir(),
        dirs::video_dir(),
    ] {
        if let Some(d) = opt_dir {
            let mut budget = 600usize;
            user_files_bytes =
                user_files_bytes.saturating_add(dir_size_capped(&d, 0, 2, &mut budget));
        }
    }

    let make_cat = |kind: CleanCategoryKind, mut items: Vec<CleanItem>| {
        items.sort_by(|a, b| b.size.cmp(&a.size));
        let total_bytes: u64 = items.iter().map(|i| i.size).sum();
        CleanCategory {
            kind,
            total_bytes,
            items,
        }
    };

    let categories = vec![
        make_cat(CleanCategoryKind::TempFiles, temp_items),
        make_cat(CleanCategoryKind::DevCaches, dev_items),
        make_cat(CleanCategoryKind::Installers, installer_items),
        make_cat(CleanCategoryKind::LargeFiles, large_items),
        make_cat(CleanCategoryKind::OldDownloads, old_dl_items),
    ];

    let reclaimable_safe_bytes: u64 = categories
        .iter()
        .filter(|c| c.kind.is_safe())
        .map(|c| c.total_bytes)
        .sum();
    let reclaimable_call_bytes: u64 = categories
        .iter()
        .filter(|c| !c.kind.is_safe())
        .map(|c| c.total_bytes)
        .sum();

    SmartCleanReport {
        categories,
        reclaimable_safe_bytes,
        reclaimable_call_bytes,
        user_files_bytes,
    }
}

fn run_storage_breakdown_scan() -> Vec<StorageUsageItem> {
    let mut items: Vec<StorageUsageItem> = Vec::new();
    let mut seen = std::collections::HashSet::<PathBuf>::new();

    let mut push_dir = |name: String, path: PathBuf, group: StorageGroup, max_depth: usize| {
        if !path.is_dir() || !seen.insert(path.clone()) {
            return;
        }
        let sz = bounded_dir_size(&path, max_depth, 8000);
        if sz >= 1_048_576 {
            // >= 1 MB
            items.push(StorageUsageItem {
                name,
                path,
                size: sz,
                group,
            });
        }
    };

    // 1. User files (Desktop, Documents, Downloads, Pictures, Videos, Music + top Home subfolders)
    let named_user_dirs = [
        ("Área de Trabalho", dirs::desktop_dir()),
        ("Documentos", dirs::document_dir()),
        ("Downloads", dirs::download_dir()),
        ("Imagens", dirs::picture_dir()),
        ("Vídeos", dirs::video_dir()),
        ("Músicas", dirs::audio_dir()),
    ];
    for (lbl, opt) in named_user_dirs {
        if let Some(p) = opt {
            push_dir(lbl.to_string(), p, StorageGroup::UserFiles, 4);
        }
    }
    if let Some(home) = dirs::home_dir() {
        if let Ok(rd) = fs::read_dir(&home) {
            for e in rd.flatten() {
                let p = e.path();
                if !p.is_dir() {
                    continue;
                }
                let fname = e.file_name().to_string_lossy().to_string();
                let low = fname.to_lowercase();
                if low == "appdata" {
                    continue;
                }
                let grp = if fname.starts_with('.') {
                    StorageGroup::AppsAndCaches
                } else {
                    StorageGroup::UserFiles
                };
                push_dir(fname, p, grp, 3);
            }
        }
    }

    // 2. Apps & Caches (Program Files, Program Files (x86), LocalAppData, Roaming AppData)
    let app_roots: Vec<PathBuf> = [
        Some(PathBuf::from(r"C:\Program Files")),
        Some(PathBuf::from(r"C:\Program Files (x86)")),
        dirs::data_local_dir(),
        dirs::config_dir(),
    ]
    .into_iter()
    .flatten()
    .collect();

    for root in app_roots {
        let Ok(rd) = fs::read_dir(&root) else {
            continue;
        };
        let parent_tag = root
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("Apps");
        for e in rd.flatten() {
            let p = e.path();
            if !p.is_dir() {
                continue;
            }
            let fname = e.file_name().to_string_lossy().to_string();
            let display = format!("{} ({})", fname, parent_tag);
            push_dir(display, p, StorageGroup::AppsAndCaches, 3);
        }
    }

    // 3. Windows System folders
    let sys_dirs = [
        ("Windows Temp", PathBuf::from(r"C:\Windows\Temp")),
        (
            "Windows Update Cache",
            PathBuf::from(r"C:\Windows\SoftwareDistribution"),
        ),
        ("Windows Installer", PathBuf::from(r"C:\Windows\Installer")),
        ("ProgramData", PathBuf::from(r"C:\ProgramData")),
        ("Windows WinSxS", PathBuf::from(r"C:\Windows\WinSxS")),
        ("Windows System32", PathBuf::from(r"C:\Windows\System32")),
    ];
    for (lbl, p) in sys_dirs {
        push_dir(lbl.to_string(), p, StorageGroup::System, 3);
    }

    items.sort_by(|a, b| b.size.cmp(&a.size));
    items
}

fn bounded_dir_size(root: &Path, max_depth: usize, max_entries: usize) -> u64 {
    let mut total = 0u64;
    let mut visited = 0usize;
    let mut stack = vec![(root.to_path_buf(), 0usize)];
    while let Some((dir, depth)) = stack.pop() {
        let Ok(rd) = fs::read_dir(&dir) else {
            continue;
        };
        for entry in rd.flatten() {
            visited += 1;
            if visited > max_entries {
                return total;
            }
            let Ok(meta) = entry.metadata() else {
                continue;
            };
            if meta.is_file() {
                total = total.saturating_add(meta.len());
            } else if meta.is_dir() && depth < max_depth {
                stack.push((entry.path(), depth + 1));
            }
        }
    }
    total
}
