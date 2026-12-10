use chrono::{DateTime, Local};
use std::cmp::Ordering;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver};
use std::time::SystemTime;

use crate::win_native::is_hidden_file;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileKind {
    Folder,
    Image,
    Video,
    Audio,
    Code,
    Document,
    Pdf,
    Archive,
    Executable,
    Other,
}

impl FileKind {
    pub fn from_path(path: &Path, is_dir: bool) -> Self {
        if is_dir {
            return Self::Folder;
        }
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.to_ascii_lowercase())
            .unwrap_or_default();

        match ext.as_str() {
            "png" | "jpg" | "jpeg" | "gif" | "webp" | "bmp" | "ico" | "svg" | "tiff" | "avif" => {
                Self::Image
            }
            "mp4" | "mkv" | "mov" | "avi" | "webm" | "wmv" | "flv" => Self::Video,
            "mp3" | "wav" | "flac" | "ogg" | "m4a" | "aac" | "opus" => Self::Audio,
            "rs" | "py" | "js" | "ts" | "tsx" | "jsx" | "c" | "cpp" | "h" | "hpp" | "cs"
            | "java" | "go" | "rb" | "php" | "html" | "css" | "scss" | "json" | "toml" | "yaml"
            | "yml" | "xml" | "sql" | "sh" | "ps1" | "bat" | "cmd" | "lua" | "zig" | "swift" => {
                Self::Code
            }
            "txt" | "md" | "rtf" | "doc" | "docx" | "odt" | "csv" | "xlsx" | "pptx" | "log"
            | "ini" | "cfg" | "env" => Self::Document,
            "pdf" => Self::Pdf,
            "zip" | "rar" | "7z" | "tar" | "gz" | "xz" | "bz2" | "iso" => Self::Archive,
            "exe" | "msi" | "dll" | "lnk" | "appx" => Self::Executable,
            _ => Self::Other,
        }
    }

    pub fn label_pt(&self) -> &'static str {
        match self {
            Self::Folder => "Pasta",
            Self::Image => "Imagem",
            Self::Video => "Vídeo",
            Self::Audio => "Áudio",
            Self::Code => "Código",
            Self::Document => "Documento",
            Self::Pdf => "Documento PDF",
            Self::Archive => "Arquivo Compactado",
            Self::Executable => "Aplicativo",
            Self::Other => "Arquivo",
        }
    }

    pub fn is_text_previewable(&self, path: &Path) -> bool {
        if matches!(self, Self::Code) {
            return true;
        }
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.to_ascii_lowercase())
            .unwrap_or_default();
        matches!(
            ext.as_str(),
            "txt" | "md" | "log" | "csv" | "ini" | "cfg" | "env" | "gitignore" | "lock"
        )
    }
}

#[derive(Debug, Clone)]
pub struct FileEntry {
    pub name: String,
    pub path: PathBuf,
    pub is_dir: bool,
    pub is_hidden: bool,
    pub size: u64,
    pub child_count: Option<usize>,
    pub modified: Option<SystemTime>,
    pub kind: FileKind,
    pub ext: String,
}

impl FileEntry {
    pub fn display_name(&self, show_extensions: bool) -> String {
        if show_extensions || self.is_dir || self.name.starts_with('.') {
            return self.name.clone();
        }
        if let Some(dot) = self.name.rfind('.') {
            if dot > 0 {
                return self.name[..dot].to_string();
            }
        }
        self.name.clone()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortField {
    Name,
    Modified,
    Size,
    Kind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SortConfig {
    pub field: SortField,
    pub ascending: bool,
    pub folders_first: bool,
}

impl Default for SortConfig {
    fn default() -> Self {
        Self {
            field: SortField::Name,
            ascending: true,
            folders_first: true,
        }
    }
}

pub fn read_directory(dir: &Path, show_hidden: bool, sort: SortConfig) -> Result<Vec<FileEntry>, String> {
    let read = fs::read_dir(dir).map_err(|e| format!("Não foi possível abrir pasta: {}", e))?;
    let mut entries = Vec::with_capacity(64);

    for item in read.flatten() {
        let path = item.path();
        let name = item.file_name().to_string_lossy().to_string();
        let hidden = is_hidden_file(&path);
        if hidden && !show_hidden {
            continue;
        }

        let meta = item.metadata().ok();
        let is_dir = meta.as_ref().map(|m| m.is_dir()).unwrap_or(false);
        let size = if is_dir {
            0
        } else {
            meta.as_ref().map(|m| m.len()).unwrap_or(0)
        };
        let modified = meta.and_then(|m| m.modified().ok());
        let kind = FileKind::from_path(&path, is_dir);
        let ext = if is_dir {
            String::new()
        } else {
            path.extension()
                .and_then(|e| e.to_str())
                .map(|e| e.to_ascii_uppercase())
                .unwrap_or_default()
        };

        let child_count = if is_dir {
            fs::read_dir(&path).ok().map(|r| r.take(999).count())
        } else {
            None
        };

        entries.push(FileEntry {
            name,
            path,
            is_dir,
            is_hidden: hidden,
            size,
            child_count,
            modified,
            kind,
            ext,
        });
    }

    sort_entries(&mut entries, sort);
    Ok(entries)
}

pub fn sort_entries(entries: &mut [FileEntry], sort: SortConfig) {
    entries.sort_by(|a, b| {
        if sort.folders_first {
            match (a.is_dir, b.is_dir) {
                (true, false) => return Ordering::Less,
                (false, true) => return Ordering::Greater,
                _ => {}
            }
        }

        let ord = match sort.field {
            SortField::Name => a.name.to_lowercase().cmp(&b.name.to_lowercase()),
            SortField::Size => a.size.cmp(&b.size),
            SortField::Modified => a.modified.cmp(&b.modified),
            SortField::Kind => a.kind.label_pt().cmp(b.kind.label_pt()).then_with(|| {
                a.name.to_lowercase().cmp(&b.name.to_lowercase())
            }),
        };

        if sort.ascending {
            ord
        } else {
            ord.reverse()
        }
    });
}

pub fn format_size(bytes: u64) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = KB * 1024.0;
    const GB: f64 = MB * 1024.0;
    const TB: f64 = GB * 1024.0;

    let b = bytes as f64;
    if b >= TB {
        format!("{:.2} TB", b / TB)
    } else if b >= GB {
        format!("{:.2} GB", b / GB)
    } else if b >= MB {
        format!("{:.1} MB", b / MB)
    } else if b >= KB {
        format!("{:.0} KB", b / KB)
    } else {
        format!("{} B", bytes)
    }
}

pub fn format_time(time: Option<SystemTime>) -> String {
    let Some(t) = time else {
        return "--".to_string();
    };
    let dt: DateTime<Local> = DateTime::from(t);
    dt.format("%d/%m/%Y %H:%M").to_string()
}

/// Spawns a background recursive search (capped at 300 results and depth 5 for instant responsiveness).
pub fn spawn_recursive_search(
    root: PathBuf,
    query: String,
    show_hidden: bool,
    ctx: egui::Context,
) -> Receiver<Vec<FileEntry>> {
    let (tx, rx) = mpsc::channel();
    let q = query.to_lowercase();

    std::thread::spawn(move || {
        let mut results = Vec::new();
        let mut stack = vec![(root, 0usize)];
        let max_results = 250;
        let max_depth = 5;

        while let Some((dir, depth)) = stack.pop() {
            if results.len() >= max_results {
                break;
            }
            let Ok(read) = fs::read_dir(&dir) else {
                continue;
            };
            for item in read.flatten() {
                if results.len() >= max_results {
                    break;
                }
                let path = item.path();
                let name = item.file_name().to_string_lossy().to_string();
                let hidden = is_hidden_file(&path);
                if hidden && !show_hidden {
                    continue;
                }
                let meta = item.metadata().ok();
                let is_dir = meta.as_ref().map(|m| m.is_dir()).unwrap_or(false);

                if name.to_lowercase().contains(&q) {
                    let size = if is_dir {
                        0
                    } else {
                        meta.as_ref().map(|m| m.len()).unwrap_or(0)
                    };
                    let modified = meta.and_then(|m| m.modified().ok());
                    let kind = FileKind::from_path(&path, is_dir);
                    let ext = if is_dir {
                        String::new()
                    } else {
                        path.extension()
                            .and_then(|e| e.to_str())
                            .map(|e| e.to_ascii_uppercase())
                            .unwrap_or_default()
                    };
                    results.push(FileEntry {
                        name,
                        path: path.clone(),
                        is_dir,
                        is_hidden: hidden,
                        size,
                        child_count: None,
                        modified,
                        kind,
                        ext,
                    });
                }

                if is_dir && depth < max_depth {
                    stack.push((path, depth + 1));
                }
            }
        }

        let _ = tx.send(results);
        ctx.request_repaint();
    });

    rx
}

// --- File Operations ---

pub fn create_folder(parent: &Path, name: &str) -> Result<PathBuf, String> {
    let clean = name.trim();
    if clean.is_empty() {
        return Err("Nome da pasta não pode estar vazio.".into());
    }
    let target = parent.join(clean);
    if target.exists() {
        return Err("Já existe um item com esse nome.".into());
    }
    fs::create_dir(&target).map_err(|e| format!("Erro ao criar pasta: {}", e))?;
    Ok(target)
}

pub fn rename_item(from: &Path, new_name: &str) -> Result<PathBuf, String> {
    let clean = new_name.trim();
    if clean.is_empty() {
        return Err("O novo nome não pode estar vazio.".into());
    }
    let parent = from.parent().ok_or("Não é possível renomear a raiz.")?;
    let to = parent.join(clean);
    if to == from {
        return Ok(to);
    }
    if to.exists() {
        return Err("Já existe um item com esse nome.".into());
    }
    fs::rename(from, &to).map_err(|e| format!("Erro ao renomear: {}", e))?;
    Ok(to)
}

pub fn delete_to_trash(paths: &[PathBuf]) -> Result<(), String> {
    trash::delete_all(paths).map_err(|e| format!("Erro ao mover para Lixeira: {}", e))
}

pub fn unique_dest_path(dest_dir: &Path, file_name: &str) -> PathBuf {
    let candidate = dest_dir.join(file_name);
    if !candidate.exists() {
        return candidate;
    }

    let path = Path::new(file_name);
    let stem = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or(file_name);
    let ext = path.extension().and_then(|e| e.to_str());

    for i in 2..999 {
        let name = match ext {
            Some(e) => format!("{} ({}).{}", stem, i, e),
            None => format!("{} ({})", stem, i),
        };
        let p = dest_dir.join(name);
        if !p.exists() {
            return p;
        }
    }
    dest_dir.join(format!("{}_copy", file_name))
}

pub fn copy_recursive(src: &Path, dst: &Path) -> Result<(), String> {
    if src.is_dir() {
        fs::create_dir_all(dst).map_err(|e| format!("Erro ao criar pasta destino: {}", e))?;
        for entry in fs::read_dir(src).map_err(|e| e.to_string())?.flatten() {
            let child_src = entry.path();
            let child_dst = dst.join(entry.file_name());
            copy_recursive(&child_src, &child_dst)?;
        }
    } else {
        fs::copy(src, dst).map_err(|e| format!("Erro ao copiar arquivo: {}", e))?;
    }
    Ok(())
}

pub fn paste_items(sources: &[PathBuf], dest_dir: &Path, is_cut: bool) -> Result<usize, String> {
    let mut count = 0;
    for src in sources {
        if !src.exists() {
            continue;
        }
        let Some(name) = src.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        if src.is_dir() && dest_dir.starts_with(src) {
            return Err("Não é possível colar uma pasta dentro dela mesma.".into());
        }
        let dst = unique_dest_path(dest_dir, name);
        if is_cut {
            if fs::rename(src, &dst).is_err() {
                copy_recursive(src, &dst)?;
                if src.is_dir() {
                    fs::remove_dir_all(src).map_err(|e| e.to_string())?;
                } else {
                    fs::remove_file(src).map_err(|e| e.to_string())?;
                }
            }
        } else {
            copy_recursive(src, &dst)?;
        }
        count += 1;
    }
    Ok(count)
}

#[derive(Debug, Clone)]
pub struct CopyProgress {
    pub current_name: String,
    pub done_items: usize,
    pub total_items: usize,
    pub bytes_done: u64,
    pub bytes_total: u64,
    pub is_move: bool,
    pub finished: bool,
    pub error: Option<String>,
}

fn measure_tree(path: &Path) -> (usize, u64) {
    if path.is_dir() {
        let mut count = 1;
        let mut bytes = 0;
        if let Ok(read) = fs::read_dir(path) {
            for item in read.flatten() {
                let (c, b) = measure_tree(&item.path());
                count += c;
                bytes += b;
            }
        }
        (count, bytes)
    } else {
        let b = fs::metadata(path).map(|m| m.len()).unwrap_or(0);
        (1, b)
    }
}

fn copy_file_chunked(
    src: &Path,
    dst: &Path,
    progress: &mut CopyProgress,
    tx: &mpsc::Sender<CopyProgress>,
    ctx: &egui::Context,
) -> Result<(), String> {
    use std::io::{Read, Write};
    let mut reader = fs::File::open(src).map_err(|e| format!("Erro ao ler {}: {}", src.display(), e))?;
    let mut writer = fs::File::create(dst).map_err(|e| format!("Erro ao criar {}: {}", dst.display(), e))?;
    let mut buf = vec![0u8; 256 * 1024]; // 256 KB buffer for high throughput
    loop {
        let n = reader.read(&mut buf).map_err(|e| e.to_string())?;
        if n == 0 {
            break;
        }
        writer.write_all(&buf[..n]).map_err(|e| e.to_string())?;
        progress.bytes_done += n as u64;
        let _ = tx.send(progress.clone());
        ctx.request_repaint();
    }
    Ok(())
}

fn copy_recursive_with_progress(
    src: &Path,
    dst: &Path,
    progress: &mut CopyProgress,
    tx: &mpsc::Sender<CopyProgress>,
    ctx: &egui::Context,
) -> Result<(), String> {
    progress.current_name = src
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("")
        .to_string();
    if src.is_dir() {
        fs::create_dir_all(dst).map_err(|e| format!("Erro ao criar pasta: {}", e))?;
        progress.done_items += 1;
        let _ = tx.send(progress.clone());
        ctx.request_repaint();
        for entry in fs::read_dir(src).map_err(|e| e.to_string())?.flatten() {
            copy_recursive_with_progress(
                &entry.path(),
                &dst.join(entry.file_name()),
                progress,
                tx,
                ctx,
            )?;
        }
    } else {
        copy_file_chunked(src, dst, progress, tx, ctx)?;
        progress.done_items += 1;
        let _ = tx.send(progress.clone());
        ctx.request_repaint();
    }
    Ok(())
}

/// Spawns an asynchronous background copy/move job with live progress updates.
pub fn spawn_paste_job(
    sources: Vec<PathBuf>,
    dest_dir: PathBuf,
    is_move: bool,
    ctx: egui::Context,
) -> Receiver<CopyProgress> {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let mut total_items = 0usize;
        let mut bytes_total = 0u64;
        for s in &sources {
            let (c, b) = measure_tree(s);
            total_items += c;
            bytes_total += b;
        }

        let mut progress = CopyProgress {
            current_name: String::new(),
            done_items: 0,
            total_items: total_items.max(1),
            bytes_done: 0,
            bytes_total,
            is_move,
            finished: false,
            error: None,
        };
        let _ = tx.send(progress.clone());
        ctx.request_repaint();

        for src in &sources {
            if !src.exists() {
                continue;
            }
            let Some(name) = src.file_name().and_then(|n| n.to_str()) else {
                continue;
            };
            // Skip dropping onto same parent when moving
            if is_move && src.parent() == Some(dest_dir.as_path()) {
                progress.done_items += 1;
                continue;
            }
            if src.is_dir() && (dest_dir == *src || dest_dir.starts_with(src)) {
                progress.error = Some("Não é possível mover/colar uma pasta dentro dela mesma.".into());
                progress.finished = true;
                let _ = tx.send(progress);
                ctx.request_repaint();
                return;
            }

            let dst = unique_dest_path(&dest_dir, name);
            progress.current_name = name.to_string();

            let res = if is_move {
                if fs::rename(src, &dst).is_ok() {
                    let (c, b) = measure_tree(&dst);
                    progress.done_items += c;
                    progress.bytes_done += b;
                    Ok(())
                } else {
                    copy_recursive_with_progress(src, &dst, &mut progress, &tx, &ctx).and_then(|()| {
                        if src.is_dir() {
                            fs::remove_dir_all(src).map_err(|e| e.to_string())
                        } else {
                            fs::remove_file(src).map_err(|e| e.to_string())
                        }
                    })
                }
            } else {
                copy_recursive_with_progress(src, &dst, &mut progress, &tx, &ctx)
            };

            if let Err(e) = res {
                progress.error = Some(e);
                progress.finished = true;
                let _ = tx.send(progress);
                ctx.request_repaint();
                return;
            }
        }

        progress.finished = true;
        let _ = tx.send(progress);
        ctx.request_repaint();
    });

    rx
}

pub fn entry_from_path(path: &Path) -> Option<FileEntry> {
    let meta = fs::metadata(path).ok()?;
    let is_dir = meta.is_dir();
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| path.to_string_lossy().to_string());
    let size = if is_dir { 0 } else { meta.len() };
    let modified = meta.modified().ok();
    let kind = FileKind::from_path(path, is_dir);
    let ext = if is_dir {
        String::new()
    } else {
        path.extension()
            .and_then(|e| e.to_str())
            .map(|e| e.to_ascii_uppercase())
            .unwrap_or_default()
    };
    Some(FileEntry {
        name,
        path: path.to_path_buf(),
        is_dir,
        is_hidden: is_hidden_file(path),
        size,
        child_count: None,
        modified,
        kind,
        ext,
    })
}
