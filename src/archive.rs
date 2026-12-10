use std::fs;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::mpsc::{self, Receiver};
use std::thread;

const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[derive(Debug, Clone)]
pub struct ArchiveJobResult {
    pub message: String,
    pub is_error: bool,
}

pub fn is_archive_path(path: &Path) -> bool {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();
    matches!(
        ext.as_str(),
        "zip" | "7z" | "rar" | "tar" | "gz" | "tgz" | "bz2" | "xz" | "iso" | "cab" | "zst"
    )
}

pub fn find_7z_exe() -> Option<PathBuf> {
    let candidates = [
        PathBuf::from(r"C:\Program Files\7-Zip\7z.exe"),
        PathBuf::from(r"C:\Program Files (x86)\7-Zip\7z.exe"),
    ];
    for c in candidates {
        if c.is_file() {
            return Some(c);
        }
    }
    if let Ok(path_var) = std::env::var("PATH") {
        for dir in std::env::split_paths(&path_var) {
            let p = dir.join("7z.exe");
            if p.is_file() {
                return Some(p);
            }
        }
    }
    None
}

pub fn find_7zfm_exe() -> Option<PathBuf> {
    let candidates = [
        PathBuf::from(r"C:\Program Files\7-Zip\7zFM.exe"),
        PathBuf::from(r"C:\Program Files (x86)\7-Zip\7zFM.exe"),
    ];
    candidates.into_iter().find(|c| c.is_file())
}

pub fn open_in_7zfm(archive: &Path) -> Result<(), String> {
    let Some(fm) = find_7zfm_exe() else {
        return Err("7-Zip File Manager (7zFM.exe) não encontrado.".into());
    };
    Command::new(fm)
        .arg(archive)
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("Erro ao abrir no 7-Zip: {}", e))
}

pub fn spawn_extract_job(
    archive: PathBuf,
    dest_dir: PathBuf,
    ctx: egui::Context,
) -> Receiver<ArchiveJobResult> {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let res = run_extract(&archive, &dest_dir);
        let msg = match res {
            Ok(folder_name) => ArchiveJobResult {
                message: format!("Extraído com sucesso em \"{}\".", folder_name),
                is_error: false,
            },
            Err(e) => ArchiveJobResult {
                message: e,
                is_error: true,
            },
        };
        let _ = tx.send(msg);
        ctx.request_repaint();
    });
    rx
}

fn run_extract(archive: &Path, dest_dir: &Path) -> Result<String, String> {
    fs::create_dir_all(dest_dir)
        .map_err(|e| format!("Não foi possível criar pasta de destino: {}", e))?;

    let dest_label = dest_dir
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("destino")
        .to_string();

    if let Some(seven_z) = find_7z_exe() {
        let out_arg = format!("-o{}", dest_dir.to_string_lossy());
        let output = Command::new(seven_z)
            .args(["x", "-y", &out_arg])
            .arg(archive)
            .creation_flags(CREATE_NO_WINDOW)
            .output()
            .map_err(|e| format!("Falha ao executar 7z.exe: {}", e))?;

        if output.status.success() {
            return Ok(dest_label);
        }
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string();
        let detail = if !stderr.is_empty() { stderr } else { stdout };
        return Err(format!("Erro ao extrair (7-Zip): {}", first_error_line(&detail)));
    }

    // Fallback: built-in Windows tar.exe (libarchive supports zip, 7z, rar, tar, gz, zst)
    let output = Command::new("tar.exe")
        .arg("-xf")
        .arg(archive)
        .arg("-C")
        .arg(dest_dir)
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map_err(|e| format!("Falha ao executar tar.exe: {}", e))?;

    if output.status.success() {
        Ok(dest_label)
    } else {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        Err(format!("Erro ao extrair: {}", first_error_line(&stderr)))
    }
}

pub fn spawn_compress_job(
    sources: Vec<PathBuf>,
    out_archive: PathBuf,
    ctx: egui::Context,
) -> Receiver<ArchiveJobResult> {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let res = run_compress(&sources, &out_archive);
        let msg = match res {
            Ok(name) => ArchiveJobResult {
                message: format!("Compactado em \"{}\" com sucesso.", name),
                is_error: false,
            },
            Err(e) => ArchiveJobResult {
                message: e,
                is_error: true,
            },
        };
        let _ = tx.send(msg);
        ctx.request_repaint();
    });
    rx
}

fn run_compress(sources: &[PathBuf], out_archive: &Path) -> Result<String, String> {
    if sources.is_empty() {
        return Err("Nenhum item selecionado para compactar.".into());
    }
    let out_name = out_archive
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("arquivo")
        .to_string();

    if let Some(seven_z) = find_7z_exe() {
        let mut cmd = Command::new(seven_z);
        cmd.args(["a", "-y"])
            .arg(out_archive)
            .creation_flags(CREATE_NO_WINDOW);
        for src in sources {
            cmd.arg(src);
        }
        let output = cmd
            .output()
            .map_err(|e| format!("Falha ao executar 7z.exe: {}", e))?;

        if output.status.success() {
            return Ok(out_name);
        }
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string();
        let detail = if !stderr.is_empty() { stderr } else { stdout };
        return Err(format!("Erro ao compactar (7-Zip): {}", first_error_line(&detail)));
    }

    // Fallback for .zip using Windows built-in tar.exe -a -cf
    let parent = sources[0]
        .parent()
        .unwrap_or_else(|| Path::new("."));
    let mut cmd = Command::new("tar.exe");
    cmd.args(["-a", "-cf"])
        .arg(out_archive)
        .arg("-C")
        .arg(parent)
        .creation_flags(CREATE_NO_WINDOW);
    for src in sources {
        if let Some(fname) = src.file_name() {
            cmd.arg(fname);
        }
    }
    let output = cmd
        .output()
        .map_err(|e| format!("Falha ao compactar com tar.exe: {}", e))?;

    if output.status.success() {
        Ok(out_name)
    } else {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        Err(format!("Erro ao compactar: {}", first_error_line(&stderr)))
    }
}

fn first_error_line(s: &str) -> String {
    for line in s.lines() {
        let l = line.trim();
        if !l.is_empty() && (l.contains("ERROR") || l.contains("Error") || l.contains("error")) {
            return l.to_string();
        }
    }
    s.lines()
        .rev()
        .find(|l| !l.trim().is_empty())
        .unwrap_or("Falha desconhecida")
        .trim()
        .to_string()
}
