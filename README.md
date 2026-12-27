# PowerOpt

Ultra-lightweight, **native Rust + Win32** Windows 11 power & display utility for **any laptop or desktop** (LCD, Mini-LED, OLED, SDR & HDR displays). Switch display refresh rates, HDR, power plans, CPU Turbo Boost, max CPU state, brightness, transparency, and Windows Battery Saver — with **zero .NET or runtime dependencies**, **~2–5 MB RAM**, zero background services, and zero polling timers.

## Download & Install

Get the latest pre-built release from **[GitHub Releases](https://github.com/jbrunner-ch/power-opt/releases/latest)** (built transparently via GitHub Actions with `SHA256SUMS.txt`):

- **Windows Installer (Recommended):** `PowerOpt-Setup-v2.0.1-win-x64.exe` — installs to `C:\Program Files\PowerOpt`, creates a Start Menu shortcut, optional silent tray autostart, and a clean Windows uninstaller.
- **Portable ZIP:** `PowerOpt-v2.0.1-portable-win-x64.zip` — extract and run `PowerOpt.exe` (zero dependencies).

> **Note on Windows SmartScreen:** Because PowerOpt is an unsigned open-source binary, Windows Defender SmartScreen may show *"Windows protected your PC"* on first launch. Click **More info → Run anyway**, verify the file against `SHA256SUMS.txt`, or inspect the source & [GitHub Actions workflow](.github/workflows/release.yml) and build from source below.

## Features

- **Pure Native Rust + Win32:** Zero runtime dependencies (no `.NET`, no Electron, no WebView2), ~2–5 MB idle RAM in the system tray, instant startup, 0% idle CPU.
- **Minimal Dark UI:** Double-buffered `#000000` monochrome native Win32 UI with crisp Per-Monitor DPI scaling, pure black Windows 11 title bar, and zero animations.
- **5 Switchable States:**
  - **Eco Mode:** Maximum battery life (60 Hz, HDR off, Power Saver, Battery Saver on, CPU Turbo Boost off, Max CPU 70%, Transparency off).
  - **Entertainment:** Designed for streaming (Netflix, Disney+, YouTube, movies) — **HDR enabled** & 60 Hz for top screen quality while saving maximum CPU/fan power (Power Saver, CPU Boost off, Max CPU 70%).
  - **Balanced:** Display savings (60 Hz) paired with Balanced CPU performance and Battery Saver off.
  - **Performance:** High refresh rate (120 Hz+), High / Best Performance, full CPU boost, and Battery Saver off.
  - **Off (Windows Default):** Hands full control back to Windows defaults.
- **Universal Per-Mode Options & Customizable Profiles (JSON Export/Import):**
  - Customize every mode individually: **Refresh Rate** (auto-detected from your display), **HDR (On/Off/Unchanged)**, **Windows Power Plan / Overlay**, **Battery Saver**, **CPU Turbo Boost**, **Max CPU State (%)**, **Windows Transparency**, and optional **Display Brightness** (defaults to `Unchanged` so ambient light sensors remain untouched).
  - Built-in presets (*Default (Neutral)*, *Max Battery*, *Gaming / Docked*) plus duplicate, delete, export, and import.
- **Conflict-Free AC/DC Auto-Rules:**
  - Independent rules for unplugging (DC) and plugging in (AC), defaulting to **Off (Windows Default)** on fresh installs.
- **Native System-Tray & Autostart:**
  - Reliable `WM_SYSCOMMAND` (`SC_MINIMIZE`) minimize-to-tray with instant working-set memory trimming (`K32EmptyWorkingSet`), optional close-to-tray, right-click mode switcher, and `--minimized` autostart toggle.
- **Built-in System Scanner & Rollback (Defender-Protected):**
  - Scans dispensable OEM/telemetry/updater services with automatic JSON backups and a PowerShell rollback script (`%LocalAppData%\PowerOptimisation\Backups`).
  - **Hard Safety Guard:** Microsoft Defender / Windows Security (`WinDefend`, `WdNisSvc`, `MDCoreSvc`, `SecurityHealthService`, etc.) is strictly excluded and can never be modified.

## Build from Source

Requires the [Rust toolchain](https://rustup.rs/) (Windows MSVC or GNU target):

```powershell
cd poweropt-rs
cargo build --release
```

Output binary: `poweropt-rs\target\release\PowerOpt.exe`.

To build the Windows installer (`C:\Program Files\PowerOpt`), open `installer\PowerOpt.iss` with [Inno Setup 6](https://jrsoftware.org/isinfo.php) or run `ISCC.exe installer\PowerOpt.iss`.

## Built With

Developed with the assistance of **Google Antigravity**.

## License

MIT — see [LICENSE](LICENSE).
