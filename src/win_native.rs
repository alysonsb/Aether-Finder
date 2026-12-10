use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Debug, Clone)]
pub struct DriveInfo {
    pub path: PathBuf,
    pub label: String,
    pub letter: String,
    pub total_bytes: u64,
    pub free_bytes: u64,
}

impl DriveInfo {
    pub fn used_fraction(&self) -> f32 {
        if self.total_bytes == 0 {
            return 0.0;
        }
        let used = self.total_bytes.saturating_sub(self.free_bytes);
        (used as f64 / self.total_bytes as f64) as f32
    }
}

#[cfg(windows)]
pub fn list_drives() -> Vec<DriveInfo> {
    use std::ffi::OsString;
    use std::os::windows::ffi::OsStringExt;
    use windows::core::PCWSTR;
    use windows::Win32::Storage::FileSystem::{
        GetDiskFreeSpaceExW, GetLogicalDrives, GetVolumeInformationW,
    };

    let mut drives = Vec::new();
    let bitmask = unsafe { GetLogicalDrives() };

    for i in 0..26u8 {
        if (bitmask & (1 << i)) == 0 {
            continue;
        }
        let letter_char = (b'A' + i) as char;
        let root_str = format!("{}:\\", letter_char);
        let wide: Vec<u16> = root_str.encode_utf16().chain(std::iter::once(0)).collect();

        let mut free_available = 0u64;
        let mut total_bytes = 0u64;
        let mut total_free = 0u64;
        let _ = unsafe {
            GetDiskFreeSpaceExW(
                PCWSTR(wide.as_ptr()),
                Some(&mut free_available),
                Some(&mut total_bytes),
                Some(&mut total_free),
            )
        };

        let mut vol_name = [0u16; 260];
        let mut label = String::new();
        let ok = unsafe {
            GetVolumeInformationW(
                PCWSTR(wide.as_ptr()),
                Some(&mut vol_name),
                None,
                None,
                None,
                None,
            )
        };
        if ok.is_ok() {
            let len = vol_name.iter().position(|&c| c == 0).unwrap_or(0);
            if len > 0 {
                label = OsString::from_wide(&vol_name[..len])
                    .to_string_lossy()
                    .to_string();
            }
        }
        if label.is_empty() {
            label = if letter_char == 'C' {
                "Windows".to_string()
            } else {
                "Disco Local".to_string()
            };
        }

        drives.push(DriveInfo {
            path: PathBuf::from(&root_str),
            label,
            letter: format!("{}:", letter_char),
            total_bytes,
            free_bytes: free_available,
        });
    }

    drives
}

#[cfg(not(windows))]
pub fn list_drives() -> Vec<DriveInfo> {
    vec![DriveInfo {
        path: PathBuf::from("/"),
        label: "Sistema".to_string(),
        letter: "/".to_string(),
        total_bytes: 0,
        free_bytes: 0,
    }]
}

#[cfg(windows)]
pub fn is_hidden_file(path: &Path) -> bool {
    use std::os::windows::fs::MetadataExt;
    const FILE_ATTRIBUTE_HIDDEN: u32 = 0x2;
    const FILE_ATTRIBUTE_SYSTEM: u32 = 0x4;

    if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
        if name.starts_with('.') {
            return true;
        }
    }
    if let Ok(meta) = std::fs::metadata(path) {
        let attrs = meta.file_attributes();
        return (attrs & (FILE_ATTRIBUTE_HIDDEN | FILE_ATTRIBUTE_SYSTEM)) != 0;
    }
    false
}

#[cfg(not(windows))]
pub fn is_hidden_file(path: &Path) -> bool {
    path.file_name()
        .and_then(|n| n.to_str())
        .map(|n| n.starts_with('.'))
        .unwrap_or(false)
}

#[cfg(windows)]
pub fn apply_dwm_window_style(hwnd_isize: isize, dark_mode: bool) {
    use std::ffi::c_void;
    use windows::Win32::Foundation::HWND;
    use windows::Win32::Graphics::Dwm::{
        DwmSetWindowAttribute, DWMWINDOWATTRIBUTE, DWMWA_USE_IMMERSIVE_DARK_MODE,
        DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND,
    };

    let hwnd = HWND(hwnd_isize as *mut c_void);
    let dark: i32 = if dark_mode { 1 } else { 0 };
    let round: i32 = DWMWCP_ROUND.0;
    // DWMWA_SYSTEMBACKDROP_TYPE (38): 2 = Mica (MainWindow), 3 = Acrylic (TransientWindow)
    let backdrop_type: i32 = 2;

    unsafe {
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_USE_IMMERSIVE_DARK_MODE,
            &dark as *const i32 as *const c_void,
            std::mem::size_of::<i32>() as u32,
        );
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_WINDOW_CORNER_PREFERENCE,
            &round as *const i32 as *const c_void,
            std::mem::size_of::<i32>() as u32,
        );
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWINDOWATTRIBUTE(38),
            &backdrop_type as *const i32 as *const c_void,
            std::mem::size_of::<i32>() as u32,
        );
    }
}

/// Generates a crisp 64x64 macOS Finder-inspired rounded blue app icon for the Taskbar & Alt+Tab.
pub fn build_app_icon() -> egui::IconData {
    let size = 64usize;
    let mut rgba = vec![0u8; size * size * 4];
    let radius = 14.0_f32;
    let max_coord = (size - 1) as f32;

    for y in 0..size {
        for x in 0..size {
            let fx = x as f32;
            let fy = y as f32;

            // Signed distance to rounded rectangle
            let cx = fx - max_coord * 0.5;
            let cy = fy - max_coord * 0.5;
            let half = max_coord * 0.5 - 2.0;
            let qx = cx.abs() - (half - radius);
            let qy = cy.abs() - (half - radius);
            let dist = (qx.max(0.0).hypot(qy.max(0.0))) + qx.max(qy).min(0.0) - radius;

            if dist > 1.0 {
                continue;
            }
            let alpha = ((1.0 - dist).clamp(0.0, 1.0) * 255.0) as u8;

            // Two-tone macOS Finder gradient (left bright sky blue, right deeper sapphire blue)
            let t = fy / max_coord;
            let is_right = fx > (size as f32 * 0.50 + (fy - 32.0) * 0.08);
            let (mut r, mut g, mut b) = if is_right {
                (
                    (20.0 + t * 18.0) as u8,
                    (115.0 + t * 25.0) as u8,
                    (235.0 - t * 15.0) as u8,
                )
            } else {
                (
                    (66.0 + t * 24.0) as u8,
                    (178.0 + t * 26.0) as u8,
                    (255.0 - t * 5.0) as u8,
                )
            };

            // Minimalist white smile & eyes inspired by Finder
            let left_eye = (fx - 21.0).hypot(fy - 24.0) < 3.0;
            let right_eye = (fx - 43.0).hypot(fy - 24.0) < 3.0;
            let smile_dist = ((fx - 32.0).hypot(fy - 32.0) - 13.5).abs();
            let smile = fy > 36.0 && fy < 49.0 && (fx - 32.0).abs() < 14.0 && smile_dist < 2.2;

            if left_eye || right_eye || smile {
                r = 250;
                g = 252;
                b = 255;
            }

            let idx = (y * size + x) * 4;
            rgba[idx] = r;
            rgba[idx + 1] = g;
            rgba[idx + 2] = b;
            rgba[idx + 3] = alpha;
        }
    }

    egui::IconData {
        rgba,
        width: size as u32,
        height: size as u32,
    }
}

#[cfg(not(windows))]
pub fn apply_dwm_window_style(_hwnd_isize: isize, _dark_mode: bool) {}

/// Clips the frameless Aether Finder window to true macOS 16px rounded corners.
#[cfg(windows)]
pub fn apply_window_round_corners(hwnd_isize: isize, width_px: i32, height_px: i32, radius_px: i32) {
    use std::ffi::c_void;
    use windows::Win32::Foundation::HWND;
    use windows::Win32::Graphics::Gdi::{CreateRoundRectRgn, SetWindowRgn};

    let hwnd = HWND(hwnd_isize as *mut c_void);
    unsafe {
        let rgn = CreateRoundRectRgn(0, 0, width_px + 1, height_px + 1, radius_px, radius_px);
        if !rgn.is_invalid() {
            let _ = SetWindowRgn(hwnd, rgn, true);
        }
    }
}

#[cfg(not(windows))]
pub fn apply_window_round_corners(_hwnd_isize: isize, _width_px: i32, _height_px: i32, _radius_px: i32) {}

#[cfg(windows)]
pub fn clear_window_round_corners(hwnd_isize: isize) {
    use std::ffi::c_void;
    use windows::Win32::Foundation::HWND;
    use windows::Win32::Graphics::Gdi::{SetWindowRgn, HRGN};

    unsafe {
        let _ = SetWindowRgn(HWND(hwnd_isize as *mut c_void), HRGN::default(), true);
    }
}

#[cfg(not(windows))]
pub fn clear_window_round_corners(_hwnd_isize: isize) {}

pub fn open_with_default_app(path: &Path) -> Result<(), String> {
    open::that(path).map_err(|e| format!("Erro ao abrir arquivo: {}", e))
}

pub fn open_in_terminal(dir: &Path) {
    let target = if dir.is_dir() {
        dir.to_path_buf()
    } else {
        dir.parent().unwrap_or(dir).to_path_buf()
    };

    #[cfg(windows)]
    {
        // Try Windows Terminal first, fallback to PowerShell
        let wt = Command::new("wt").arg("-d").arg(&target).spawn();
        if wt.is_err() {
            let _ = Command::new("powershell")
                .args(["-NoExit", "-Command", &format!("Set-Location -LiteralPath '{}'", target.display())])
                .spawn();
        }
    }
}

pub fn reveal_in_windows_explorer(path: &Path) {
    #[cfg(windows)]
    {
        let _ = Command::new("explorer.exe")
            .arg(format!("/select,{}", path.display()))
            .spawn();
    }
}

/// Registers Aether Finder as the default folder handler (HKCU) cleanly without any keyboard hook.
pub fn enable_aether_as_default_explorer() -> Result<(), String> {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;

        let exe = std::env::current_exe()
            .map_err(|e| format!("Não foi possível localizar o executável: {}", e))?;
        let exe_str = exe.to_string_lossy().replace('\'', "''");

        let ps = format!(
            r#"
$cmd = '"{0}" "%1"'
New-Item -Path 'HKCU:\Software\Classes\Folder\shell\open\command' -Force | Out-Null
Set-ItemProperty -Path 'HKCU:\Software\Classes\Folder\shell\open\command' -Name '(Default)' -Value $cmd
Set-ItemProperty -Path 'HKCU:\Software\Classes\Folder\shell\open\command' -Name 'DelegateExecute' -Value ''
"#,
            exe_str
        );

        let out = Command::new("powershell.exe")
            .args(["-NoProfile", "-NonInteractive", "-Command", &ps])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
            .map_err(|e| format!("Erro ao atualizar o Registro: {}", e))?;

        if !out.status.success() {
            return Err(format!(
                "Falha ao gravar no Registro: {}",
                String::from_utf8_lossy(&out.stderr).trim()
            ));
        }
        Ok(())
    }
    #[cfg(not(windows))]
    Ok(())
}

/// Removes Aether Finder from the Windows Registry (HKCU & HKLM if installed for all users)
/// and restores the native Windows Explorer as default.
pub fn restore_windows_explorer_default() -> Result<(), String> {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;

        let ps_hkcu = r#"
Remove-Item -Path 'HKCU:\Software\Classes\Folder\shell\open\command' -Recurse -Force -ErrorAction SilentlyContinue
Remove-Item -Path 'HKCU:\Software\Classes\Directory\shell\open\command' -Recurse -Force -ErrorAction SilentlyContinue
$hasHklm = Test-Path 'HKLM:\Software\Classes\Folder\shell\open\command'
if ($hasHklm) {
  $cur = (Get-ItemProperty -Path 'HKLM:\Software\Classes\Folder\shell\open\command' -ErrorAction SilentlyContinue).'(default)'
  if ($cur -and $cur -like '*aether-finder*') { Write-Output 'NEED_ADMIN' }
}
"#;

        let out = Command::new("powershell.exe")
            .args(["-NoProfile", "-NonInteractive", "-Command", ps_hkcu])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
            .map_err(|e| format!("Erro ao limpar Registro: {}", e))?;

        let stdout = String::from_utf8_lossy(&out.stdout);
        if stdout.contains("NEED_ADMIN") {
            let ps_hklm = r#"
$cur = (Get-ItemProperty -Path 'HKLM:\Software\Classes\Folder\shell\open\command' -ErrorAction SilentlyContinue).'(default)'
if ($cur -and $cur -like '*aether-finder*') {
  Remove-ItemProperty -Path 'HKLM:\Software\Classes\Folder\shell\open\command' -Name 'DelegateExecute' -ErrorAction SilentlyContinue
  Set-ItemProperty -Path 'HKLM:\Software\Classes\Folder\shell\open\command' -Name '(Default)' -Value '%SystemRoot%\Explorer.exe /idlist,%I,%L'
}
"#;
            let escaped = ps_hklm.replace('\'', "''");
            let wrapper = format!(
                "$p = Start-Process powershell.exe -ArgumentList '-NoProfile -ExecutionPolicy Bypass -Command {}' -Verb RunAs -WindowStyle Hidden -Wait -PassThru; exit $p.ExitCode",
                escaped
            );
            let _ = Command::new("powershell.exe")
                .args(["-NoProfile", "-NonInteractive", "-Command", &wrapper])
                .creation_flags(CREATE_NO_WINDOW)
                .output();
        }
        Ok(())
    }
    #[cfg(not(windows))]
    Ok(())
}
