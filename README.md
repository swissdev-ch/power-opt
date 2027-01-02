<p align="center">
  <img src="./assets/poweropt-logo.svg" alt="PowerOpt Logo" width="120" />
</p>

# PowerOpt

🌐 **Official Website:** **[power-opt.web.app](https://power-opt.web.app)**

Ultra-lightweight, **native Rust + Win32** Windows 11 power & display utility for **any laptop or desktop** (LCD, Mini-LED, OLED, SDR & HDR displays). Switch display refresh rates, HDR, power plans, CPU Turbo Boost, max CPU state, brightness, transparency, and Windows Battery Saver — with **zero runtime dependencies** (`+crt-static`), **~470 KB** binary size, **~2–5 MB RAM**, zero background services, and zero polling timers.

## Download & Install

Visit **[power-opt.web.app](https://power-opt.web.app)** or download directly from **[GitHub Releases](https://github.com/swissdev-ch/power-opt/releases/latest)** (built transparently via GitHub Actions with `SHA256SUMS.txt`):

- **Windows 11 x64 Installer (Intel & AMD):** `PowerOpt-Setup-v2.2.0-win-x64.exe`
- **Windows 11 ARM64 Installer (Snapdragon / ARM):** `PowerOpt-Setup-v2.2.0-win-arm64.exe`
- **Portable ZIPs:** `PowerOpt-v2.2.0-portable-win-x64.zip` & `PowerOpt-v2.2.0-portable-win-arm64.zip`

Each installer installs cleanly to `C:\Program Files\PowerOpt` with a Start Menu entry, optional silent tray autostart, and a clean Windows uninstaller — **zero extra runtimes required** (no .NET, no WebView2, no VC++ Redistributable).

> **Note on Windows SmartScreen:** Because PowerOpt is an unsigned binary, Windows Defender SmartScreen may show *"Windows protected your PC"* on first launch. Click **More info → Run anyway**, verify the file against `SHA256SUMS.txt`, or inspect the source & [GitHub Actions workflow](.github/workflows/release.yml) and build from source below.

## Features

- **Pure Native Rust + Win32:** Statically linked C runtime (`+crt-static`), ~470 KB standalone `.exe`, ~2–5 MB idle RAM in the system tray (`K32EmptyWorkingSet`), instant startup (< 30 ms), 0% idle CPU.
- **Minimal Dark UI:** Double-buffered `#000000` monochrome native Win32 UI with dark-mode dropdowns, resizable/maximizable window, Per-Monitor V2 DPI scaling, pure black Windows 11 title bar, and zero animations.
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
- **Smart Dock Charge Hold / Bypass Protection (Optional, Multi-Vendor):**
  - Event-driven dock detection (**AC power + external display** via `WM_POWERBROADCAST`, `WM_DISPLAYCHANGE`, `WM_DEVICECHANGE` — **0% idle CPU**, zero polling loops) that prevents unnecessary charging to 100% while docked: charges normally below the threshold (default **80%**), then switches to **Hold / Bypass** or an **80% limit** (or holds immediately at the current percentage if already ≥ 80% on Hold-capable hardware), and automatically restores **Normal (100%)** charging when undocked.
  - **Strict True-Bypass Verification & Battery-Protection Fail-Safe:** After a single short EC settle check (~3.5 s, zero timers afterwards), PowerOpt verifies zero charge/discharge current via native Windows `IOCTL_BATTERY_QUERY_STATUS` (`!BATTERY_CHARGING`, `!BATTERY_DISCHARGING`, `Rate ≈ 0 mW`) plus optional WMI readback and watches for AC drain or micro-cycling. If true bypass cannot be verified or unsafe oscillation occurs, PowerOpt **immediately reverts to Normal charging**, disables and greys out the toggle, and displays the exact reason.
  - **Automatic Hardware & Elevation Fallback:** Unsupported hardware, battery-less desktops, or non-elevated sessions (when OEM WMI/IOCTL access requires Admin rights) cleanly disable and grey out the toggle with a clear inline notice — never forcing permanent elevation on the tray app.
- **Native System-Tray & Autostart:**
  - Reliable `WM_SYSCOMMAND` (`SC_MINIMIZE`) minimize-to-tray, optional close-to-tray, right-click mode switcher, and `--minimized` autostart toggle.
- **Built-in System Scanner & Rollback (Defender-Protected):**
  - Scans dispensable OEM/telemetry/updater services with automatic JSON backups and a PowerShell rollback script (`%LocalAppData%\PowerOptimisation\Backups`).
  - **Hard Safety Guard:** Microsoft Defender / Windows Security (`WinDefend`, `WdNisSvc`, `MDCoreSvc`, `SecurityHealthService`, etc.) is strictly excluded and can never be modified.

## Smart Dock Charge Hold — Supported Vendors & Fail-Safe (EN / DE)

| Vendor / Hersteller | Hardware Interface | Behavior when Docked ≥ 80% |
| --- | --- | --- |
| **HP** *(OmniBook, EliteBook, Envy, Pavilion, Omen)* | `root\WMI` → `hpqBIntM` (`hpqBIOSInt4`/`0`, `SECU`, `0x2B`: `0x0500` Hold / `0x0000` Normal) | **Exact Hold / Bypass** (holds at current %, e.g. 88%) |
| **ASUS** *(Zenbook, Vivobook, ROG, TUF)* | Native `\\.\ATKACPI` IOCTL (`0x00120057`) / fallback `root\WMI` `AsusAtkWmi_WMNB` | **Percent Limit** (e.g. 80% / 100%) |
| **Lenovo** *(ThinkPad, IdeaPad, Yoga, Legion)* | Native `\\.\EnergyDrv` Conservation IOCTL / `root\WMI` `Lenovo_SetBiosSetting` | **Conservation / Hold** |
| **Dell** *(Latitude, XPS, Inspiron, Precision)* | `root\dcim\sysman` → `DCIM_BIOSService` (`PrimaryBattChargeCfg`) | **Custom Percent Limit** (e.g. 80% / Standard) |
| **Acer / MSI / Other** *(Best-Effort)* | `root\WMI` → `BatteryControl` / ACPI charge-control classes | **Best-Effort Limit** (auto-disabled if unavailable) |

> **Deutsch (Kurzübersicht – Smart Dock Charge Hold):** Optionales, rein event-gesteuertes Feature (0 % Idle-CPU, keine dauerhaften Timer). Hängt der Laptop am Netzteil **und** an mindestens einem externen Monitor, stoppt PowerOpt das Laden ab dem konfigurierten Limit (Standard 80 %) bzw. hält den aktuellen Akkustand sofort per EC-Hold (z. B. bei 88 % auf HP) und schaltet beim Abdocken automatisch zurück auf normales Laden (100 %). Nach dem Umschalten prüft PowerOpt einmalig über `IOCTL_BATTERY_QUERY_STATUS`, ob wirklich **echter Bypass (~0 mW, kein Laden/Entladen, kein Micro-Cycling)** aktiv ist. Schlägt die Prüfung fehl, fehlen Administratorrechte oder wird die Hardware nicht unterstützt, schaltet PowerOpt zum Akkuschutz sofort auf Normal zurück und graut den Toggle samt klarem Hinweis aus.

## Build from Source

Requires the [Rust toolchain](https://rustup.rs/) (Windows MSVC or GNU target):

```powershell
cd poweropt-rs
cargo build --release --target x86_64-pc-windows-msvc
# or for ARM64:
cargo build --release --target aarch64-pc-windows-msvc
```

To build the Windows installers (`C:\Program Files\PowerOpt`), compile `installer\PowerOpt.iss` with [Inno Setup 6](https://jrsoftware.org/isinfo.php).

## Built With

Developed with the assistance of **Google Antigravity**.

## Contact & License

- **Contact:** [swissdev.ch@gmail.com](mailto:swissdev.ch@gmail.com)
- **License:** **PowerOpt Source-Available Personal License** — see [LICENSE](LICENSE). You may view the source code and modify/build PowerOpt strictly for your own personal use; redistribution, republishing, and commercial use are prohibited without prior written permission.
