use crate::hdr;
use crate::models::{
    AppSettings, BatterySaverOption, CpuBoostOption, HdrOption, ModeConfig, PowerPlanOption,
    TransparencyOption,
};
use std::collections::HashSet;
use std::os::windows::process::CommandExt;
use std::process::Command;
use std::ptr::null_mut;
use windows_sys::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
use windows_sys::Win32::System::ProcessStatus::K32EmptyWorkingSet;
use windows_sys::Win32::System::Registry::{
    RegCloseKey, RegDeleteValueW, RegOpenKeyExW, RegQueryValueExW, RegSetValueExW, HKEY,
    HKEY_CURRENT_USER, KEY_READ, KEY_WRITE, REG_DWORD, REG_SZ,
};
use windows_sys::Win32::System::Threading::GetCurrentProcess;
use windows_sys::Win32::UI::Shell::ShellExecuteW;
use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

const CREATE_NO_WINDOW: u32 = 0x0800_0000;

const GUID_POWER_SAVER: &str = "a1841308-3541-4fab-bc81-f71556f20b4a";
const GUID_BALANCED: &str = "381b4222-f694-41f0-9685-ff5bb260df2e";
const GUID_HIGH_PERFORMANCE: &str = "8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c";
const GUID_ULTIMATE_PERF: &str = "e9a42b02-d5df-448d-aa00-03f14749eb61";

const OVERLAY_POWER_EFFICIENCY: &str = "961cc777-2547-4f9d-8174-7d86181b8a7a";
const OVERLAY_BALANCED: &str = "00000000-0000-0000-0000-000000000000";
const OVERLAY_BEST_PERFORMANCE: &str = "ded574b5-45a0-4f42-8737-46345c09c238";

const PERSONALIZE_KEY: &str = "SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize";
const RUN_KEY: &str = "SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Run";
const AUTOSTART_VALUE: &str = "PowerOpt";

#[derive(Debug, Clone, Copy)]
pub struct SystemPowerInfo {
    pub is_ac_online: bool,
    pub battery_percent: i32,
}

#[allow(dead_code)]
pub struct PowerActionResult {
    pub success: bool,
    pub summary: String,
    pub details: Vec<String>,
}

pub fn to_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

pub fn get_power_info() -> SystemPowerInfo {
    let mut s: SYSTEM_POWER_STATUS = unsafe { std::mem::zeroed() };
    if unsafe { GetSystemPowerStatus(&mut s) } != 0 {
        SystemPowerInfo {
            is_ac_online: s.ACLineStatus == 1,
            battery_percent: if s.BatteryLifePercent <= 100 {
                s.BatteryLifePercent as i32
            } else {
                -1
            },
        }
    } else {
        SystemPowerInfo {
            is_ac_online: true,
            battery_percent: -1,
        }
    }
}

pub fn trim_memory() {
    unsafe {
        K32EmptyWorkingSet(GetCurrentProcess());
    }
}

pub fn autostart_is_enabled() -> bool {
    unsafe {
        let mut hkey: HKEY = null_mut();
        let subkey = to_wide(RUN_KEY);
        if RegOpenKeyExW(HKEY_CURRENT_USER, subkey.as_ptr(), 0, KEY_READ, &mut hkey) != 0 {
            return false;
        }
        let val_name = to_wide(AUTOSTART_VALUE);
        let mut val_type = 0u32;
        let mut size = 0u32;
        let rc = RegQueryValueExW(
            hkey,
            val_name.as_ptr(),
            null_mut(),
            &mut val_type,
            null_mut(),
            &mut size,
        );
        RegCloseKey(hkey);
        rc == 0 && size > 2
    }
}

pub fn autostart_set_enabled(enable: bool) -> bool {
    unsafe {
        let mut hkey: HKEY = null_mut();
        let subkey = to_wide(RUN_KEY);
        if RegOpenKeyExW(HKEY_CURRENT_USER, subkey.as_ptr(), 0, KEY_WRITE, &mut hkey) != 0 {
            return false;
        }
        let val_name = to_wide(AUTOSTART_VALUE);
        let ok = if enable {
            if let Ok(exe) = std::env::current_exe() {
                let cmd = format!("\"{}\" --minimized", exe.display());
                let wcmd = to_wide(&cmd);
                let byte_len = (wcmd.len() * 2) as u32;
                RegSetValueExW(
                    hkey,
                    val_name.as_ptr(),
                    0,
                    REG_SZ,
                    wcmd.as_ptr() as *const u8,
                    byte_len,
                ) == 0
            } else {
                false
            }
        } else {
            let rc = RegDeleteValueW(hkey, val_name.as_ptr());
            rc == 0 || rc == 2
        };
        RegCloseKey(hkey);
        ok
    }
}

pub fn apply_mode_config(
    config: &ModeConfig,
    mode_label: &str,
    settings: &mut AppSettings,
) -> PowerActionResult {
    let mut logs = Vec::new();
    let mut any_error = false;

    // 1. HDR
    match config.hdr {
        HdrOption::Enable => logs.push(hdr::set_primary_hdr(true).message),
        HdrOption::Disable => logs.push(hdr::set_primary_hdr(false).message),
        HdrOption::Unchanged => {}
    }

    // 2. Power plan / Modern Standby overlay
    if config.power_plan != PowerPlanOption::Unchanged {
        let schemes = get_available_scheme_guids();
        match config.power_plan {
            PowerPlanOption::PowerSaver => {
                if schemes.contains(GUID_POWER_SAVER) {
                    let (ok, out) = run_powercfg(&["/setactive", GUID_POWER_SAVER]);
                    if ok {
                        logs.push("Power plan: Power Saver enabled.".into());
                    } else {
                        any_error = true;
                        logs.push(format!("Power plan error: {out}"));
                    }
                } else if schemes.contains(GUID_BALANCED) {
                    let _ = run_powercfg(&["/setactive", GUID_BALANCED]);
                    let (ov_ok, ov_out) =
                        run_powercfg(&["/setoverlayscheme", OVERLAY_POWER_EFFICIENCY]);
                    logs.push(if ov_ok {
                        "Power mode: Best Power Efficiency.".into()
                    } else {
                        format!("Overlay note: {ov_out}")
                    });
                }
            }
            PowerPlanOption::Balanced => {
                if schemes.contains(GUID_BALANCED) {
                    let (ok, out) = run_powercfg(&["/setactive", GUID_BALANCED]);
                    let _ = run_powercfg(&["/setoverlayscheme", OVERLAY_BALANCED]);
                    if ok {
                        logs.push("Power mode: Balanced.".into());
                    } else {
                        any_error = true;
                        logs.push(format!("Power plan error: {out}"));
                    }
                }
            }
            PowerPlanOption::BestPerformance => {
                if schemes.contains(GUID_HIGH_PERFORMANCE) {
                    let (ok, out) = run_powercfg(&["/setactive", GUID_HIGH_PERFORMANCE]);
                    if ok {
                        logs.push("Power plan: High Performance enabled.".into());
                    } else {
                        any_error = true;
                        logs.push(format!("Power plan error: {out}"));
                    }
                } else if schemes.contains(GUID_ULTIMATE_PERF) {
                    let (ok, out) = run_powercfg(&["/setactive", GUID_ULTIMATE_PERF]);
                    if ok {
                        logs.push("Power plan: Ultimate Performance enabled.".into());
                    } else {
                        any_error = true;
                        logs.push(format!("Power plan error: {out}"));
                    }
                } else if schemes.contains(GUID_BALANCED) {
                    let _ = run_powercfg(&["/setactive", GUID_BALANCED]);
                    let (ov_ok, ov_out) =
                        run_powercfg(&["/setoverlayscheme", OVERLAY_BEST_PERFORMANCE]);
                    logs.push(if ov_ok {
                        "Power mode: Best Performance.".into()
                    } else {
                        format!("Overlay note: {ov_out}")
                    });
                }
            }
            PowerPlanOption::Unchanged => {}
        }
    }

    // 3. CPU Turbo Boost
    match config.cpu_boost {
        CpuBoostOption::Disable => logs.push(set_cpu_boost(true)),
        CpuBoostOption::Enable => logs.push(set_cpu_boost(false)),
        CpuBoostOption::Unchanged => {}
    }

    // 4. Max CPU State (%)
    if (30..=100).contains(&config.max_cpu_state_percent) {
        logs.push(set_max_cpu_state(config.max_cpu_state_percent));
    }

    // 5. Windows Transparency
    match config.transparency {
        TransparencyOption::Disable => logs.push(disable_transparency(settings)),
        TransparencyOption::Restore => {
            if let Some(msg) = restore_transparency(settings) {
                logs.push(msg);
            }
        }
        TransparencyOption::Unchanged => {}
    }

    // 6. Optional Display Brightness
    if (0..=100).contains(&config.brightness_percent) {
        logs.push(set_display_brightness(config.brightness_percent));
    }

    // 7. Windows Battery Saver
    match config.battery_saver {
        BatterySaverOption::EnableAlways => logs.push(set_battery_saver(true, 100)),
        BatterySaverOption::Default20 => logs.push(set_battery_saver(false, 20)),
        BatterySaverOption::DisableAlways => logs.push(set_battery_saver(false, 0)),
        BatterySaverOption::Unchanged => {}
    }

    PowerActionResult {
        success: !any_error,
        summary: if any_error {
            format!("{mode_label} active (with notes).")
        } else {
            format!("{mode_label} active.")
        },
        details: logs,
    }
}

pub fn reset_to_windows_default(settings: &mut AppSettings) -> PowerActionResult {
    let mut logs = Vec::new();
    let schemes = get_available_scheme_guids();
    if schemes.contains(GUID_BALANCED) {
        let _ = run_powercfg(&["/setactive", GUID_BALANCED]);
        let _ = run_powercfg(&["/setoverlayscheme", OVERLAY_BALANCED]);
        logs.push("powercfg: Restored Windows default (Balanced).".into());
    }
    logs.push(set_cpu_boost(false));
    logs.push(set_max_cpu_state(100));
    if let Some(msg) = restore_transparency(settings) {
        logs.push(msg);
    }
    logs.push(set_battery_saver(false, 20));
    PowerActionResult {
        success: true,
        summary: "Windows Default active.".into(),
        details: logs,
    }
}

fn set_cpu_boost(disable: bool) -> String {
    let val = if disable { "0" } else { "2" };
    let (ok_dc, out_dc) = run_powercfg(&["/setdcvalueindex", "SCHEME_CURRENT", "SUB_PROCESSOR", "PERFBOOSTMODE", val]);
    let (ok_ac, _) = run_powercfg(&["/setacvalueindex", "SCHEME_CURRENT", "SUB_PROCESSOR", "PERFBOOSTMODE", val]);
    let _ = run_powercfg(&["/setactive", "SCHEME_CURRENT"]);
    if ok_dc || ok_ac {
        if disable {
            "CPU Turbo Boost: Disabled.".into()
        } else {
            "CPU Turbo Boost: Enabled (default).".into()
        }
    } else {
        format!("CPU Turbo Boost note: {out_dc}")
    }
}

fn set_max_cpu_state(percent: i32) -> String {
    let p = percent.to_string();
    let (ok_dc, out_dc) = run_powercfg(&["/setdcvalueindex", "SCHEME_CURRENT", "SUB_PROCESSOR", "PROCTHROTTLEMAX", &p]);
    let (ok_ac, _) = run_powercfg(&["/setacvalueindex", "SCHEME_CURRENT", "SUB_PROCESSOR", "PROCTHROTTLEMAX", &p]);
    let _ = run_powercfg(&["/setactive", "SCHEME_CURRENT"]);
    if ok_dc || ok_ac {
        format!("Max CPU State: {percent}%.")
    } else {
        format!("Max CPU State note: {out_dc}")
    }
}

fn set_battery_saver(enable: bool, threshold: i32) -> String {
    let t = threshold.to_string();
    let (ok1, out1) = run_powercfg(&["/setdcvalueindex", "SCHEME_CURRENT", "SUB_ENERGYSAVER", "ESBATTTHRESHOLD", &t]);
    let (ok2, out2) = run_powercfg(&["/setactive", "SCHEME_CURRENT"]);
    if ok1 && ok2 {
        if enable {
            "Battery Saver: Enabled (100% on battery).".into()
        } else if threshold == 0 {
            "Battery Saver: Disabled (0%).".into()
        } else {
            format!("Battery Saver: Windows default ({threshold}%).")
        }
    } else if enable {
        let verb = to_wide("open");
        let uri = to_wide("ms-settings:powersleep");
        unsafe {
            ShellExecuteW(null_mut(), verb.as_ptr(), uri.as_ptr(), null_mut(), null_mut(), SW_SHOWNORMAL);
        }
        "Battery Saver API blocked -> opened Windows Power settings.".into()
    } else {
        format!("Battery Saver note: {} {}", out1, out2).trim().into()
    }
}

fn set_display_brightness(percent: i32) -> String {
    let cmd = format!(
        "(Get-CimInstance -Namespace root/WMI -ClassName WmiMonitorBrightnessMethods | Select-Object -First 1) | Invoke-CimMethod -MethodName WmiSetBrightness -Arguments @{{Timeout=1;Brightness={percent}}} | Out-Null"
    );
    let res = Command::new("powershell.exe")
        .args(["-NoProfile", "-Command", &cmd])
        .creation_flags(CREATE_NO_WINDOW)
        .output();
    match res {
        Ok(o) if o.status.success() => format!("Display Brightness: {percent}%."),
        _ => "Display Brightness: Not supported on this monitor.".into(),
    }
}

fn disable_transparency(settings: &mut AppSettings) -> String {
    unsafe {
        let mut hkey: HKEY = null_mut();
        let subkey = to_wide(PERSONALIZE_KEY);
        if RegOpenKeyExW(HKEY_CURRENT_USER, subkey.as_ptr(), 0, KEY_READ | KEY_WRITE, &mut hkey) != 0 {
            return "Transparency: Registry key unavailable.".into();
        }
        let val_name = to_wide("EnableTransparency");
        if settings.saved_transparency_value.is_none() {
            let mut cur = 1u32;
            let mut size = 4u32;
            let mut typ = 0u32;
            if RegQueryValueExW(
                hkey,
                val_name.as_ptr(),
                null_mut(),
                &mut typ,
                (&mut cur as *mut u32) as *mut u8,
                &mut size,
            ) == 0
            {
                settings.saved_transparency_value = Some(cur);
            } else {
                settings.saved_transparency_value = Some(1);
            }
        }
        let zero = 0u32;
        let rc = RegSetValueExW(
            hkey,
            val_name.as_ptr(),
            0,
            REG_DWORD,
            (&zero as *const u32) as *const u8,
            4,
        );
        RegCloseKey(hkey);
        if rc == 0 {
            "Windows Transparency: Disabled.".into()
        } else {
            "Transparency update failed.".into()
        }
    }
}

fn restore_transparency(settings: &mut AppSettings) -> Option<String> {
    let saved = settings.saved_transparency_value?;
    unsafe {
        let mut hkey: HKEY = null_mut();
        let subkey = to_wide(PERSONALIZE_KEY);
        if RegOpenKeyExW(HKEY_CURRENT_USER, subkey.as_ptr(), 0, KEY_WRITE, &mut hkey) != 0 {
            return Some("Transparency restore failed.".into());
        }
        let val_name = to_wide("EnableTransparency");
        let _ = RegSetValueExW(
            hkey,
            val_name.as_ptr(),
            0,
            REG_DWORD,
            (&saved as *const u32) as *const u8,
            4,
        );
        RegCloseKey(hkey);
    }
    settings.saved_transparency_value = None;
    Some(if saved == 1 {
        "Windows Transparency: Restored (On).".into()
    } else {
        "Windows Transparency: Kept original (Off).".into()
    })
}

fn get_available_scheme_guids() -> HashSet<String> {
    let mut set = HashSet::new();
    let (ok, output) = run_powercfg(&["/list"]);
    if !ok {
        return set;
    }
    for line in output.lines() {
        if let Some(pos) = line.find(':') {
            let rest = line[pos + 1..].trim();
            if let Some(tok) = rest.split_whitespace().next() {
                if tok.len() == 36 && tok.chars().filter(|&c| c == '-').count() == 4 {
                    set.insert(tok.to_ascii_lowercase());
                }
            }
        }
    }
    set
}

fn run_powercfg(args: &[&str]) -> (bool, String) {
    match Command::new("powercfg.exe")
        .args(args)
        .creation_flags(CREATE_NO_WINDOW)
        .output()
    {
        Ok(out) => {
            let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
            let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
            let combined = if stderr.is_empty() {
                stdout
            } else {
                format!("{stdout} {stderr}").trim().to_string()
            };
            (out.status.success(), combined)
        }
        Err(e) => (false, e.to_string()),
    }
}
