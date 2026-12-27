# PowerOpt

Lightweight, minimalist Windows 11 power & display utility for **any laptop or desktop** (LCD, Mini-LED, OLED, SDR & HDR displays). Switch display refresh rates, HDR, power plans, CPU Turbo Boost, max CPU state, brightness, transparency, and Windows Battery Saver — with zero background services, zero polling timers, and fully customizable profiles.

## Download

Get the latest pre-built Windows binary from the **[GitHub Releases](https://github.com/jbrunner-ch/PowerOpt/releases/latest)** page:
1. Download `PowerOpt-v1.1.0-win-x64.zip` and extract it.
2. Run `PowerOpt.exe` (or `PowerOpt.exe --minimized` to start in the system tray).

## Features

- **Minimal Dark UI:** Clean, flat `#000000` monochrome interface without gradients, animations, or visual clutter.
- **Minimal Resource Footprint:** Pure WPF + native Win32 (`ChangeDisplaySettingsEx`, `DisplayConfig` HDR API, `GetSystemPowerStatus`, `WM_POWERBROADCAST`, `Shell_NotifyIconW`, `K32EmptyWorkingSet`) — no `System.Windows.Forms`, no `System.Drawing`, no background Windows service, no polling loops.
- **5 Switchable States:**
  - **Eco Mode:** Maximum battery life (e.g. 60 Hz, HDR off, Power Saver, Battery Saver on, CPU Turbo Boost off, Max CPU 70%, Transparency off).
  - **Entertainment:** Designed for streaming (Netflix, Disney+, YouTube, movies) — **HDR enabled** & 60 Hz for top screen quality while aggressively saving CPU/fan power (Power Saver, CPU Boost off, Max CPU 70%).
  - **Balanced:** Display savings (e.g. 60 Hz) paired with Balanced CPU performance and Battery Saver off.
  - **Performance:** High refresh rate (e.g. 120 Hz+), High / Best Performance, full CPU boost, and Battery Saver off.
  - **Off (Windows Default):** Hands full control back to Windows defaults.
- **Universal Per-Mode Options & Customizable Profiles (JSON Export/Import):**
  - Configure every mode individually: **Refresh Rate** (auto-detected from your display), **HDR (On/Off/Unchanged)**, **Windows Power Plan / Overlay**, **Battery Saver**, **CPU Turbo Boost**, **Max CPU State (%)**, **Windows Transparency**, and optional **Display Brightness** (defaults to `Unchanged` so ambient light sensors remain untouched).
  - Built-in presets (*Default (Neutral)*, *Max Battery*, *Gaming / Docked*) plus duplicate, rename, delete, export, and import.
- **Conflict-Free AC/DC Auto-Rules:**
  - Independent rules for unplugging (DC) and plugging in (AC), defaulting to **Off (Windows Default)** on fresh installs.
- **Native System-Tray & Autostart:**
  - Reliable `WM_SYSCOMMAND` (`SC_MINIMIZE`) minimize-to-tray, optional close-to-tray, right-click mode switcher, and `--minimized` autostart toggle.
- **Built-in System Scanner & Rollback (Defender-Protected):**
  - Scans dispensable OEM/telemetry/updater services and startup items with automatic JSON backups and a PowerShell rollback script before any change.
  - **Hard Safety Guard:** Microsoft Defender / Windows Security (`WinDefend`, `WdNisSvc`, `MDCoreSvc`, `SecurityHealthService`, etc.) is strictly excluded and can never be modified.

## Build from Source

Requires the [.NET SDK](https://dotnet.microsoft.com/) (Windows, `net11.0-windows` or adjust `<TargetFramework>` in `PowerOptApp/PowerOptApp.csproj` to `net8.0-windows` / `net9.0-windows` / `net10.0-windows`).

```powershell
dotnet build PowerOptApp\PowerOptApp.csproj -c Release -o Build
```

Run `Build\PowerOpt.exe` (or `Build\PowerOpt.exe --minimized` to start in the system tray).

## Built With

Developed with the assistance of **Google Antigravity**.

## License

MIT — see [LICENSE](LICENSE).
