<div align="center">

<img src="assets/aether-logo.png" alt="Aether Finder Logo" width="88" height="88" />

# ✨ Aether Finder

### A blazing-fast, GPU-accelerated, macOS-inspired file explorer for Windows — written 100% in Rust 🦀

**🇺🇸 English** | **[🇧🇷 Português](README.pt-BR.md)**

<br />

[![Rust](https://img.shields.io/badge/Rust-100%25%20Native-orange?style=for-the-badge&logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![Windows](https://img.shields.io/badge/Windows-10%20%2F%2011%20x64-0078D6?style=for-the-badge&logo=windows11&logoColor=white)](https://www.microsoft.com/windows)
[![Performance](https://img.shields.io/badge/GPU-60%2B%20FPS-7c6efa?style=for-the-badge&logo=opengl&logoColor=white)](#)
[![Size](https://img.shields.io/badge/Binary-~6%20MB%20Standalone-2ecc71?style=for-the-badge)](#)
[![License](https://img.shields.io/badge/License-MIT-blue?style=for-the-badge)](LICENSE)

<br />

[📸 Screenshots](#-screenshots) •
[✨ Features](#-key-features) •
[⚡ Comparison](#-aether-finder-vs-windows-explorer) •
[⬇️ Installation](#️-installation) •
[⌨️ Shortcuts](#️-keyboard-shortcuts) •
[🛠️ Build](#️-build-from-source)

</div>

---

## 📸 Screenshots

<div align="center">

### 🗂️ 3D Folder Grid View — Floating Sidebar, Multi-Pane Layouts & Custom Accent Colors
<img src="assets/screenshots/explorer-grid.jpg" alt="Aether Finder — 3D Folder Grid View" width="100%" />

<br /><br />

<table>
  <tr>
    <td align="center" width="50%">
      <b>🧹 Smart Clean + Expandable C: Storage Breakdown</b><br /><br />
      <img src="assets/screenshots/smart-clean.jpg" alt="Smart Clean" width="100%" />
    </td>
    <td align="center" width="50%">
      <b>📦 Installed Apps & Packages (Windows, WinGet, pip, Cargo, npm)</b><br /><br />
      <img src="assets/screenshots/installed.jpg" alt="Installed Packages" width="100%" />
    </td>
  </tr>
  <tr>
    <td align="center" width="50%">
      <b>💾 Disk Utility (DiskPart, ISO Mount & VHDX Creator)</b><br /><br />
      <img src="assets/screenshots/disk-utility.png" alt="Disk Utility" width="100%" />
    </td>
    <td align="center" width="50%">
      <b>♻️ File Recovery (Recycle Bin Restore + Deep Scan)</b><br /><br />
      <img src="assets/screenshots/recovery.png" alt="File Recovery" width="100%" />
    </td>
  </tr>
</table>

<br />

### ⚙️ Settings — Auto OS Language, Themes, 8 Accent Colors, Tags & Windows Integration
<img src="assets/screenshots/settings.png" alt="Aether Finder Settings" width="420" />

</div>

---

## ✨ Key Features

<table>
  <tr>
    <td width="50%" valign="top">

### 🚀 Navigation & Multitasking
- 🗂️ **3 View Modes:** **Grid** (3D folders + file preview cards), modern **List** with clickable column sorting, and resizable **Miller Columns**.
- 🪟 **Multi-Pane Layouts:** open **1, 2, 3 (Master + 2 Stacked)**, or **4 panes (2×2)** in one window with draggable dividers, `Tab` focus switching, and `F5`/`F6` quick Copy/Move between panes.
- 📑 **Multi-Tab Browsing** (`Ctrl+T` / `Ctrl+W`) plus instant filtering & recursive background search (`Ctrl+F`).
- 👁️ **Quick Look (`Space`):** instant preview for images (smooth continuous `Ctrl+Scroll` zoom) and syntax-highlighted source code.
- 🖱️ **Real Drag & Drop:** lift and drag the actual 3D folder across panes, tabs, or sidebar favorites (`Ctrl+Drag` to copy).
- 📦 **Built-in 7-Zip Menu:** right-click to *Extract here*, *Extract to `<folder>/`*, *Open in 7-Zip*, or *Compress to `.zip` / `.7z`* asynchronously (with automatic fallback to built-in Windows `tar.exe`).

    </td>
    <td width="50%" valign="top">

### 🎨 Design & Personalization
- 🌍 **Auto OS Language:** automatically detects your Windows language (**English** or **Português**), with live switching in Settings.
- 🌗 **Dark & Light Themes** with true Win32 rounded window corners and floating glass-card sidebar.
- 🎨 **8 Accent Colors:** *Violet, Blue, Cyan, Green, Orange, Pink, Red, and Graphite* — dynamically updates 3D folders, pills, toggles, and progress bars live.
- 🏷️ **Customizable Color Tags:** rename, recolor, create unlimited custom tags, and filter files by tag.
- ⚙️ **Persistent Settings (`Ctrl+,`):** hidden files (`Ctrl+H`), file extensions, folders-first sorting, default view, and 1-click Windows Explorer restore.

### 🛠️ Built-in Power Tools
- 🧹 **Free Up Space (Smart Clean):** scans temp files, dev caches (`npm`, `pip`, `Cargo`, `Gradle`, `NuGet`), installers, and large files — plus an **expandable `C:` storage breakdown** with 1-click *Open Folder*.
- 📦 **Installed:** unified inventory of Windows Registry apps + `WinGet`, `npm`, `pip`, and `Cargo` packages with segmented storage bar, sorting, and direct folder access.
- 💾 **Disk Utility:** inspect internal & external drives, 1-click safe **DiskPart** formatting for USB/external drives (strictly blocks system drive `C:`), mount `.iso`/`.img`/`.vhdx`, create `.vhdx` virtual disks, repair, and safely eject.
- ♻️ **File Recovery:** parses `$Recycle.Bin` (`$I`/`$R`) metadata for 1-click restore to original path + Microsoft **Windows File Recovery (`winfr`)** deep scan integration.

    </td>
  </tr>
</table>

---

## ⚡ Aether Finder vs Windows Explorer

| Feature | ✨ Aether Finder | 📁 Windows Explorer |
| --- | :---: | :---: |
| Native GPU rendering (Rust + OpenGL) | ✅ | ❌ |
| Multi-Pane Split Layouts (2, 3 & 4 folders) | ✅ | ❌ |
| macOS-style Miller Columns | ✅ | ❌ |
| Quick Look (`Space`) with zoom & syntax highlighting | ✅ | ❌ |
| Customizable Color Tags | ✅ | ❌ |
| 8 Live Accent Colors for 3D Folders & UI | ✅ | ❌ |
| Smart Clean + Expandable `C:` Storage Map | ✅ | ❌ |
| Installed Apps & Dev Packages (`WinGet`/`npm`/`pip`/`Cargo`) | ✅ | ❌ |
| Disk Utility (DiskPart + ISO Mount + VHDX) | ✅ | ❌ |
| Deleted File Recovery | ✅ | ❌ |
| Built-in 7-Zip Context Menu | ✅ | ⚠️ Partial |

---

## ⬇️ Installation

1. Download **`AetherFinder-Setup.exe`** from the **[Releases](../../releases)** tab.
2. Run the installer and choose:
   - 👤 **Current user only** *(no Admin required)* or 👥 **All users** *(requests Administrator)*;
   - 📁 Your preferred installation folder;
   - ☑️ *(Optional)* Set **Aether Finder** as the default handler when opening folders.
3. Want to switch back to Windows Explorer anytime? Open **⚙️ Settings (`Ctrl+,`) → Restore Windows Explorer** or uninstall normally from Windows Settings.

> **🛡️ Antivirus Note:** As an independent open-source project without a paid commercial EV Code Signing certificate, some antivirus suites may show a preventive warning on first run. All source code is open and auditable — you can also build it yourself from source below.

---

## ⌨️ Keyboard Shortcuts

| Shortcut | Action |
| :---: | --- |
| `Space` | 👁️ Quick Look (instant preview) |
| `Ctrl + T` / `Ctrl + W` | 📑 New tab / Close tab |
| `Ctrl + F` | 🔍 Focus search |
| `Ctrl + L` | 🧭 Type folder path directly |
| `Ctrl + H` | 👻 Toggle hidden files & folders |
| `Ctrl + Shift + N` | 📁 Create new folder |
| `Ctrl + ,` | ⚙️ Open Settings |
| `F2` | ✏️ Rename selected item |
| `Tab` | 🪟 Switch active pane (Multi-Pane mode) |
| `F5` / `F6` | 📋 Copy / Move to next pane (Multi-Pane mode) |
| `Alt + ←` / `Alt + →` | ◀️ Back / ▶️ Forward in history |
| `Ctrl + Alt + E` | ⚡ Launch Aether Finder (via installed shortcut) |

---

## 🛠️ Build from Source

### Prerequisites
- **Windows 10 or 11 (x64)**
- **Rust** (`rustup` with `stable-x86_64-pc-windows-gnu` or `msvc` toolchain)
- *(Optional)* **Inno Setup 6** to package the Windows installer

```powershell
# 1. Build standalone release binary (~6 MB)
cargo build --release --bin aether-finder

# Output: target\release\aether-finder.exe
```

```powershell
# 2. (Optional) Build AetherFinder-Setup.exe installer
& "C:\Program Files (x86)\Inno Setup 6\ISCC.exe" installer\AetherFinder.iss

# Output: dist\AetherFinder-Setup.exe
```

---

## 🧩 Project Architecture

```text
aether-finder/
├── assets/
│   ├── aether.ico           # Multi-resolution icon (16/32/48/256px)
│   ├── aether-logo.png      # README hero logo
│   └── screenshots/         # Full-window app screenshots
├── installer/
│   └── AetherFinder.iss     # Inno Setup 6 installer script (EN + PT-BR)
└── src/
    ├── main.rs              # Entrypoint & GPU window setup
    ├── i18n.rs              # Auto Windows locale detection (EN / PT-BR)
    ├── state.rs             # Global state, tabs, multi-panes & history
    ├── config.rs            # JSON persistence (%APPDATA%\aether-finder\config.json)
    ├── theme.rs             # Dark/Light palettes + dynamic accent colors
    ├── fs_engine.rs         # Directory listing, sorting, recursive search & async copy
    ├── watcher.rs           # Real-time directory watcher
    ├── preview.rs           # Async thumbnail cache & Quick Look loader
    ├── icons.rs             # Vector icons & 3D folders
    ├── archive.rs           # 7-Zip integration + native tar.exe fallback
    ├── cleaner.rs           # Smart Clean scanner & C: storage breakdown
    ├── installed.rs         # Windows Registry / WinGet / npm / pip / Cargo scanner
    ├── disks.rs             # Disk Utility (DiskPart, ISO, VHDX)
    ├── recovery.rs          # Recycle Bin ($I/$R) parser & winfr deep scan
    ├── win_native.rs        # Win32 DWM, rounded corners & Registry helpers
    └── ui/                  # Modular UI (views, sidebar, titlebar, modals & tools)
```

---

## 📄 License

Distributed under the **[MIT License](LICENSE)**. Feel free to use, fork, contribute, and share!

<div align="center">
  <br />
  <sub>Built with 🦀 Rust and ❤️ to make Windows faster and cleaner.</sub>
</div>
