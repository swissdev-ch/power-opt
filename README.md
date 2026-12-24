# PowerOpt

Lightweight, monochrome OLED Windows 11 utility for switching display refresh rates, power profiles, CPU boost, transparency, and Windows Battery Saver — with zero background services, zero polling timers, and full user-configurable profiles.

## Download

Get the latest pre-built Windows binary from the **[GitHub Releases](https://github.com/jbrunner-ch/PowerOpt/releases/latest)** page:
1. Download `PowerOpt-v1.0.0-win-x64.zip` and extract it.
2. Run `PowerOpt.exe` (or `PowerOpt.exe --minimized` to start in the system tray).

## Features

- **Pure `#000000` OLED UI:** Flat, native-feeling monochrome dark design without gradients, shadows, or animations.
- **Minimal Resource Footprint:** Built with pure WPF + native Win32 (`ChangeDisplaySettingsEx`, `GetSystemPowerStatus`, `WM_POWERBROADCAST`, `Shell_NotifyIconW`, `K32EmptyWorkingSet`) — no `System.Windows.Forms`, no `System.Drawing`, no background Windows service, no polling loops.
- **4 Switchable States:**
  - **Eco Mode:** e.g. 60 Hz, Power Saver / Best Power Efficiency, Battery Saver ON, optional CPU Turbo Boost OFF & Windows Transparency OFF.
  - **Balanced:** e.g. 60 Hz display savings with Balanced CPU performance and Battery Saver OFF.
  - **Performance:** e.g. 120 Hz, High Performance / Best Performance overlay, Battery Saver OFF.
  - **Off (Windows Default):** Hands full control back to Windows defaults.
- **Customizable Profiles (with JSON Export/Import):**
  - Every mode's refresh rate (auto-detected from your display), power plan/overlay, Battery Saver threshold, CPU Turbo Boost policy, and transparency behavior can be customized per profile.
  - Includes built-in presets (*Default (Neutral)*, *Max Battery*, *Gaming / Docked*) plus duplicate, rename, delete, export, and import.
- **Conflict-Free AC/DC Auto-Rules:**
  - Separate rules for unplugging (DC) and plugging in (AC), defaulting to **Off (Windows-Standard)** on fresh installs so Windows power settings are never overridden unexpectedly.
- **Native System-Tray & Autostart:**
  - Optional minimize-to-tray (intercepted cleanly via `WM_SYSCOMMAND` / `SC_MINIMIZE`), optional close-to-tray, right-click mode switcher, and `--minimized` autostart toggle.
- **Built-in System Scanner & Rollback (Defender-Protected):**
  - Scans dispensable OEM/telemetry/updater services and startup entries, creates automatic JSON backups and a PowerShell rollback script before any change.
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
