use chrono::{DateTime, Local, TimeZone, Utc};
use std::collections::HashSet;
use std::fs;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::mpsc::{self, Receiver};
use std::thread;

const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[derive(Debug, Clone)]
pub struct DeletedItem {
    pub id: PathBuf,              // path to $R... data file/folder
    pub meta_path: PathBuf,       // path to $I... metadata file
    pub name: String,
    pub original_path: PathBuf,
    pub size_bytes: u64,
    pub deleted_date: String,
    pub deleted_ts: i64,
    pub is_dir: bool,
}

#[derive(Debug, Clone)]
pub struct RecoveryReport {
    pub items: Vec<DeletedItem>,
    pub total_bytes: u64,
    pub has_winfr: bool,
}

#[derive(Debug, Clone)]
pub struct RestoreJobResult {
    pub restored: usize,
    pub failed: usize,
    pub dest_hint: Option<PathBuf>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeepFileFilter {
    All,
    Photos,
    Documents,
    Videos,
    Archives,
}

impl DeepFileFilter {
    pub const ALL: [DeepFileFilter; 5] = [
        DeepFileFilter::All,
        DeepFileFilter::Photos,
        DeepFileFilter::Documents,
        DeepFileFilter::Videos,
        DeepFileFilter::Archives,
    ];

    pub fn label_lang(self, lang: crate::i18n::Lang) -> &'static str {
        match (lang, self) {
            (crate::i18n::Lang::Pt, DeepFileFilter::All) => "Todos",
            (crate::i18n::Lang::Pt, DeepFileFilter::Photos) => "Fotos",
            (crate::i18n::Lang::Pt, DeepFileFilter::Documents) => "Documentos",
            (crate::i18n::Lang::Pt, DeepFileFilter::Videos) => "Vídeos",
            (crate::i18n::Lang::Pt, DeepFileFilter::Archives) => "Compactados",
            (crate::i18n::Lang::En, DeepFileFilter::All) => "All",
            (crate::i18n::Lang::En, DeepFileFilter::Photos) => "Photos",
            (crate::i18n::Lang::En, DeepFileFilter::Documents) => "Documents",
            (crate::i18n::Lang::En, DeepFileFilter::Videos) => "Videos",
            (crate::i18n::Lang::En, DeepFileFilter::Archives) => "Archives",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            DeepFileFilter::All => "Todos",
            DeepFileFilter::Photos => "Fotos",
            DeepFileFilter::Documents => "Documentos",
            DeepFileFilter::Videos => "Vídeos",
            DeepFileFilter::Archives => "Compactados",
        }
    }

    pub fn winfr_args(self) -> Vec<&'static str> {
        match self {
            DeepFileFilter::All => vec![],
            DeepFileFilter::Photos => vec!["/n", "*.jpg", "/n", "*.jpeg", "/n", "*.png", "/n", "*.webp"],
            DeepFileFilter::Documents => vec!["/n", "*.pdf", "/n", "*.docx", "/n", "*.xlsx", "/n", "*.txt"],
            DeepFileFilter::Videos => vec!["/n", "*.mp4", "/n", "*.mkv", "/n", "*.mov"],
            DeepFileFilter::Archives => vec!["/n", "*.zip", "/n", "*.7z", "/n", "*.rar"],
        }
    }
}

#[derive(Debug, Clone)]
pub struct WinfrInstallUpdate {
    pub status: String,
    pub progress: f32, // 0.0..1.0
    pub finished: bool,
    pub success: bool,
    pub error: Option<String>,
}

pub struct RecoveryState {
    pub scanning: bool,
    pub report: Option<RecoveryReport>,
    pub scan_rx: Option<Receiver<RecoveryReport>>,
    pub restore_rx: Option<Receiver<RestoreJobResult>>,
    pub restoring: bool,
    pub winfr_install_rx: Option<Receiver<WinfrInstallUpdate>>,
    pub winfr_install_status: Option<WinfrInstallUpdate>,
    pub selected: HashSet<PathBuf>,
    pub search_query: String,
    pub deep_source_drive: String,
    pub deep_dest_dir: String,
    pub deep_filter: DeepFileFilter,
    pub deep_extensive: bool,
}

impl RecoveryState {
    pub fn new() -> Self {
        let drives = crate::win_native::list_drives();
        let default_dest = drives
            .iter()
            .find(|d| !d.letter.eq_ignore_ascii_case("C:"))
            .map(|d| format!("{}\\ArquivosRecuperados", d.letter))
            .unwrap_or_else(|| {
                dirs::desktop_dir()
                    .unwrap_or_else(|| PathBuf::from("C:\\"))
                    .join("ArquivosRecuperados")
                    .to_string_lossy()
                    .to_string()
            });
        Self {
            scanning: false,
            report: None,
            scan_rx: None,
            restore_rx: None,
            restoring: false,
            winfr_install_rx: None,
            winfr_install_status: None,
            selected: HashSet::new(),
            search_query: String::new(),
            deep_source_drive: "C:".into(),
            deep_dest_dir: default_dest,
            deep_filter: DeepFileFilter::All,
            deep_extensive: false,
        }
    }

    pub fn start_scan(&mut self, ctx: &egui::Context) {
        if self.scanning {
            return;
        }
        self.scanning = true;
        self.selected.clear();
        let (tx, rx) = mpsc::channel();
        self.scan_rx = Some(rx);
        let ctx_c = ctx.clone();
        thread::spawn(move || {
            let report = scan_recycle_bin();
            let _ = tx.send(report);
            ctx_c.request_repaint();
        });
    }

    pub fn poll(&mut self) -> Option<RestoreJobResult> {
        if let Some(rx) = &self.scan_rx {
            if let Ok(rep) = rx.try_recv() {
                self.report = Some(rep);
                self.scanning = false;
                self.scan_rx = None;
            }
        }
        if let Some(rx) = &self.winfr_install_rx {
            let mut latest = None;
            while let Ok(u) = rx.try_recv() {
                latest = Some(u);
            }
            if let Some(u) = latest {
                let finished = u.finished;
                let ok = u.success;
                self.winfr_install_status = Some(u);
                if finished {
                    self.winfr_install_rx = None;
                    if ok {
                        if let Some(rep) = &mut self.report {
                            rep.has_winfr = true;
                        }
                    }
                }
            }
        }
        let mut done = None;
        if let Some(rx) = &self.restore_rx {
            if let Ok(res) = rx.try_recv() {
                done = Some(res);
            }
        }
        if done.is_some() {
            self.restore_rx = None;
            self.restoring = false;
            self.selected.clear();
        }
        done
    }
}

fn scan_recycle_bin() -> RecoveryReport {
    let mut items = Vec::new();
    let drives = crate::win_native::list_drives();

    for drv in drives {
        let rb = drv.path.join("$Recycle.Bin");
        let Ok(sid_dirs) = fs::read_dir(&rb) else {
            continue;
        };
        for sid_entry in sid_dirs.flatten() {
            let sid_path = sid_entry.path();
            if !sid_path.is_dir() {
                continue;
            }
            let Ok(entries) = fs::read_dir(&sid_path) else {
                continue;
            };
            for entry in entries.flatten() {
                let fname = entry.file_name().to_string_lossy().to_string();
                if !fname.starts_with("$I") {
                    continue;
                }
                let meta_path = entry.path();
                let data_name = format!("$R{}", &fname[2..]);
                let data_path = sid_path.join(&data_name);
                if !data_path.exists() {
                    continue;
                }
                if let Some((size_meta, deleted_ts, orig_path)) = parse_recycle_i_file(&meta_path) {
                    let is_dir = data_path.is_dir();
                    let size_bytes = if size_meta > 0 {
                        size_meta
                    } else if is_dir {
                        0
                    } else {
                        fs::metadata(&data_path).map(|m| m.len()).unwrap_or(0)
                    };
                    let name = orig_path
                        .file_name()
                        .and_then(|n| n.to_str())
                        .unwrap_or(&data_name)
                        .to_string();
                    let deleted_date = Utc
                        .timestamp_opt(deleted_ts, 0)
                        .single()
                        .map(|u| {
                            let loc: DateTime<Local> = u.into();
                            loc.format("%d/%m/%Y %H:%M").to_string()
                        })
                        .unwrap_or_else(|| "--".into());

                    items.push(DeletedItem {
                        id: data_path,
                        meta_path,
                        name,
                        original_path: orig_path,
                        size_bytes,
                        deleted_date,
                        deleted_ts,
                        is_dir,
                    });
                }
            }
        }
    }

    // Most recently deleted first
    items.sort_by(|a, b| b.deleted_ts.cmp(&a.deleted_ts));
    let total_bytes: u64 = items.iter().map(|i| i.size_bytes).sum();
    let has_winfr = check_winfr_installed();

    RecoveryReport {
        items,
        total_bytes,
        has_winfr,
    }
}

/// Parses Windows Vista/7/10/11 $Recycle.Bin `$I` metadata binary header:
/// - Bytes 0..8: version (u64 LE: 1 = Vista/7/8, 2 = Win10/11)
/// - Bytes 8..16: original file size (u64 LE)
/// - Bytes 16..24: deletion FILETIME (u64 LE, 100ns intervals since 1601-01-01)
/// - Version 1: Bytes 24..544 = UTF-16LE null-terminated path
/// - Version 2: Bytes 24..28 = path char len (u32 LE), Bytes 28.. = UTF-16LE path
fn parse_recycle_i_file(path: &Path) -> Option<(u64, i64, PathBuf)> {
    let bytes = fs::read(path).ok()?;
    if bytes.len() < 28 {
        return None;
    }
    let version = u64::from_le_bytes(bytes[0..8].try_into().ok()?);
    let orig_size = u64::from_le_bytes(bytes[8..16].try_into().ok()?);
    let filetime = u64::from_le_bytes(bytes[16..24].try_into().ok()?);
    // Convert Windows FILETIME to Unix timestamp (seconds)
    const EPOCH_DIFF_100NS: u64 = 116_444_736_000_000_000;
    let unix_ts = if filetime > EPOCH_DIFF_100NS {
        ((filetime - EPOCH_DIFF_100NS) / 10_000_000) as i64
    } else {
        0
    };

    let utf16_slice = if version == 2 {
        if bytes.len() < 30 {
            return None;
        }
        &bytes[28..]
    } else {
        &bytes[24..]
    };

    let mut u16s = Vec::with_capacity(utf16_slice.len() / 2);
    for chunk in utf16_slice.chunks_exact(2) {
        let code = u16::from_le_bytes([chunk[0], chunk[1]]);
        if code == 0 {
            break;
        }
        u16s.push(code);
    }
    let orig_str = String::from_utf16_lossy(&u16s).trim().to_string();
    if orig_str.is_empty() {
        return None;
    }
    Some((orig_size, unix_ts, PathBuf::from(orig_str)))
}

pub fn spawn_restore_items(
    items: Vec<DeletedItem>,
    custom_dest: Option<PathBuf>,
    ctx: egui::Context,
) -> Receiver<RestoreJobResult> {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let mut restored = 0usize;
        let mut failed = 0usize;
        let mut first_dest: Option<PathBuf> = custom_dest.clone();

        for item in items {
            let target_path = if let Some(dest_dir) = &custom_dest {
                let _ = fs::create_dir_all(dest_dir);
                unique_target_path(&dest_dir.join(&item.name))
            } else {
                if let Some(parent) = item.original_path.parent() {
                    let _ = fs::create_dir_all(parent);
                    if first_dest.is_none() {
                        first_dest = Some(parent.to_path_buf());
                    }
                }
                unique_target_path(&item.original_path)
            };

            let ok = if fs::rename(&item.id, &target_path).is_ok() {
                true
            } else if item.is_dir {
                copy_dir_all(&item.id, &target_path).is_ok() && fs::remove_dir_all(&item.id).is_ok()
            } else {
                fs::copy(&item.id, &target_path).is_ok() && fs::remove_file(&item.id).is_ok()
            };

            if ok {
                let _ = fs::remove_file(&item.meta_path);
                restored += 1;
            } else {
                failed += 1;
            }
        }

        let _ = tx.send(RestoreJobResult {
            restored,
            failed,
            dest_hint: first_dest,
        });
        ctx.request_repaint();
    });
    rx
}

fn unique_target_path(target: &Path) -> PathBuf {
    if !target.exists() {
        return target.to_path_buf();
    }
    let parent = target.parent().unwrap_or_else(|| Path::new("."));
    let stem = target
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("arquivo");
    let ext = target.extension().and_then(|e| e.to_str());
    for i in 1..1000 {
        let candidate = match ext {
            Some(e) => parent.join(format!("{} (recuperado {}).{}", stem, i, e)),
            None => parent.join(format!("{} (recuperado {})", stem, i)),
        };
        if !candidate.exists() {
            return candidate;
        }
    }
    target.to_path_buf()
}

fn copy_dir_all(src: &Path, dst: &Path) -> std::io::Result<()> {
    fs::create_dir_all(dst)?;
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let ty = entry.file_type()?;
        if ty.is_dir() {
            copy_dir_all(&entry.path(), &dst.join(entry.file_name()))?;
        } else {
            fs::copy(entry.path(), dst.join(entry.file_name()))?;
        }
    }
    Ok(())
}

pub fn find_winfr_exe() -> Option<PathBuf> {
    if let Some(local) = dirs::data_local_dir() {
        let alias = local
            .join("Microsoft")
            .join("WindowsApps")
            .join("winfr.exe");
        if alias.exists() {
            return Some(alias);
        }
    }
    if let Ok(out) = Command::new("where.exe")
        .arg("winfr.exe")
        .creation_flags(CREATE_NO_WINDOW)
        .output()
    {
        if out.status.success() {
            if let Some(line) = String::from_utf8_lossy(&out.stdout).lines().next() {
                let p = PathBuf::from(line.trim());
                if p.exists() {
                    return Some(p);
                }
            }
        }
    }
    None
}

fn check_winfr_installed() -> bool {
    find_winfr_exe().is_some()
}

pub fn launch_winfr_deep_scan(
    source_drive: &str,
    dest_dir: &str,
    filter: DeepFileFilter,
    extensive: bool,
) -> Result<(), String> {
    let src = source_drive.trim().trim_end_matches('\\');
    let dst = dest_dir.trim();
    if src.is_empty() || dst.is_empty() {
        return Err("Informe a unidade de origem e a pasta de destino.".into());
    }
    let src_letter = src.chars().next().map(|c| c.to_ascii_uppercase());
    let dst_letter = dst.chars().next().map(|c| c.to_ascii_uppercase());
    if src_letter.is_some() && src_letter == dst_letter {
        return Err(
            "A pasta de destino precisa ficar em OUTRA unidade (ex.: pendrive ou disco D:) para o Windows File Recovery não sobrescrever os arquivos apagados."
                .into(),
        );
    }
    let _ = fs::create_dir_all(dst);
    let winfr_bin = find_winfr_exe()
        .map(|p| format!("\"{}\"", p.to_string_lossy()))
        .unwrap_or_else(|| "winfr.exe".to_string());
    let mode_flag = if extensive { "/extensive" } else { "/regular" };
    let filter_str = filter.winfr_args().join(" ");
    let inner = format!(
        "& {} {} \"{}\" {} {}; Write-Host ''; Read-Host 'Varredura concluida! Pressione Enter para fechar'",
        winfr_bin, src, dst, mode_flag, filter_str
    );
    let escaped = inner.replace('\'', "''");
    let wrapper = format!(
        "Start-Process powershell.exe -ArgumentList '-NoProfile -ExecutionPolicy Bypass -Command {}' -Verb RunAs",
        escaped
    );
    Command::new("powershell.exe")
        .args(["-NoProfile", "-NonInteractive", "-Command", &wrapper])
        .creation_flags(CREATE_NO_WINDOW)
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("Não foi possível iniciar o Windows File Recovery: {}", e))
}

pub fn spawn_install_winfr(ctx: egui::Context) -> Receiver<WinfrInstallUpdate> {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let _ = tx.send(WinfrInstallUpdate {
            status: "Conectando ao WinGet / Microsoft Store...".into(),
            progress: 0.15,
            finished: false,
            success: false,
            error: None,
        });
        ctx.request_repaint();

        let child = Command::new("winget.exe")
            .args([
                "install",
                "--id",
                "9N26S50LN705",
                "--source",
                "msstore",
                "--accept-package-agreements",
                "--accept-source-agreements",
                "--disable-interactivity",
            ])
            .creation_flags(CREATE_NO_WINDOW)
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn();

        let Ok(mut child) = child else {
            let _ = tx.send(WinfrInstallUpdate {
                status: "WinGet não encontrado neste Windows.".into(),
                progress: 0.0,
                finished: true,
                success: false,
                error: Some("WinGet não disponível — use o botão da Microsoft Store.".into()),
            });
            ctx.request_repaint();
            return;
        };

        // Smoothly advance visual progress while winget downloads & installs
        let mut fake_p = 0.22_f32;
        loop {
            match child.try_wait() {
                Ok(Some(status)) => {
                    let installed_now = check_winfr_installed() || status.success();
                    if installed_now {
                        let _ = tx.send(WinfrInstallUpdate {
                            status: "Windows File Recovery instalado e pronto!".into(),
                            progress: 1.0,
                            finished: true,
                            success: true,
                            error: None,
                        });
                    } else {
                        let _ = tx.send(WinfrInstallUpdate {
                            status: "Falha ao instalar via WinGet.".into(),
                            progress: 0.0,
                            finished: true,
                            success: false,
                            error: Some(
                                "Não foi possível instalar automaticamente. Clique em 'Abrir na Microsoft Store'."
                                    .into(),
                            ),
                        });
                    }
                    ctx.request_repaint();
                    return;
                }
                Ok(None) => {
                    fake_p = (fake_p + 0.035).min(0.92);
                    let stage = if fake_p < 0.45 {
                        "Baixando Windows File Recovery..."
                    } else if fake_p < 0.78 {
                        "Instalando pacote da Microsoft..."
                    } else {
                        "Finalizando configuração..."
                    };
                    let _ = tx.send(WinfrInstallUpdate {
                        status: stage.into(),
                        progress: fake_p,
                        finished: false,
                        success: false,
                        error: None,
                    });
                    ctx.request_repaint();
                    thread::sleep(std::time::Duration::from_millis(450));
                }
                Err(e) => {
                    let _ = tx.send(WinfrInstallUpdate {
                        status: "Erro durante a instalação.".into(),
                        progress: 0.0,
                        finished: true,
                        success: false,
                        error: Some(format!("Erro: {}", e)),
                    });
                    ctx.request_repaint();
                    return;
                }
            }
        }
    });
    rx
}

pub fn open_winfr_in_ms_store() -> Result<(), String> {
    open::that("ms-windows-store://pdp/?productid=9N26S50LN705")
        .map_err(|e| format!("Não foi possível abrir a Microsoft Store: {}", e))
}
