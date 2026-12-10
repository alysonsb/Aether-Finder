use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Debug, Clone, Copy)]
pub struct ScreenMetrics {
    pub width: f32,
    pub height: f32,
}

#[cfg(windows)]
pub fn primary_screen_metrics() -> ScreenMetrics {
    use windows::Win32::UI::WindowsAndMessaging::{GetSystemMetrics, SM_CXSCREEN, SM_CYSCREEN};
    unsafe {
        let w = GetSystemMetrics(SM_CXSCREEN).max(1024) as f32;
        let h = GetSystemMetrics(SM_CYSCREEN).max(600) as f32;
        ScreenMetrics {
            width: w,
            height: h,
        }
    }
}

#[cfg(not(windows))]
pub fn primary_screen_metrics() -> ScreenMetrics {
    ScreenMetrics {
        width: 1920.0,
        height: 1080.0,
    }
}

/// Hides or shows the native Windows Taskbar safely (restored automatically on exit).
#[cfg(windows)]
pub fn set_windows_taskbar_visible(visible: bool) {
    use windows::core::PCWSTR;
    use windows::Win32::UI::WindowsAndMessaging::{FindWindowW, ShowWindow, SW_HIDE, SW_SHOW};

    let cmd = if visible { SW_SHOW } else { SW_HIDE };
    for class in ["Shell_TrayWnd", "Shell_SecondaryTrayWnd"] {
        let wide: Vec<u16> = class.encode_utf16().chain(std::iter::once(0)).collect();
        unsafe {
            if let Ok(hwnd) = FindWindowW(PCWSTR(wide.as_ptr()), PCWSTR::null()) {
                if !hwnd.0.is_null() {
                    let _ = ShowWindow(hwnd, cmd);
                }
            }
        }
    }
}

#[cfg(not(windows))]
pub fn set_windows_taskbar_visible(_visible: bool) {}

/// Clips a frameless Win32 window to a pixel-perfect rounded rectangle (eliminates black OpenGL corners).
#[cfg(windows)]
pub fn apply_rounded_window_region(title: &str, width_px: i32, height_px: i32, radius_px: i32) {
    use windows::core::PCWSTR;
    use windows::Win32::Graphics::Gdi::{CreateRoundRectRgn, SetWindowRgn};
    use windows::Win32::UI::WindowsAndMessaging::FindWindowW;

    let wide: Vec<u16> = title.encode_utf16().chain(std::iter::once(0)).collect();
    unsafe {
        if let Ok(hwnd) = FindWindowW(PCWSTR::null(), PCWSTR(wide.as_ptr())) {
            if !hwnd.0.is_null() {
                let rgn = CreateRoundRectRgn(0, 0, width_px + 1, height_px + 1, radius_px, radius_px);
                if !rgn.is_invalid() {
                    let _ = SetWindowRgn(hwnd, rgn, true);
                }
            }
        }
    }
}

#[cfg(not(windows))]
pub fn apply_rounded_window_region(_title: &str, _width_px: i32, _height_px: i32, _radius_px: i32) {}

/// Enables Windows 11 Acrylic / Liquid Glass blur + rounded corners on the main WinGlass Dock HWND.
#[cfg(windows)]
pub fn apply_liquid_glass_style(hwnd_isize: isize, width_px: i32, height_px: i32, radius_px: i32) {
    use std::ffi::c_void;
    use windows::Win32::Foundation::HWND;
    use windows::Win32::Graphics::Dwm::{
        DwmSetWindowAttribute, DWMWINDOWATTRIBUTE, DWMWA_USE_IMMERSIVE_DARK_MODE,
        DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND,
    };
    use windows::Win32::Graphics::Gdi::{CreateRoundRectRgn, SetWindowRgn};

    let hwnd = HWND(hwnd_isize as *mut c_void);
    let dark: i32 = 1;
    let round: i32 = DWMWCP_ROUND.0;
    // 3 = DWMSBT_TRANSIENTWINDOW (Windows 11 Acrylic Glass backdrop)
    let acrylic: i32 = 3;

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
            &acrylic as *const i32 as *const c_void,
            std::mem::size_of::<i32>() as u32,
        );
        let rgn = CreateRoundRectRgn(0, 0, width_px + 1, height_px + 1, radius_px, radius_px);
        if !rgn.is_invalid() {
            let _ = SetWindowRgn(hwnd, rgn, true);
        }
    }
}

#[cfg(not(windows))]
pub fn apply_liquid_glass_style(
    _hwnd_isize: isize,
    _width_px: i32,
    _height_px: i32,
    _radius_px: i32,
) {
}

#[cfg(windows)]
pub fn move_hwnd_no_activate(hwnd_isize: isize, x_px: i32, y_px: i32) {
    use std::ffi::c_void;
    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::WindowsAndMessaging::{
        SetWindowPos, HWND_TOPMOST, SWP_NOACTIVATE, SWP_NOSIZE,
    };
    unsafe {
        let _ = SetWindowPos(
            HWND(hwnd_isize as *mut c_void),
            HWND_TOPMOST,
            x_px,
            y_px,
            0,
            0,
            SWP_NOSIZE | SWP_NOACTIVATE,
        );
    }
}

#[cfg(not(windows))]
pub fn move_hwnd_no_activate(_hwnd_isize: isize, _x_px: i32, _y_px: i32) {}

/// Global cursor position in physical screen pixels (works even when Dock is slid off-screen).
#[cfg(windows)]
pub fn cursor_pos_px() -> (i32, i32) {
    use windows::Win32::Foundation::POINT;
    use windows::Win32::UI::WindowsAndMessaging::GetCursorPos;
    let mut pt = POINT::default();
    unsafe {
        if GetCursorPos(&mut pt).is_ok() {
            return (pt.x, pt.y);
        }
    }
    (0, 0)
}

#[cfg(not(windows))]
pub fn cursor_pos_px() -> (i32, i32) {
    (0, 0)
}

/// Returns true if the active foreground window is maximized or overlaps the bottom Dock zone.
#[cfg(windows)]
pub fn foreground_overlaps_dock(screen_h_px: i32, dock_zone_px: i32) -> bool {
    use windows::Win32::Foundation::RECT;
    use windows::Win32::UI::WindowsAndMessaging::{
        GetClassNameW, GetForegroundWindow, GetWindowRect, GetWindowTextW, IsIconic, IsZoomed,
    };

    unsafe {
        let fg = GetForegroundWindow();
        if fg.0.is_null() || IsIconic(fg).as_bool() {
            return false;
        }
        // Ignore Desktop (Progman / WorkerW) and our own Aether windows
        let mut class_buf = [0u16; 64];
        let clen = GetClassNameW(fg, &mut class_buf) as usize;
        if clen > 0 {
            let cls = String::from_utf16_lossy(&class_buf[..clen]);
            if cls == "Progman" || cls == "WorkerW" || cls == "Shell_TrayWnd" {
                return false;
            }
        }
        let mut title_buf = [0u16; 64];
        let tlen = GetWindowTextW(fg, &mut title_buf) as usize;
        if tlen > 0 {
            let title = String::from_utf16_lossy(&title_buf[..tlen]);
            if title == "Aether Shell"
                || title == "Aether Dock"
                || title == "Aether Menu"
                || title == "Spotlight"
            {
                return false;
            }
        }

        if IsZoomed(fg).as_bool() {
            return true;
        }
        let mut rc = RECT::default();
        if GetWindowRect(fg, &mut rc).is_ok() {
            let w = rc.right - rc.left;
            let h = rc.bottom - rc.top;
            if w > 200 && h > 200 && rc.bottom > screen_h_px - dock_zone_px {
                return true;
            }
        }
    }
    false
}

#[cfg(not(windows))]
pub fn foreground_overlaps_dock(_screen_h_px: i32, _dock_zone_px: i32) -> bool {
    false
}

/// Moves a frameless window smoothly via Win32 SetWindowPos without stealing focus.
#[cfg(windows)]
pub fn move_window_no_activate(title: &str, x_px: i32, y_px: i32) {
    use windows::core::PCWSTR;
    use windows::Win32::UI::WindowsAndMessaging::{
        FindWindowW, SetWindowPos, HWND_TOPMOST, SWP_NOACTIVATE, SWP_NOSIZE,
    };

    let wide: Vec<u16> = title.encode_utf16().chain(std::iter::once(0)).collect();
    unsafe {
        if let Ok(hwnd) = FindWindowW(PCWSTR::null(), PCWSTR(wide.as_ptr())) {
            if !hwnd.0.is_null() {
                let _ = SetWindowPos(
                    hwnd,
                    HWND_TOPMOST,
                    x_px,
                    y_px,
                    0,
                    0,
                    SWP_NOSIZE | SWP_NOACTIVATE,
                );
            }
        }
    }
}

#[cfg(not(windows))]
pub fn move_window_no_activate(_title: &str, _x_px: i32, _y_px: i32) {}

#[derive(Debug, Clone)]
pub struct OpenAppWindow {
    pub hwnd: isize,
    pub title: String,
    pub exe_name: String,
    pub friendly_name: String,
    pub is_minimized: bool,
}

fn friendly_app_name(exe_lower: &str, fallback_title: &str) -> String {
    match exe_lower {
        "aether-finder.exe" => "Aether Finder".into(),
        "chrome.exe" => "Google Chrome".into(),
        "msedge.exe" => "Microsoft Edge".into(),
        "brave.exe" => "Brave".into(),
        "firefox.exe" => "Firefox".into(),
        "code.exe" => "VS Code".into(),
        "windowsterminal.exe" => "Terminal".into(),
        "powershell.exe" | "pwsh.exe" => "PowerShell".into(),
        "notepad.exe" => "Notas".into(),
        "calculatorapp.exe" => "Calculadora".into(),
        "discord.exe" => "Discord".into(),
        "spotify.exe" => "Spotify".into(),
        "whatsapp.exe" => "WhatsApp".into(),
        "telegram.exe" => "Telegram".into(),
        "steam.exe" => "Steam".into(),
        "explorer.exe" => "Explorer".into(),
        "taskmgr.exe" => "Gerenciador de Tarefas".into(),
        _ => {
            let stem = exe_lower.trim_end_matches(".exe");
            if stem.is_empty() {
                fallback_title.chars().take(18).collect()
            } else {
                let mut chars = stem.chars();
                match chars.next() {
                    Some(c) => format!("{}{}", c.to_uppercase(), chars.as_str()),
                    None => fallback_title.to_string(),
                }
            }
        }
    }
}

#[cfg(windows)]
fn process_exe_map() -> std::collections::HashMap<u32, String> {
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W,
        TH32CS_SNAPPROCESS,
    };

    let mut map = std::collections::HashMap::new();
    unsafe {
        if let Ok(snap) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) {
            let mut entry = PROCESSENTRY32W::default();
            entry.dwSize = std::mem::size_of::<PROCESSENTRY32W>() as u32;
            if Process32FirstW(snap, &mut entry).is_ok() {
                loop {
                    let len = entry
                        .szExeFile
                        .iter()
                        .position(|&c| c == 0)
                        .unwrap_or(entry.szExeFile.len());
                    let name = String::from_utf16_lossy(&entry.szExeFile[..len]).to_lowercase();
                    if !name.is_empty() {
                        map.insert(entry.th32ProcessID, name);
                    }
                    if Process32NextW(snap, &mut entry).is_err() {
                        break;
                    }
                }
            }
            let _ = CloseHandle(snap);
        }
    }
    map
}

/// Lists all real visible/minimized top-level application windows (deduplicated by process).
#[cfg(windows)]
pub fn list_open_app_windows() -> Vec<OpenAppWindow> {
    use windows::Win32::Foundation::{BOOL, HWND, LPARAM, RECT};
    use windows::Win32::UI::WindowsAndMessaging::{
        EnumWindows, GetClassNameW, GetWindow, GetWindowLongW, GetWindowRect, GetWindowTextW,
        GetWindowThreadProcessId, IsIconic, IsWindowVisible, GWL_EXSTYLE, GW_OWNER,
        WS_EX_TOOLWINDOW,
    };

    let proc_map = process_exe_map();

    struct Ctx {
        proc_map: std::collections::HashMap<u32, String>,
        seen_exes: HashSet<String>,
        out: Vec<OpenAppWindow>,
    }

    unsafe extern "system" fn cb(hwnd: HWND, lparam: LPARAM) -> BOOL {
        let ctx = &mut *(lparam.0 as *mut Ctx);
        if !IsWindowVisible(hwnd).as_bool() {
            return BOOL(1);
        }
        let ex_style = GetWindowLongW(hwnd, GWL_EXSTYLE) as u32;
        if (ex_style & WS_EX_TOOLWINDOW.0) != 0 {
            return BOOL(1);
        }
        if let Ok(owner) = GetWindow(hwnd, GW_OWNER) {
            if !owner.0.is_null() {
                return BOOL(1);
            }
        }
        let mut title_buf = [0u16; 128];
        let tlen = GetWindowTextW(hwnd, &mut title_buf) as usize;
        if tlen == 0 {
            return BOOL(1);
        }
        let title = String::from_utf16_lossy(&title_buf[..tlen]);
        if title == "Aether Shell"
            || title == "Aether Dock"
            || title == "Aether Menu"
            || title == "Spotlight"
            || title == "Program Manager"
        {
            return BOOL(1);
        }

        let mut cls_buf = [0u16; 64];
        let clen = GetClassNameW(hwnd, &mut cls_buf) as usize;
        if clen > 0 {
            let cls = String::from_utf16_lossy(&cls_buf[..clen]);
            if cls == "Progman"
                || cls == "WorkerW"
                || cls == "Shell_TrayWnd"
                || cls == "Windows.UI.Core.CoreWindow"
            {
                return BOOL(1);
            }
        }

        let is_min = IsIconic(hwnd).as_bool();
        if !is_min {
            let mut rc = RECT::default();
            if GetWindowRect(hwnd, &mut rc).is_ok() {
                if (rc.right - rc.left) < 120 || (rc.bottom - rc.top) < 80 {
                    return BOOL(1);
                }
            }
        }

        let mut pid = 0u32;
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
        let exe_name = ctx.proc_map.get(&pid).cloned().unwrap_or_default();
        if exe_name.is_empty()
            || exe_name == "aether-shell.exe"
            || exe_name == "applicationframehost.exe"
            || exe_name == "textinputhost.exe"
            || exe_name == "shellexperiencehost.exe"
            || exe_name == "searchhost.exe"
        {
            return BOOL(1);
        }

        if ctx.seen_exes.insert(exe_name.clone()) {
            let friendly_name = friendly_app_name(&exe_name, &title);
            ctx.out.push(OpenAppWindow {
                hwnd: hwnd.0 as isize,
                title,
                exe_name,
                friendly_name,
                is_minimized: is_min,
            });
        }
        BOOL(1)
    }

    let mut ctx = Ctx {
        proc_map,
        seen_exes: HashSet::new(),
        out: Vec::new(),
    };
    unsafe {
        let _ = EnumWindows(Some(cb), LPARAM(&mut ctx as *mut Ctx as isize));
    }
    ctx.out
}

#[cfg(not(windows))]
pub fn list_open_app_windows() -> Vec<OpenAppWindow> {
    Vec::new()
}

/// Returns the currently focused non-Aether app window for macOS dynamic Top Bar menus.
#[cfg(windows)]
pub fn active_foreground_app() -> Option<OpenAppWindow> {
    use windows::Win32::UI::WindowsAndMessaging::{
        GetClassNameW, GetForegroundWindow, GetWindowTextW, GetWindowThreadProcessId, IsIconic,
    };

    unsafe {
        let fg = GetForegroundWindow();
        if fg.0.is_null() {
            return None;
        }
        let mut cls_buf = [0u16; 64];
        let clen = GetClassNameW(fg, &mut cls_buf) as usize;
        if clen > 0 {
            let cls = String::from_utf16_lossy(&cls_buf[..clen]);
            if cls == "Progman" || cls == "WorkerW" || cls == "Shell_TrayWnd" {
                return None;
            }
        }
        let mut title_buf = [0u16; 128];
        let tlen = GetWindowTextW(fg, &mut title_buf) as usize;
        let title = if tlen > 0 {
            String::from_utf16_lossy(&title_buf[..tlen])
        } else {
            String::new()
        };
        if title == "Aether Shell"
            || title == "Aether Dock"
            || title == "Aether Menu"
            || title == "Spotlight"
        {
            return None;
        }

        let mut pid = 0u32;
        GetWindowThreadProcessId(fg, Some(&mut pid));
        let proc_map = process_exe_map();
        let exe_name = proc_map.get(&pid).cloned().unwrap_or_default();
        if exe_name.is_empty() || exe_name == "aether-shell.exe" {
            return None;
        }

        Some(OpenAppWindow {
            hwnd: fg.0 as isize,
            friendly_name: friendly_app_name(&exe_name, &title),
            title,
            exe_name,
            is_minimized: IsIconic(fg).as_bool(),
        })
    }
}

#[cfg(not(windows))]
pub fn active_foreground_app() -> Option<OpenAppWindow> {
    None
}

#[cfg(windows)]
pub fn toggle_hwnd_window(hwnd_isize: isize) {
    use std::ffi::c_void;
    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::WindowsAndMessaging::{
        GetForegroundWindow, IsIconic, SetForegroundWindow, ShowWindow, SW_MINIMIZE, SW_RESTORE,
        SW_SHOW,
    };

    let hwnd = HWND(hwnd_isize as *mut c_void);
    unsafe {
        if IsIconic(hwnd).as_bool() {
            let _ = ShowWindow(hwnd, SW_RESTORE);
            let _ = SetForegroundWindow(hwnd);
        } else if GetForegroundWindow() == hwnd {
            let _ = ShowWindow(hwnd, SW_MINIMIZE);
        } else {
            let _ = ShowWindow(hwnd, SW_SHOW);
            let _ = SetForegroundWindow(hwnd);
        }
    }
}

#[cfg(not(windows))]
pub fn toggle_hwnd_window(_hwnd_isize: isize) {}

#[cfg(windows)]
pub fn focus_hwnd_window(hwnd_isize: isize) {
    use std::ffi::c_void;
    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::WindowsAndMessaging::{
        IsIconic, SetForegroundWindow, ShowWindow, SW_RESTORE, SW_SHOW,
    };
    let hwnd = HWND(hwnd_isize as *mut c_void);
    unsafe {
        if IsIconic(hwnd).as_bool() {
            let _ = ShowWindow(hwnd, SW_RESTORE);
        } else {
            let _ = ShowWindow(hwnd, SW_SHOW);
        }
        let _ = SetForegroundWindow(hwnd);
    }
}

#[cfg(not(windows))]
pub fn focus_hwnd_window(_hwnd_isize: isize) {}

#[cfg(windows)]
pub fn minimize_hwnd_window(hwnd_isize: isize) {
    use std::ffi::c_void;
    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::WindowsAndMessaging::{ShowWindow, SW_MINIMIZE};
    unsafe {
        let _ = ShowWindow(HWND(hwnd_isize as *mut c_void), SW_MINIMIZE);
    }
}

#[cfg(not(windows))]
pub fn minimize_hwnd_window(_hwnd_isize: isize) {}

#[cfg(windows)]
pub fn toggle_maximize_hwnd_window(hwnd_isize: isize) {
    use std::ffi::c_void;
    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::WindowsAndMessaging::{
        IsZoomed, SetForegroundWindow, ShowWindow, SW_MAXIMIZE, SW_RESTORE,
    };
    let hwnd = HWND(hwnd_isize as *mut c_void);
    unsafe {
        if IsZoomed(hwnd).as_bool() {
            let _ = ShowWindow(hwnd, SW_RESTORE);
        } else {
            let _ = ShowWindow(hwnd, SW_MAXIMIZE);
        }
        let _ = SetForegroundWindow(hwnd);
    }
}

#[cfg(not(windows))]
pub fn toggle_maximize_hwnd_window(_hwnd_isize: isize) {}

#[cfg(windows)]
pub fn close_hwnd_window(hwnd_isize: isize) {
    use std::ffi::c_void;
    use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
    use windows::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_CLOSE};
    unsafe {
        let _ = PostMessageW(HWND(hwnd_isize as *mut c_void), WM_CLOSE, WPARAM(0), LPARAM(0));
    }
}

#[cfg(not(windows))]
pub fn close_hwnd_window(_hwnd_isize: isize) {}

/// Registers the Top Bar as an official Windows AppBar so maximized windows start BELOW it!
#[cfg(windows)]
pub fn register_top_appbar(hwnd_isize: isize, width_px: i32, height_px: i32) -> bool {
    use std::ffi::c_void;
    use windows::Win32::Foundation::{HWND, RECT};
    use windows::Win32::UI::Shell::{
        SHAppBarMessage, ABE_TOP, ABM_NEW, ABM_QUERYPOS, ABM_SETPOS, APPBARDATA,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        SetWindowPos, HWND_TOPMOST, SWP_NOACTIVATE, SWP_SHOWWINDOW,
    };

    let hwnd = HWND(hwnd_isize as *mut c_void);
    let mut abd = APPBARDATA {
        cbSize: std::mem::size_of::<APPBARDATA>() as u32,
        hWnd: hwnd,
        uCallbackMessage: 0x0400 + 42, // WM_USER + 42
        uEdge: ABE_TOP,
        rc: RECT {
            left: 0,
            top: 0,
            right: width_px,
            bottom: height_px,
        },
        ..Default::default()
    };

    unsafe {
        if SHAppBarMessage(ABM_NEW, &mut abd) == 0 {
            return false;
        }
        SHAppBarMessage(ABM_QUERYPOS, &mut abd);
        abd.rc.left = 0;
        abd.rc.top = 0;
        abd.rc.right = width_px;
        abd.rc.bottom = height_px;
        SHAppBarMessage(ABM_SETPOS, &mut abd);
        let _ = SetWindowPos(
            hwnd,
            HWND_TOPMOST,
            abd.rc.left,
            abd.rc.top,
            abd.rc.right - abd.rc.left,
            abd.rc.bottom - abd.rc.top,
            SWP_NOACTIVATE | SWP_SHOWWINDOW,
        );
    }
    true
}

#[cfg(not(windows))]
pub fn register_top_appbar(_hwnd_isize: isize, _width_px: i32, _height_px: i32) -> bool {
    false
}

/// Unregisters the Top Bar AppBar on exit so Windows restores the full desktop work area.
#[cfg(windows)]
pub fn unregister_top_appbar(hwnd_isize: isize) {
    use std::ffi::c_void;
    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::Shell::{SHAppBarMessage, ABM_REMOVE, APPBARDATA};

    let mut abd = APPBARDATA {
        cbSize: std::mem::size_of::<APPBARDATA>() as u32,
        hWnd: HWND(hwnd_isize as *mut c_void),
        ..Default::default()
    };
    unsafe {
        SHAppBarMessage(ABM_REMOVE, &mut abd);
    }
}

#[cfg(not(windows))]
pub fn unregister_top_appbar(_hwnd_isize: isize) {}

/// Finds an open window belonging to `process_exe` (e.g. "chrome.exe") and toggles minimize/restore/focus!
/// Returns true if an existing window was found and toggled, false if the app should be launched.
#[cfg(windows)]
pub fn toggle_running_app_window(process_exe: &str) -> bool {
    use std::ffi::c_void;
    use windows::Win32::Foundation::{BOOL, CloseHandle, HWND, LPARAM};
    use windows::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W,
        TH32CS_SNAPPROCESS,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        EnumWindows, GetForegroundWindow, GetWindow, GetWindowLongW, GetWindowRect,
        GetWindowTextLengthW, GetWindowThreadProcessId, IsIconic, IsWindowVisible,
        SetForegroundWindow, ShowWindow, GWL_EXSTYLE, GW_OWNER, SW_MINIMIZE, SW_RESTORE, SW_SHOW,
        WS_EX_TOOLWINDOW,
    };
    use windows::Win32::Foundation::RECT;

    if process_exe.is_empty() {
        return false;
    }
    let target = process_exe.to_lowercase();
    let mut pids = HashSet::new();

    unsafe {
        if let Ok(snap) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) {
            let mut entry = PROCESSENTRY32W::default();
            entry.dwSize = std::mem::size_of::<PROCESSENTRY32W>() as u32;
            if Process32FirstW(snap, &mut entry).is_ok() {
                loop {
                    let len = entry
                        .szExeFile
                        .iter()
                        .position(|&c| c == 0)
                        .unwrap_or(entry.szExeFile.len());
                    let name = String::from_utf16_lossy(&entry.szExeFile[..len]).to_lowercase();
                    if name == target {
                        pids.insert(entry.th32ProcessID);
                    }
                    if Process32NextW(snap, &mut entry).is_err() {
                        break;
                    }
                }
            }
            let _ = CloseHandle(snap);
        }
    }

    if pids.is_empty() {
        return false;
    }

    struct EnumCtx {
        pids: HashSet<u32>,
        found: Option<HWND>,
    }

    unsafe extern "system" fn enum_cb(hwnd: HWND, lparam: LPARAM) -> BOOL {
        let ctx = &mut *(lparam.0 as *mut EnumCtx);
        if !IsWindowVisible(hwnd).as_bool() {
            return BOOL(1);
        }
        // Skip tool windows and owned popups
        let ex_style = GetWindowLongW(hwnd, GWL_EXSTYLE) as u32;
        if (ex_style & WS_EX_TOOLWINDOW.0) != 0 {
            return BOOL(1);
        }
        if let Ok(owner) = GetWindow(hwnd, GW_OWNER) {
            if !owner.0.is_null() {
                return BOOL(1);
            }
        }
        // Must have a non-empty window title (skips invisible helper windows!)
        if GetWindowTextLengthW(hwnd) <= 0 {
            return BOOL(1);
        }
        // Must either be minimized (iconic) or have real visible dimensions (> 80x80)
        if !IsIconic(hwnd).as_bool() {
            let mut rc = RECT::default();
            if GetWindowRect(hwnd, &mut rc).is_ok() {
                if (rc.right - rc.left) < 80 || (rc.bottom - rc.top) < 80 {
                    return BOOL(1);
                }
            }
        }
        let mut pid = 0u32;
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
        if ctx.pids.contains(&pid) {
            ctx.found = Some(hwnd);
            return BOOL(0);
        }
        BOOL(1)
    }

    let mut ctx = EnumCtx { pids, found: None };
    unsafe {
        let _ = EnumWindows(Some(enum_cb), LPARAM(&mut ctx as *mut EnumCtx as isize));
    }

    let Some(hwnd) = ctx.found else {
        return false;
    };

    unsafe {
        let is_minimized = IsIconic(hwnd).as_bool();
        let fg = GetForegroundWindow();
        if is_minimized {
            let _ = ShowWindow(hwnd, SW_RESTORE);
            let _ = SetForegroundWindow(hwnd);
        } else if fg == hwnd {
            let _ = ShowWindow(hwnd, SW_MINIMIZE);
        } else {
            let _ = ShowWindow(hwnd, SW_SHOW);
            let _ = SetForegroundWindow(hwnd);
        }
    }
    let _ = std::ptr::null::<c_void>();
    true
}

#[cfg(not(windows))]
pub fn toggle_running_app_window(_process_exe: &str) -> bool {
    false
}

#[derive(Debug, Clone, Copy, Default)]
pub struct SystemStats {
    pub cpu_percent: f32,
    pub ram_percent: f32,
    pub ram_used_gb: f32,
    pub ram_total_gb: f32,
}

pub struct CpuTracker {
    prev_idle: u64,
    prev_kernel: u64,
    prev_user: u64,
}

impl CpuTracker {
    pub fn new() -> Self {
        let mut s = Self {
            prev_idle: 0,
            prev_kernel: 0,
            prev_user: 0,
        };
        let _ = s.sample();
        s
    }

    #[cfg(windows)]
    pub fn sample(&mut self) -> SystemStats {
        use windows::Win32::Foundation::FILETIME;
        use windows::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
        use windows::Win32::System::Threading::GetSystemTimes;

        let mut idle = FILETIME::default();
        let mut kernel = FILETIME::default();
        let mut user = FILETIME::default();
        let mut cpu_percent = 0.0_f32;

        unsafe {
            if GetSystemTimes(Some(&mut idle), Some(&mut kernel), Some(&mut user)).is_ok() {
                let i = ((idle.dwHighDateTime as u64) << 32) | (idle.dwLowDateTime as u64);
                let k = ((kernel.dwHighDateTime as u64) << 32) | (kernel.dwLowDateTime as u64);
                let u = ((user.dwHighDateTime as u64) << 32) | (user.dwLowDateTime as u64);

                let di = i.saturating_sub(self.prev_idle);
                let dk = k.saturating_sub(self.prev_kernel);
                let du = u.saturating_sub(self.prev_user);
                let total = dk + du;
                if total > 0 && self.prev_kernel > 0 {
                    let busy = total.saturating_sub(di);
                    cpu_percent = ((busy as f64 / total as f64) * 100.0).clamp(0.0, 100.0) as f32;
                }
                self.prev_idle = i;
                self.prev_kernel = k;
                self.prev_user = u;
            }
        }

        let mut mem = MEMORYSTATUSEX::default();
        mem.dwLength = std::mem::size_of::<MEMORYSTATUSEX>() as u32;
        let mut ram_percent = 0.0_f32;
        let mut ram_used_gb = 0.0_f32;
        let mut ram_total_gb = 0.0_f32;

        unsafe {
            if GlobalMemoryStatusEx(&mut mem).is_ok() {
                ram_percent = mem.dwMemoryLoad as f32;
                let total = mem.ullTotalPhys as f64;
                let avail = mem.ullAvailPhys as f64;
                ram_total_gb = (total / (1024.0 * 1024.0 * 1024.0)) as f32;
                ram_used_gb = ((total - avail) / (1024.0 * 1024.0 * 1024.0)) as f32;
            }
        }

        SystemStats {
            cpu_percent,
            ram_percent,
            ram_used_gb,
            ram_total_gb,
        }
    }

    #[cfg(not(windows))]
    pub fn sample(&mut self) -> SystemStats {
        SystemStats::default()
    }
}

/// Returns lowercase executable names of currently running processes (for Dock running dots).
#[cfg(windows)]
pub fn running_process_names() -> HashSet<String> {
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W,
        TH32CS_SNAPPROCESS,
    };

    let mut set = HashSet::new();
    unsafe {
        let Ok(snap) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else {
            return set;
        };
        let mut entry = PROCESSENTRY32W::default();
        entry.dwSize = std::mem::size_of::<PROCESSENTRY32W>() as u32;
        if Process32FirstW(snap, &mut entry).is_ok() {
            loop {
                let len = entry
                    .szExeFile
                    .iter()
                    .position(|&c| c == 0)
                    .unwrap_or(entry.szExeFile.len());
                let name = String::from_utf16_lossy(&entry.szExeFile[..len]).to_lowercase();
                if !name.is_empty() {
                    set.insert(name);
                }
                if Process32NextW(snap, &mut entry).is_err() {
                    break;
                }
            }
        }
        let _ = CloseHandle(snap);
    }
    set
}

#[cfg(not(windows))]
pub fn running_process_names() -> HashSet<String> {
    HashSet::new()
}

pub fn aether_finder_exe() -> PathBuf {
    if let Ok(cur) = std::env::current_exe() {
        if let Some(dir) = cur.parent() {
            let sibling = dir.join("aether-finder.exe");
            if sibling.exists() {
                return sibling;
            }
        }
    }
    PathBuf::from("aether-finder.exe")
}

pub fn launch_aether_finder(dir: Option<&Path>) {
    let exe = aether_finder_exe();
    let mut cmd = Command::new(exe);
    if let Some(d) = dir {
        cmd.arg(d);
    }
    let _ = cmd.spawn();
}

pub fn launch_command(program: &str, args: &[&str]) {
    if program == "shell:RecycleBinFolder" {
        let _ = Command::new("explorer.exe")
            .arg("shell:RecycleBinFolder")
            .spawn();
        return;
    }
    if program == "wt.exe" {
        if Command::new("wt.exe").spawn().is_err() {
            let _ = Command::new("powershell.exe").spawn();
        }
        return;
    }
    if program.starts_with("ms-settings:") || program.ends_with(".lnk") {
        let _ = open::that(program);
        return;
    }
    let mut cmd = Command::new(program);
    cmd.args(args);
    if cmd.spawn().is_err() {
        let _ = open::that(program);
    }
}

#[derive(Debug, Clone)]
pub struct SpotlightApp {
    pub name: String,
    pub subtitle: String,
    pub target: String,
    pub is_folder: bool,
}

/// Scans Windows Start Menu shortcuts + built-in quick actions for instant Spotlight search.
pub fn scan_spotlight_apps() -> Vec<SpotlightApp> {
    let mut apps = Vec::new();
    let mut seen = HashSet::new();

    // Built-in quick shortcuts
    for (name, sub, target, is_folder) in [
        ("Aether Finder", "Gerenciador de Arquivos", "__AETHER_FINDER__", false),
        ("Terminal", "Windows Terminal / PowerShell", "wt.exe", false),
        ("Configurações", "Configurações do Windows", "ms-settings:", false),
        ("Gerenciador de Tarefas", "Sistema", "taskmgr.exe", false),
        ("Bloco de Notas", "Utilitário", "notepad.exe", false),
        ("Calculadora", "Utilitário", "calc.exe", false),
        ("Lixeira", "Sistema", "shell:RecycleBinFolder", false),
    ] {
        seen.insert(name.to_lowercase());
        apps.push(SpotlightApp {
            name: name.into(),
            subtitle: sub.into(),
            target: target.into(),
            is_folder,
        });
    }

    // Quick user folders (opened in Aether Finder)
    if let Some(p) = dirs::download_dir() {
        apps.push(SpotlightApp {
            name: "Downloads".into(),
            subtitle: "Abrir pasta no Aether Finder".into(),
            target: p.to_string_lossy().to_string(),
            is_folder: true,
        });
    }
    if let Some(p) = dirs::document_dir() {
        apps.push(SpotlightApp {
            name: "Documentos".into(),
            subtitle: "Abrir pasta no Aether Finder".into(),
            target: p.to_string_lossy().to_string(),
            is_folder: true,
        });
    }
    if let Some(p) = dirs::desktop_dir() {
        apps.push(SpotlightApp {
            name: "Mesa (Desktop)".into(),
            subtitle: "Abrir pasta no Aether Finder".into(),
            target: p.to_string_lossy().to_string(),
            is_folder: true,
        });
    }

    // Scan Start Menu .lnk files
    let mut roots = Vec::new();
    if let Ok(pd) = std::env::var("ProgramData") {
        roots.push(PathBuf::from(pd).join("Microsoft\\Windows\\Start Menu\\Programs"));
    }
    if let Ok(ad) = std::env::var("APPDATA") {
        roots.push(PathBuf::from(ad).join("Microsoft\\Windows\\Start Menu\\Programs"));
    }

    for root in roots {
        scan_lnk_recursive(&root, 0, &mut apps, &mut seen);
    }

    apps.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    apps
}

fn scan_lnk_recursive(
    dir: &Path,
    depth: usize,
    out: &mut Vec<SpotlightApp>,
    seen: &mut HashSet<String>,
) {
    if depth > 3 || out.len() > 400 {
        return;
    }
    let Ok(read) = std::fs::read_dir(dir) else {
        return;
    };
    for item in read.flatten() {
        let path = item.path();
        if path.is_dir() {
            scan_lnk_recursive(&path, depth + 1, out, seen);
        } else if path
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.eq_ignore_ascii_case("lnk"))
            .unwrap_or(false)
        {
            if let Some(stem) = path.file_stem().and_then(|s| s.to_str()) {
                let lower = stem.to_lowercase();
                if lower.contains("uninstall") || lower.contains("desinstalar") || seen.contains(&lower) {
                    continue;
                }
                seen.insert(lower);
                out.push(SpotlightApp {
                    name: stem.to_string(),
                    subtitle: "Aplicativo".into(),
                    target: path.to_string_lossy().to_string(),
                    is_folder: false,
                });
            }
        }
    }
}
