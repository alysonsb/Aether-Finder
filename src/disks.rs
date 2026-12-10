use serde::Deserialize;
use std::fs;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::mpsc::{self, Receiver};
use std::thread;

const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[derive(Debug, Clone)]
pub struct VolumeEntry {
    pub letter: String,
    pub label: String,
    pub fs_type: String,
    pub total_bytes: u64,
    pub free_bytes: u64,
    pub drive_type: String,
    pub health: String,
}

#[derive(Debug, Clone)]
pub struct PhysicalDiskInfo {
    pub number: u32,
    pub friendly_name: String,
    pub bus_type: String,
    pub partition_style: String,
    pub health_status: String,
    pub size_bytes: u64,
    pub is_system: bool,
    pub is_removable: bool,
    pub is_virtual: bool,
    pub volumes: Vec<VolumeEntry>,
}

#[derive(Debug, Clone)]
pub struct DisksReport {
    pub disks: Vec<PhysicalDiskInfo>,
}

#[derive(Debug, Clone)]
pub struct DiskActionResult {
    pub message: String,
    pub is_error: bool,
    pub open_dir: Option<PathBuf>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FormatFs {
    ExFat,
    Ntfs,
    Fat32,
}

impl FormatFs {
    pub fn as_str(self) -> &'static str {
        match self {
            FormatFs::ExFat => "exFAT",
            FormatFs::Ntfs => "NTFS",
            FormatFs::Fat32 => "FAT32",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PartitionScheme {
    Gpt,
    Mbr,
}

impl PartitionScheme {
    pub fn as_str(self) -> &'static str {
        match self {
            PartitionScheme::Gpt => "GPT",
            PartitionScheme::Mbr => "MBR",
        }
    }
}

pub struct FormatDraft {
    pub disk_number: u32,
    pub disk_name: String,
    pub disk_size_bytes: u64,
    pub label: String,
    pub fs: FormatFs,
    pub scheme: PartitionScheme,
    pub quick: bool,
    pub diskpart_clean: bool,
}

pub struct DisksState {
    pub scanning: bool,
    pub report: Option<DisksReport>,
    pub scan_rx: Option<Receiver<DisksReport>>,
    pub action_rx: Option<Receiver<DiskActionResult>>,
    pub busy_msg: Option<String>,
    pub format_draft: Option<FormatDraft>,
    pub rename_target: Option<(String, String)>, // (letter, new_label)
    pub mount_path_input: String,
    pub vhdx_path_input: String,
    pub vhdx_size_gb: u32,
    pub vhdx_fs: FormatFs,
}

impl DisksState {
    pub fn new() -> Self {
        let default_vhdx = dirs::desktop_dir()
            .unwrap_or_else(|| PathBuf::from("C:\\"))
            .join("DiscoVirtual.vhdx")
            .to_string_lossy()
            .to_string();
        Self {
            scanning: false,
            report: None,
            scan_rx: None,
            action_rx: None,
            busy_msg: None,
            format_draft: None,
            rename_target: None,
            mount_path_input: String::new(),
            vhdx_path_input: default_vhdx,
            vhdx_size_gb: 5,
            vhdx_fs: FormatFs::Ntfs,
        }
    }

    pub fn start_scan(&mut self, ctx: &egui::Context) {
        if self.scanning {
            return;
        }
        self.scanning = true;
        let (tx, rx) = mpsc::channel();
        self.scan_rx = Some(rx);
        let ctx_c = ctx.clone();
        thread::spawn(move || {
            let report = scan_disks();
            let _ = tx.send(report);
            ctx_c.request_repaint();
        });
    }

    pub fn poll(&mut self) -> Option<DiskActionResult> {
        if let Some(rx) = &self.scan_rx {
            if let Ok(rep) = rx.try_recv() {
                self.report = Some(rep);
                self.scanning = false;
                self.scan_rx = None;
            }
        }
        let mut action_done = None;
        if let Some(rx) = &self.action_rx {
            if let Ok(res) = rx.try_recv() {
                action_done = Some(res);
            }
        }
        if action_done.is_some() {
            self.action_rx = None;
            self.busy_msg = None;
        }
        action_done
    }
}

#[derive(Debug, Deserialize)]
struct RawVolume {
    #[serde(rename = "Letter")]
    letter: Option<String>,
    #[serde(rename = "Label")]
    label: Option<String>,
    #[serde(rename = "Fs")]
    fs: Option<String>,
    #[serde(rename = "Size")]
    size: Option<u64>,
    #[serde(rename = "Free")]
    free: Option<u64>,
    #[serde(rename = "DriveType")]
    drive_type: Option<String>,
    #[serde(rename = "Health")]
    health: Option<String>,
}

#[derive(Debug, Deserialize)]
struct RawDisk {
    #[serde(rename = "Number")]
    number: u32,
    #[serde(rename = "Name")]
    name: Option<String>,
    #[serde(rename = "Bus")]
    bus: Option<String>,
    #[serde(rename = "Style")]
    style: Option<String>,
    #[serde(rename = "Health")]
    health: Option<String>,
    #[serde(rename = "Size")]
    size: Option<u64>,
    #[serde(rename = "IsSystem")]
    is_system: Option<bool>,
    #[serde(rename = "IsBoot")]
    is_boot: Option<bool>,
    #[serde(rename = "Volumes")]
    volumes: Option<serde_json::Value>,
}

fn scan_disks() -> DisksReport {
    let ps = r#"
[Console]::OutputEncoding = [System.Text.Encoding]::UTF8
$disks = Get-Disk -ErrorAction SilentlyContinue | Sort-Object Number | ForEach-Object {
  $d = $_
  $vols = @()
  $parts = Get-Partition -DiskNumber $d.Number -ErrorAction SilentlyContinue
  foreach ($p in $parts) {
    if ($p.DriveLetter) {
      $v = Get-Volume -DriveLetter $p.DriveLetter -ErrorAction SilentlyContinue
      if ($v) {
        $vols += [PSCustomObject]@{
          Letter = "$($p.DriveLetter):"
          Label = if ($v.FileSystemLabel) { $v.FileSystemLabel } else { "" }
          Fs = if ($v.FileSystem) { $v.FileSystem } else { "RAW" }
          Size = [uint64]$v.Size
          Free = [uint64]$v.SizeRemaining
          DriveType = "$($v.DriveType)"
          Health = "$($v.HealthStatus)"
        }
      }
    }
  }
  [PSCustomObject]@{
    Number = [uint32]$d.Number
    Name = "$($d.FriendlyName)"
    Bus = "$($d.BusType)"
    Style = "$($d.PartitionStyle)"
    Health = "$($d.HealthStatus)"
    Size = [uint64]$d.Size
    IsSystem = [bool]$d.IsSystem
    IsBoot = [bool]$d.IsBoot
    Volumes = $vols
  }
}
if ($disks) { $disks | ConvertTo-Json -Compress -Depth 4 } else { '[]' }
"#;

    let output = Command::new("powershell.exe")
        .args(["-NoProfile", "-NonInteractive", "-Command", ps])
        .creation_flags(CREATE_NO_WINDOW)
        .output();

    let Ok(out) = output else {
        return DisksReport { disks: Vec::new() };
    };
    let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if stdout.is_empty() {
        return DisksReport { disks: Vec::new() };
    }

    let raw_disks: Vec<RawDisk> = if stdout.starts_with('[') {
        serde_json::from_str(&stdout).unwrap_or_default()
    } else if stdout.starts_with('{') {
        serde_json::from_str::<RawDisk>(&stdout)
            .map(|d| vec![d])
            .unwrap_or_default()
    } else {
        Vec::new()
    };

    let mut disks = Vec::new();
    for rd in raw_disks {
        let mut volumes = Vec::new();
        if let Some(val) = rd.volumes {
            let raw_vols: Vec<RawVolume> = if val.is_array() {
                serde_json::from_value(val).unwrap_or_default()
            } else if val.is_object() {
                serde_json::from_value::<RawVolume>(val)
                    .map(|v| vec![v])
                    .unwrap_or_default()
            } else {
                Vec::new()
            };
            for rv in raw_vols {
                volumes.push(VolumeEntry {
                    letter: rv.letter.unwrap_or_default(),
                    label: rv.label.unwrap_or_default(),
                    fs_type: rv.fs.unwrap_or_else(|| "RAW".into()),
                    total_bytes: rv.size.unwrap_or(0),
                    free_bytes: rv.free.unwrap_or(0),
                    drive_type: rv.drive_type.unwrap_or_default(),
                    health: rv.health.unwrap_or_else(|| "Healthy".into()),
                });
            }
        }

        let bus = rd.bus.unwrap_or_else(|| "Desconhecido".into());
        let has_c_drive = volumes.iter().any(|v| v.letter.eq_ignore_ascii_case("C:"));
        let is_system = rd.is_system.unwrap_or(false) || rd.is_boot.unwrap_or(false) || has_c_drive;
        let bus_low = bus.to_lowercase();
        let is_virtual = bus_low.contains("virtual") || bus_low.contains("file backed");
        let is_removable = !is_system
            && (bus_low.contains("usb")
                || bus_low.contains("sd")
                || bus_low.contains("mmc")
                || volumes.iter().any(|v| v.drive_type.eq_ignore_ascii_case("Removable")));

        disks.push(PhysicalDiskInfo {
            number: rd.number,
            friendly_name: rd
                .name
                .filter(|s| !s.trim().is_empty())
                .unwrap_or_else(|| format!("Disco {}", rd.number)),
            bus_type: bus,
            partition_style: rd.style.unwrap_or_else(|| "--".into()),
            health_status: rd.health.unwrap_or_else(|| "Healthy".into()),
            size_bytes: rd.size.unwrap_or(0),
            is_system,
            is_removable,
            is_virtual,
            volumes,
        });
    }

    DisksReport { disks }
}

pub fn pick_image_file_dialog() -> Option<PathBuf> {
    let ps = r#"
Add-Type -AssemblyName System.Windows.Forms
$dlg = New-Object System.Windows.Forms.OpenFileDialog
$dlg.Title = "Selecionar imagem de disco (.iso, .img, .vhd, .vhdx)"
$dlg.Filter = "Imagens de Disco (*.iso;*.img;*.vhd;*.vhdx)|*.iso;*.img;*.vhd;*.vhdx|Todos os arquivos (*.*)|*.*"
if ($dlg.ShowDialog() -eq [System.Windows.Forms.DialogResult]::OK) { $dlg.FileName }
"#;
    let out = Command::new("powershell.exe")
        .args(["-NoProfile", "-STA", "-Command", ps])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .ok()?;
    let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if s.is_empty() {
        None
    } else {
        Some(PathBuf::from(s))
    }
}

pub fn spawn_mount_image(image_path: PathBuf, ctx: egui::Context) -> Receiver<DiskActionResult> {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let escaped = image_path.to_string_lossy().replace('\'', "''");
        let ps = format!(
            "$img = Mount-DiskImage -ImagePath '{}' -PassThru -ErrorAction Stop; $vol = $img | Get-Volume; if ($vol -and $vol.DriveLetter) {{ \"$($vol.DriveLetter):\\\" }} else {{ 'OK' }}",
            escaped
        );
        let res = match Command::new("powershell.exe")
            .args(["-NoProfile", "-NonInteractive", "-Command", &ps])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
        {
            Ok(out) if out.status.success() => {
                let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
                let open_dir = if s.ends_with(":\\") {
                    Some(PathBuf::from(&s))
                } else {
                    None
                };
                DiskActionResult {
                    message: format!("Imagem montada com sucesso ({}).", s),
                    is_error: false,
                    open_dir,
                }
            }
            Ok(out) => DiskActionResult {
                message: format!(
                    "Erro ao montar imagem: {}",
                    String::from_utf8_lossy(&out.stderr).trim()
                ),
                is_error: true,
                open_dir: None,
            },
            Err(e) => DiskActionResult {
                message: format!("Falha ao executar PowerShell: {}", e),
                is_error: true,
                open_dir: None,
            },
        };
        let _ = tx.send(res);
        ctx.request_repaint();
    });
    rx
}

pub fn spawn_eject_volume(letter: String, ctx: egui::Context) -> Receiver<DiskActionResult> {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let drive_clean = letter.trim_end_matches('\\').trim_end_matches(':');
        let ps = format!(
            r#"
$vol = Get-Volume -DriveLetter '{0}' -ErrorAction SilentlyContinue
if ($vol -and $vol.DriveType -eq 'CD-ROM') {{
  Get-DiskImage -DevicePath "\\.\{0}:" -ErrorAction SilentlyContinue | Dismount-DiskImage -ErrorAction SilentlyContinue
}}
$eject = New-Object -ComObject Shell.Application
$eject.Namespace(17).ParseName('{0}:').InvokeVerb('Eject')
Start-Sleep -Milliseconds 600
"#,
            drive_clean
        );
        let res = match Command::new("powershell.exe")
            .args(["-NoProfile", "-NonInteractive", "-Command", &ps])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
        {
            Ok(out) if out.status.success() => DiskActionResult {
                message: format!("Unidade {}: ejetada / desmontada com segurança.", drive_clean),
                is_error: false,
                open_dir: None,
            },
            Ok(out) => DiskActionResult {
                message: format!(
                    "Não foi possível ejetar {}:: {}",
                    drive_clean,
                    String::from_utf8_lossy(&out.stderr).trim()
                ),
                is_error: true,
                open_dir: None,
            },
            Err(e) => DiskActionResult {
                message: format!("Erro ao ejetar: {}", e),
                is_error: true,
                open_dir: None,
            },
        };
        let _ = tx.send(res);
        ctx.request_repaint();
    });
    rx
}

pub fn spawn_rename_volume(
    letter: String,
    new_label: String,
    ctx: egui::Context,
) -> Receiver<DiskActionResult> {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let dl = letter.trim_end_matches('\\').trim_end_matches(':');
        let safe_label = new_label.trim().replace('\'', "''");
        let ps = format!(
            "Set-Volume -DriveLetter '{}' -NewFileSystemLabel '{}' -ErrorAction Stop",
            dl, safe_label
        );
        let res = match Command::new("powershell.exe")
            .args(["-NoProfile", "-NonInteractive", "-Command", &ps])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
        {
            Ok(out) if out.status.success() => DiskActionResult {
                message: format!("Volume {}: renomeado para \"{}\".", dl, new_label.trim()),
                is_error: false,
                open_dir: None,
            },
            Ok(_) => {
                // Retry elevated via UAC
                let elev = run_elevated_ps(&ps);
                match elev {
                    Ok(()) => DiskActionResult {
                        message: format!("Volume {}: renomeado para \"{}\".", dl, new_label.trim()),
                        is_error: false,
                        open_dir: None,
                    },
                    Err(e) => DiskActionResult {
                        message: e,
                        is_error: true,
                        open_dir: None,
                    },
                }
            }
            Err(e) => DiskActionResult {
                message: format!("Erro ao renomear: {}", e),
                is_error: true,
                open_dir: None,
            },
        };
        let _ = tx.send(res);
        ctx.request_repaint();
    });
    rx
}

pub fn spawn_repair_volume(letter: String, ctx: egui::Context) -> Receiver<DiskActionResult> {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let dl = letter.trim_end_matches('\\').trim_end_matches(':');
        let ps = format!(
            "chkdsk {}: /f; Write-Host ''; Read-Host 'Pressione Enter para fechar'",
            dl
        );
        let res = match run_elevated_ps_visible(&ps) {
            Ok(()) => DiskActionResult {
                message: format!("Verificação e reparo iniciados na unidade {}:", dl),
                is_error: false,
                open_dir: None,
            },
            Err(e) => DiskActionResult {
                message: e,
                is_error: true,
                open_dir: None,
            },
        };
        let _ = tx.send(res);
        ctx.request_repaint();
    });
    rx
}

pub fn spawn_diskpart_format(draft: FormatDraft, ctx: egui::Context) -> Receiver<DiskActionResult> {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let clean_label: String = draft
            .label
            .chars()
            .filter(|c| c.is_alphanumeric() || *c == ' ' || *c == '_' || *c == '-')
            .take(11)
            .collect();
        let label_final = if clean_label.trim().is_empty() {
            "EXTERNO".to_string()
        } else {
            clean_label.trim().to_string()
        };
        let quick_flag = if draft.quick { " quick" } else { "" };
        let fs_str = draft.fs.as_str().to_lowercase();
        let scheme_cmd = match draft.scheme {
            PartitionScheme::Gpt => "convert gpt",
            PartitionScheme::Mbr => "convert mbr",
        };

        let script = if draft.diskpart_clean {
            format!(
                "select disk {}\r\nclean\r\n{}\r\ncreate partition primary\r\nformat fs={} label=\"{}\"{}\r\nassign\r\nexit\r\n",
                draft.disk_number, scheme_cmd, fs_str, label_final, quick_flag
            )
        } else {
            format!(
                "select disk {}\r\nselect partition 1\r\nformat fs={} label=\"{}\"{}\r\nassign\r\nexit\r\n",
                draft.disk_number, fs_str, label_final, quick_flag
            )
        };

        let script_path = std::env::temp_dir().join("aether_diskpart_format.txt");
        if let Err(e) = fs::write(&script_path, script) {
            let _ = tx.send(DiskActionResult {
                message: format!("Erro ao criar script DiskPart: {}", e),
                is_error: true,
                open_dir: None,
            });
            ctx.request_repaint();
            return;
        }

        let ps = format!(
            "diskpart /s '{}'",
            script_path.to_string_lossy().replace('\'', "''")
        );
        let res = match run_elevated_ps(&ps) {
            Ok(()) => DiskActionResult {
                message: format!(
                    "Disco {} ({}) formatado em {} com sucesso!",
                    draft.disk_number,
                    label_final,
                    draft.fs.as_str()
                ),
                is_error: false,
                open_dir: None,
            },
            Err(e) => DiskActionResult {
                message: e,
                is_error: true,
                open_dir: None,
            },
        };
        let _ = fs::remove_file(&script_path);
        let _ = tx.send(res);
        ctx.request_repaint();
    });
    rx
}

pub fn spawn_create_vhdx(
    out_path: PathBuf,
    size_gb: u32,
    fs: FormatFs,
    ctx: egui::Context,
) -> Receiver<DiskActionResult> {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let size_mb = (size_gb.max(1) as u64) * 1024;
        let path_str = out_path.to_string_lossy().to_string();
        let script = format!(
            "create vdisk file=\"{}\" maximum={} type=expandable\r\nselect vdisk file=\"{}\"\r\nattach vdisk\r\ncreate partition primary\r\nformat fs={} label=\"DiscoVirtual\" quick\r\nassign\r\nexit\r\n",
            path_str,
            size_mb,
            path_str,
            fs.as_str().to_lowercase()
        );
        let script_path = std::env::temp_dir().join("aether_create_vhdx.txt");
        if let Err(e) = fs::write(&script_path, script) {
            let _ = tx.send(DiskActionResult {
                message: format!("Erro ao preparar VHDX: {}", e),
                is_error: true,
                open_dir: None,
            });
            ctx.request_repaint();
            return;
        }
        let ps = format!(
            "diskpart /s '{}'",
            script_path.to_string_lossy().replace('\'', "''")
        );
        let res = match run_elevated_ps(&ps) {
            Ok(()) => DiskActionResult {
                message: format!(
                    "Imagem virtual ({} GB) criada e montada em \"{}\".",
                    size_gb,
                    Path::new(&path_str)
                        .file_name()
                        .and_then(|n| n.to_str())
                        .unwrap_or("VHDX")
                ),
                is_error: false,
                open_dir: None,
            },
            Err(e) => DiskActionResult {
                message: e,
                is_error: true,
                open_dir: None,
            },
        };
        let _ = fs::remove_file(&script_path);
        let _ = tx.send(res);
        ctx.request_repaint();
    });
    rx
}

fn run_elevated_ps(inner_ps: &str) -> Result<(), String> {
    let escaped = inner_ps.replace('\'', "''");
    let wrapper = format!(
        "$p = Start-Process powershell.exe -ArgumentList '-NoProfile -ExecutionPolicy Bypass -Command {}' -Verb RunAs -WindowStyle Hidden -Wait -PassThru; exit $p.ExitCode",
        escaped
    );
    let out = Command::new("powershell.exe")
        .args(["-NoProfile", "-NonInteractive", "-Command", &wrapper])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map_err(|e| format!("Falha ao solicitar permissão de administrador: {}", e))?;
    if out.status.success() {
        Ok(())
    } else {
        Err("Operação cancelada ou sem permissão de administrador.".into())
    }
}

fn run_elevated_ps_visible(inner_ps: &str) -> Result<(), String> {
    let escaped = inner_ps.replace('\'', "''");
    let wrapper = format!(
        "Start-Process powershell.exe -ArgumentList '-NoProfile -ExecutionPolicy Bypass -Command {}' -Verb RunAs",
        escaped
    );
    let out = Command::new("powershell.exe")
        .args(["-NoProfile", "-NonInteractive", "-Command", &wrapper])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map_err(|e| format!("Falha ao abrir processo elevado: {}", e))?;
    if out.status.success() {
        Ok(())
    } else {
        Err("Permissão de administrador negada ou cancelada.".into())
    }
}
