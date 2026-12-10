use egui::Color32;
use serde::Deserialize;
use std::collections::HashSet;
use std::fs;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::mpsc::{self, Receiver};
use std::thread;

const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PackageSource {
    Windows,
    WinGet,
    Npm,
    Pip,
    Cargo,
}

impl PackageSource {
    pub const ALL: [PackageSource; 5] = [
        PackageSource::Windows,
        PackageSource::WinGet,
        PackageSource::Npm,
        PackageSource::Pip,
        PackageSource::Cargo,
    ];

    pub fn label(self) -> &'static str {
        match self {
            PackageSource::Windows => "Windows",
            PackageSource::WinGet => "WinGet",
            PackageSource::Npm => "npm",
            PackageSource::Pip => "pip",
            PackageSource::Cargo => "Cargo",
        }
    }

    pub fn color(self) -> Color32 {
        match self {
            PackageSource::Windows => Color32::from_rgb(245, 166, 35), // Amber/Gold
            PackageSource::WinGet => Color32::from_rgb(64, 156, 255),  // Blue
            PackageSource::Npm => Color32::from_rgb(235, 77, 75),      // Red
            PackageSource::Pip => Color32::from_rgb(56, 189, 248),     // Cyan
            PackageSource::Cargo => Color32::from_rgb(214, 114, 58),   // Rust Orange
        }
    }
}

#[derive(Debug, Clone)]
pub struct InstalledItem {
    pub name: String,
    pub version: String,
    pub summary: String,
    pub source: PackageSource,
    pub install_dir: Option<PathBuf>,
    pub uninstall_cmd: Option<String>,
    pub size_bytes: u64,
    pub installed_date: String,
    pub installed_sort_key: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InstalledSort {
    SizeDesc,
    SizeAsc,
    DateDesc,
    DateAsc,
    NameAsc,
    NameDesc,
}

#[derive(Debug, Clone)]
pub struct InstalledReport {
    pub items: Vec<InstalledItem>,
    pub total_bytes: u64,
    pub by_source: Vec<(PackageSource, usize, u64)>,
}

pub struct InstalledState {
    pub scanning: bool,
    pub report: Option<InstalledReport>,
    pub rx: Option<Receiver<InstalledReport>>,
    pub source_filter: Option<PackageSource>,
    pub sort: InstalledSort,
    pub search_query: String,
}

impl InstalledState {
    pub fn new() -> Self {
        Self {
            scanning: false,
            report: None,
            rx: None,
            source_filter: None,
            sort: InstalledSort::SizeDesc,
            search_query: String::new(),
        }
    }

    pub fn start_scan(&mut self, ctx: &egui::Context) {
        if self.scanning {
            return;
        }
        self.scanning = true;
        let (tx, rx) = mpsc::channel();
        self.rx = Some(rx);
        let ctx_clone = ctx.clone();

        thread::spawn(move || {
            let report = run_installed_scan();
            let _ = tx.send(report);
            ctx_clone.request_repaint();
        });
    }

    pub fn poll(&mut self) {
        if let Some(rx) = &self.rx {
            if let Ok(report) = rx.try_recv() {
                self.report = Some(report);
                self.scanning = false;
                self.rx = None;
            }
        }
    }
}

fn run_installed_scan() -> InstalledReport {
    let mut items: Vec<InstalledItem> = Vec::new();
    let mut seen_names: HashSet<(PackageSource, String)> = HashSet::new();

    // 1. Windows Registry Installed Apps (HKLM + WOW6432Node + HKCU)
    for item in scan_windows_registry_apps() {
        let key = (item.source, item.name.to_lowercase());
        if seen_names.insert(key) {
            items.push(item);
        }
    }

    // 2. WinGet Packages (%LOCALAPPDATA%\Microsoft\WinGet\Packages)
    for item in scan_winget_packages() {
        let key = (item.source, item.name.to_lowercase());
        if seen_names.insert(key) {
            items.push(item);
        }
    }

    // 3. npm Global Packages (%APPDATA%\npm\node_modules)
    for item in scan_npm_global() {
        let key = (item.source, item.name.to_lowercase());
        if seen_names.insert(key) {
            items.push(item);
        }
    }

    // 4. Cargo Installed Binaries (%USERPROFILE%\.cargo\bin)
    for item in scan_cargo_bins() {
        let key = (item.source, item.name.to_lowercase());
        if seen_names.insert(key) {
            items.push(item);
        }
    }

    // 5. Python pip Packages (site-packages\*.dist-info)
    for item in scan_pip_packages() {
        let key = (item.source, item.name.to_lowercase());
        if seen_names.insert(key) {
            items.push(item);
        }
    }

    // Sort descending by size, then alphabetically
    items.sort_by(|a, b| {
        b.size_bytes
            .cmp(&a.size_bytes)
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });

    let total_bytes: u64 = items.iter().map(|i| i.size_bytes).sum();
    let mut by_source = Vec::new();
    for src in PackageSource::ALL {
        let mut cnt = 0usize;
        let mut bytes = 0u64;
        for it in &items {
            if it.source == src {
                cnt += 1;
                bytes = bytes.saturating_add(it.size_bytes);
            }
        }
        if cnt > 0 {
            by_source.push((src, cnt, bytes));
        }
    }
    by_source.sort_by(|a, b| b.2.cmp(&a.2));

    InstalledReport {
        items,
        total_bytes,
        by_source,
    }
}

#[derive(Debug, Deserialize)]
struct RegAppRaw {
    #[serde(rename = "DisplayName")]
    display_name: Option<String>,
    #[serde(rename = "DisplayVersion")]
    display_version: Option<String>,
    #[serde(rename = "Publisher")]
    publisher: Option<String>,
    #[serde(rename = "InstallLocation")]
    install_location: Option<String>,
    #[serde(rename = "DisplayIcon")]
    display_icon: Option<String>,
    #[serde(rename = "UninstallString")]
    uninstall_string: Option<String>,
    #[serde(rename = "InstallDate")]
    install_date: Option<String>,
    #[serde(rename = "EstimatedSize")]
    estimated_size: Option<u64>,
}

fn scan_windows_registry_apps() -> Vec<InstalledItem> {
    let ps_script = r#"
[Console]::OutputEncoding = [System.Text.Encoding]::UTF8
$paths = @(
  'HKLM:\Software\Microsoft\Windows\CurrentVersion\Uninstall\*',
  'HKLM:\Software\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall\*',
  'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\*'
)
$apps = Get-ItemProperty $paths -ErrorAction SilentlyContinue |
  Where-Object { $_.DisplayName -and (-not $_.SystemComponent) -and (-not $_.ParentKeyName) } |
  Select-Object DisplayName, DisplayVersion, Publisher, InstallLocation, DisplayIcon, UninstallString, InstallDate, EstimatedSize
if ($apps) { $apps | ConvertTo-Json -Compress -Depth 2 } else { '[]' }
"#;

    let output = Command::new("powershell.exe")
        .args(["-NoProfile", "-NonInteractive", "-Command", ps_script])
        .creation_flags(CREATE_NO_WINDOW)
        .output();

    let Ok(out) = output else {
        return Vec::new();
    };
    let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if stdout.is_empty() {
        return Vec::new();
    }

    let raw_list: Vec<RegAppRaw> = if stdout.starts_with('[') {
        serde_json::from_str(&stdout).unwrap_or_default()
    } else if stdout.starts_with('{') {
        serde_json::from_str::<RegAppRaw>(&stdout)
            .map(|x| vec![x])
            .unwrap_or_default()
    } else {
        Vec::new()
    };

    let mut result = Vec::new();
    for raw in raw_list {
        let Some(name) = raw.display_name.map(|s| s.trim().to_string()) else {
            continue;
        };
        if name.is_empty() {
            continue;
        }
        let version = raw
            .display_version
            .map(|s| s.trim().to_string())
            .unwrap_or_default();
        let publisher = raw
            .publisher
            .map(|s| s.trim().to_string())
            .unwrap_or_default();

        let install_dir = resolve_install_dir(
            raw.install_location.as_deref(),
            raw.display_icon.as_deref(),
            raw.uninstall_string.as_deref(),
        );

        // EstimatedSize in Windows Registry is in KB
        let mut size_bytes = raw.estimated_size.unwrap_or(0).saturating_mul(1024);
        if size_bytes == 0 {
            if let Some(dir) = &install_dir {
                if is_safe_app_dir(dir) {
                    size_bytes = dir_size_bounded(dir, 3, 2500);
                }
            }
        }

        let (installed_date, installed_sort_key) =
            format_reg_date(raw.install_date.as_deref(), install_dir.as_deref());

        result.push(InstalledItem {
            name,
            version,
            summary: publisher,
            source: PackageSource::Windows,
            install_dir,
            uninstall_cmd: raw.uninstall_string.filter(|s| !s.trim().is_empty()),
            size_bytes,
            installed_date,
            installed_sort_key,
        });
    }
    result
}

fn resolve_install_dir(
    loc: Option<&str>,
    icon: Option<&str>,
    uninstall: Option<&str>,
) -> Option<PathBuf> {
    if let Some(l) = loc {
        let cleaned = l.trim().trim_matches('"').trim_end_matches('\\');
        if !cleaned.is_empty() {
            let pb = PathBuf::from(cleaned);
            if pb.is_dir() {
                return Some(pb);
            }
        }
    }
    for candidate in [icon, uninstall].into_iter().flatten() {
        if let Some(dir) = extract_dir_from_exe_str(candidate) {
            if is_safe_app_dir(&dir) {
                return Some(dir);
            }
        }
    }
    None
}

fn extract_dir_from_exe_str(raw: &str) -> Option<PathBuf> {
    let s = raw.trim();
    if s.is_empty() {
        return None;
    }
    let exe_part = if let Some(rest) = s.strip_prefix('"') {
        rest.split('"').next().unwrap_or("")
    } else if let Some(idx) = s.to_lowercase().find(".exe") {
        &s[..idx + 4]
    } else {
        s.split(',').next().unwrap_or("")
    };
    let cleaned = exe_part.trim().trim_matches('"');
    if cleaned.is_empty() {
        return None;
    }
    let p = Path::new(cleaned);
    let dir = if p.is_dir() {
        p.to_path_buf()
    } else {
        p.parent()?.to_path_buf()
    };
    if dir.is_dir() {
        Some(dir)
    } else {
        None
    }
}

fn is_safe_app_dir(dir: &Path) -> bool {
    let s = dir.to_string_lossy().to_lowercase();
    let trimmed = s.trim_end_matches('\\');
    if trimmed.len() <= 3 {
        return false;
    }
    !matches!(
        trimmed,
        "c:\\windows"
            | "c:\\windows\\system32"
            | "c:\\windows\\syswow64"
            | "c:\\program files"
            | "c:\\program files (x86)"
            | "c:\\programdata"
            | "c:\\users"
    )
}

fn format_reg_date(raw: Option<&str>, fallback_dir: Option<&Path>) -> (String, i64) {
    if let Some(d) = raw {
        let d = d.trim();
        if d.len() == 8 && d.chars().all(|c| c.is_ascii_digit()) {
            let y = &d[0..4];
            let m = &d[4..6];
            let day = &d[6..8];
            let key = d.parse::<i64>().unwrap_or(0);
            return (format!("{}/{}/{}", day, m, y), key);
        }
    }
    if let Some(p) = fallback_dir {
        if let Ok(meta) = fs::metadata(p) {
            if let Ok(mod_t) = meta.modified() {
                let dt: chrono::DateTime<chrono::Local> = mod_t.into();
                let key = dt.format("%Y%m%d").to_string().parse::<i64>().unwrap_or(0);
                return (dt.format("%d/%m/%Y").to_string(), key);
            }
        }
    }
    ("--".to_string(), 0)
}

fn scan_winget_packages() -> Vec<InstalledItem> {
    let mut out = Vec::new();
    let Some(local) = dirs::data_local_dir() else {
        return out;
    };
    let pkg_root = local.join("Microsoft").join("WinGet").join("Packages");
    let Ok(rd) = fs::read_dir(&pkg_root) else {
        return out;
    };
    for entry in rd.flatten() {
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        let folder_name = entry.file_name().to_string_lossy().to_string();
        let display = folder_name
            .split('_')
            .next()
            .unwrap_or(&folder_name)
            .to_string();
        let size = dir_size_bounded(&path, 4, 4000);
        let (date, sort_key) = format_reg_date(None, Some(&path));
        out.push(InstalledItem {
            name: display,
            version: String::new(),
            summary: "Pacote WinGet".into(),
            source: PackageSource::WinGet,
            install_dir: Some(path),
            uninstall_cmd: None,
            size_bytes: size,
            installed_date: date,
            installed_sort_key: sort_key,
        });
    }
    out
}

fn scan_npm_global() -> Vec<InstalledItem> {
    let mut out = Vec::new();
    let Some(roaming) = dirs::config_dir() else {
        return out;
    };
    let nm = roaming.join("npm").join("node_modules");
    let Ok(rd) = fs::read_dir(&nm) else {
        return out;
    };
    for entry in rd.flatten() {
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        let fname = entry.file_name().to_string_lossy().to_string();
        if fname.starts_with('.') {
            continue;
        }
        if fname.starts_with('@') {
            if let Ok(sub_rd) = fs::read_dir(&path) {
                for sub in sub_rd.flatten() {
                    let sp = sub.path();
                    if sp.is_dir() {
                        if let Some(it) = read_npm_pkg(&sp) {
                            out.push(it);
                        }
                    }
                }
            }
        } else if let Some(it) = read_npm_pkg(&path) {
            out.push(it);
        }
    }
    out
}

#[derive(Debug, Deserialize)]
struct PackageJsonRaw {
    name: Option<String>,
    version: Option<String>,
    description: Option<String>,
}

fn read_npm_pkg(dir: &Path) -> Option<InstalledItem> {
    let pj = dir.join("package.json");
    let text = fs::read_to_string(&pj).ok()?;
    let raw: PackageJsonRaw = serde_json::from_str(&text).ok()?;
    let name = raw
        .name
        .unwrap_or_else(|| dir.file_name().unwrap_or_default().to_string_lossy().to_string());
    let size = dir_size_bounded(dir, 4, 3000);
    let (date, sort_key) = format_reg_date(None, Some(dir));
    Some(InstalledItem {
        name,
        version: raw.version.unwrap_or_default(),
        summary: raw.description.unwrap_or_else(|| "Pacote global npm".into()),
        source: PackageSource::Npm,
        install_dir: Some(dir.to_path_buf()),
        uninstall_cmd: None,
        size_bytes: size,
        installed_date: date,
        installed_sort_key: sort_key,
    })
}

fn scan_cargo_bins() -> Vec<InstalledItem> {
    let mut out = Vec::new();
    let Some(home) = dirs::home_dir() else {
        return out;
    };
    let bin_dir = home.join(".cargo").join("bin");
    let Ok(rd) = fs::read_dir(&bin_dir) else {
        return out;
    };
    for entry in rd.flatten() {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_lowercase();
        if ext != "exe" {
            continue;
        }
        let name = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_string();
        if name.is_empty() {
            continue;
        }
        let size = fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
        let (date, sort_key) = format_reg_date(None, Some(&path));
        out.push(InstalledItem {
            name,
            version: String::new(),
            summary: "Binário Cargo / Rust".into(),
            source: PackageSource::Cargo,
            install_dir: Some(bin_dir.clone()),
            uninstall_cmd: None,
            size_bytes: size,
            installed_date: date,
            installed_sort_key: sort_key,
        });
    }
    out
}

fn scan_pip_packages() -> Vec<InstalledItem> {
    let mut out = Vec::new();
    let mut site_dirs: Vec<PathBuf> = Vec::new();

    if let Some(local) = dirs::data_local_dir() {
        let py_base = local.join("Programs").join("Python");
        if let Ok(rd) = fs::read_dir(&py_base) {
            for e in rd.flatten() {
                let sp = e.path().join("Lib").join("site-packages");
                if sp.is_dir() {
                    site_dirs.push(sp);
                }
            }
        }
    }
    if let Some(roaming) = dirs::config_dir() {
        let py_base = roaming.join("Python");
        if let Ok(rd) = fs::read_dir(&py_base) {
            for e in rd.flatten() {
                let sp = e.path().join("site-packages");
                if sp.is_dir() {
                    site_dirs.push(sp);
                }
            }
        }
    }

    for sp in site_dirs {
        let Ok(rd) = fs::read_dir(&sp) else {
            continue;
        };
        for entry in rd.flatten() {
            let path = entry.path();
            if !path.is_dir() {
                continue;
            }
            let fname = entry.file_name().to_string_lossy().to_string();
            if !fname.ends_with(".dist-info") {
                continue;
            }
            let meta_file = path.join("METADATA");
            let Ok(content) = fs::read_to_string(&meta_file) else {
                continue;
            };
            let mut name = String::new();
            let mut version = String::new();
            let mut summary = String::new();
            for line in content.lines().take(25) {
                if let Some(v) = line.strip_prefix("Name: ") {
                    name = v.trim().to_string();
                } else if let Some(v) = line.strip_prefix("Version: ") {
                    version = v.trim().to_string();
                } else if let Some(v) = line.strip_prefix("Summary: ") {
                    summary = v.trim().to_string();
                }
            }
            if name.is_empty() {
                continue;
            }
            let pkg_folder_name = name.replace('-', "_").to_lowercase();
            let candidate_pkg = sp.join(&pkg_folder_name);
            let pkg_dir = if candidate_pkg.is_dir() {
                candidate_pkg
            } else {
                let alt = sp.join(name.to_lowercase());
                if alt.is_dir() { alt } else { path.clone() }
            };
            let size = dir_size_bounded(&pkg_dir, 3, 1500);
            let (date, sort_key) = format_reg_date(None, Some(&path));
            out.push(InstalledItem {
                name,
                version,
                summary: if summary.is_empty() {
                    "Pacote Python (pip)".into()
                } else {
                    summary
                },
                source: PackageSource::Pip,
                install_dir: Some(pkg_dir),
                uninstall_cmd: None,
                size_bytes: size,
                installed_date: date,
                installed_sort_key: sort_key,
            });
        }
    }
    out
}

fn dir_size_bounded(root: &Path, max_depth: usize, max_entries: usize) -> u64 {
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

pub fn launch_uninstaller(cmd: &str) -> Result<(), String> {
    Command::new("cmd.exe")
        .args(["/C", "start", "", cmd])
        .creation_flags(CREATE_NO_WINDOW)
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("Não foi possível abrir o desinstalador: {}", e))
}
