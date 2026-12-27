use crate::power::to_wide;
use serde::{Deserialize, Serialize};
use std::fs;
use std::os::windows::process::CommandExt;
use std::path::PathBuf;
use std::process::Command;
use std::ptr::null_mut;
use windows_sys::Win32::UI::Shell::ShellExecuteW;
use windows_sys::Win32::UI::WindowsAndMessaging::SW_HIDE;

const CREATE_NO_WINDOW: u32 = 0x0800_0000;

// HARD SAFETY GUARD: Microsoft Defender / Windows Security must NEVER be touched
const PROTECTED_NAMES: &[&str] = &[
    "windefend",
    "wdnissvc",
    "wdnisdrv",
    "wdfilter",
    "wdboot",
    "mdcoresvc",
    "securityhealthservice",
    "sense",
    "mpssvc",
    "wscsvc",
    "securityhealth",
];

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScanItem {
    pub selected: bool,
    pub item_type: String, // "Service" or "Startup"
    pub name: String,
    pub category: String,
    pub current_state: String,
    pub start_mode: String,
    pub path_or_location: String,
    pub command: String,
    pub risk: String,
}

impl ScanItem {
    pub fn is_already_blocked(&self) -> bool {
        (self.item_type == "Service" && self.start_mode.eq_ignore_ascii_case("Disabled"))
            || self.current_state.starts_with("Blocked")
    }
}

fn is_protected(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    PROTECTED_NAMES.iter().any(|&p| p == lower)
}

fn match_service_rule(name: &str) -> Option<(&'static str, &'static str)> {
    let l = name.to_ascii_lowercase();
    if l.starts_with("mcafee")
        || l.starts_with("mcshield")
        || l.starts_with("mctaskmanager")
        || l.starts_with("webadvisor")
        || l.starts_with("norton")
        || l.starts_with("avast")
        || l.starts_with("kaspersky")
    {
        return Some((
            "3rd-Party AV",
            "3rd-party AV/bloatware (Windows Defender remains active)",
        ));
    }
    match l.as_str() {
        "hp comm recover" => Some(("OEM / HP", "HP Support Assistant communication recovery")),
        "hpapphelpercap" => Some(("OEM / HP", "myHP / HP background app integration")),
        "hpdiagscap" => Some(("OEM / HP", "Automatic HP hardware diagnostics/telemetry")),
        "hpnetworkcap" => Some(("OEM / HP", "HP network telemetry / booster helper")),
        "hpsysinfocap" => Some(("OEM / HP", "HP system info collection for myHP")),
        "hpdcservice" => Some(("OEM / HP", "HP Display Control presets")),
        "diagtrack" => Some(("MS Telemetry", "Windows diagnostic telemetry")),
        "dmwappushservice" => Some(("MS Telemetry", "WAP push routing for telemetry/MDM")),
        "mapsbroker" => Some(("MS Service", "Offline Windows Maps background updates")),
        "retaildemo" => Some(("MS Service", "Store demo devices only")),
        "wersvc" => Some(("MS Telemetry", "Automatic Windows crash report uploads")),
        "xblauthmanager" => Some(("MS Xbox", "Xbox Live sign-in / Game Pass")),
        "xblgamesave" => Some(("MS Xbox", "Xbox cloud save sync")),
        "xboxgipsvc" => Some(("MS Xbox", "Xbox accessory management")),
        "xboxnetapisvc" => Some(("MS Xbox", "Xbox Live multiplayer networking")),
        "edgeupdate" | "edgeupdatem" => Some(("MS Updater", "Edge background auto-update")),
        "inteltelemetryagent" => Some(("Telemetry", "Intel telemetry")),
        "intel analytics service" => Some(("Telemetry", "Intel analytics telemetry")),
        "dsaupdateservice" => Some(("Updater", "Intel Driver & Support Assistant updater")),
        _ if l.starts_with("googleupdater") => Some(("Updater", "Google background auto-update")),
        _ if l.starts_with("systemusagereportsvc") => Some(("Telemetry", "Intel usage report telemetry")),
        _ if l.starts_with("hptouchpoint") || l.starts_with("hpomen") || l.starts_with("hpsupport") => {
            Some(("OEM / HP", "HP background telemetry/support service"))
        }
        _ => None,
    }
}

pub fn backup_dir() -> PathBuf {
    let base = std::env::var("LOCALAPPDATA").unwrap_or_else(|_| ".".into());
    let dir = PathBuf::from(base).join("PowerOptimisation").join("Backups");
    let _ = fs::create_dir_all(&dir);
    dir
}

#[derive(Deserialize)]
struct PsServiceRow {
    #[serde(rename = "Name")]
    name: Option<String>,
    #[serde(rename = "State")]
    state: Option<String>,
    #[serde(rename = "StartMode")]
    start_mode: Option<String>,
    #[serde(rename = "PathName")]
    path_name: Option<String>,
}

pub fn scan_system() -> Vec<ScanItem> {
    let mut items = Vec::new();
    let out = Command::new("powershell.exe")
        .args([
            "-NoProfile",
            "-ExecutionPolicy",
            "Bypass",
            "-Command",
            "Get-CimInstance Win32_Service | Select-Object Name,State,StartMode,PathName | ConvertTo-Json -Compress",
        ])
        .creation_flags(CREATE_NO_WINDOW)
        .output();

    if let Ok(o) = out {
        let txt = String::from_utf8_lossy(&o.stdout);
        if let Ok(rows) = serde_json::from_str::<Vec<PsServiceRow>>(txt.trim()) {
            for r in rows {
                let name = r.name.unwrap_or_default();
                if name.is_empty() || is_protected(&name) {
                    continue;
                }
                if let Some((cat, risk)) = match_service_rule(&name) {
                    let start_mode = r.start_mode.unwrap_or_default();
                    let state = r.state.unwrap_or_default();
                    let disabled = start_mode.eq_ignore_ascii_case("Disabled");
                    items.push(ScanItem {
                        selected: !disabled,
                        item_type: "Service".into(),
                        name,
                        category: cat.into(),
                        current_state: format!("{start_mode} / {state}"),
                        start_mode,
                        path_or_location: r.path_name.unwrap_or_default(),
                        command: String::new(),
                        risk: risk.into(),
                    });
                }
            }
        }
    }

    items.sort_by(|a, b| {
        a.is_already_blocked()
            .cmp(&b.is_already_blocked())
            .then_with(|| a.category.cmp(&b.category))
            .then_with(|| a.name.cmp(&b.name))
    });
    items
}

pub fn block_selected_with_backup(items: &[ScanItem]) -> (bool, String) {
    let targets: Vec<&ScanItem> = items
        .iter()
        .filter(|i| i.selected && !i.is_already_blocked() && !is_protected(&i.name))
        .collect();
    if targets.is_empty() {
        return (false, "No active items selected to block.".into());
    }

    let dir = backup_dir();
    let main_backup = dir.join("services-backup.json");
    if !main_backup.exists() {
        let backup_json: Vec<serde_json::Value> = targets
            .iter()
            .map(|s| {
                serde_json::json!({
                    "Name": s.name,
                    "Category": s.category,
                    "StartMode": s.start_mode,
                    "State": if s.current_state.contains("Running") { "Running" } else { "Stopped" },
                    "PathName": s.path_or_location,
                    "Risk": s.risk
                })
            })
            .collect();
        if let Ok(txt) = serde_json::to_string_pretty(&backup_json) {
            let _ = fs::write(&main_backup, txt);
        }
    }

    ensure_rollback_script(&dir);

    let mut script = String::from("$ErrorActionPreference = 'Continue'\r\n");
    for s in &targets {
        let safe = s.name.replace('\'', "''");
        script.push_str(&format!("& sc.exe config '{safe}' start= disabled | Out-Null\r\n"));
        script.push_str(&format!("Stop-Service -Name '{safe}' -Force -ErrorAction SilentlyContinue\r\n"));
    }
    let apply_path = dir.join("apply-block.ps1");
    if fs::write(&apply_path, script).is_err() {
        return (false, "Failed to write temporary block script.".into());
    }

    if run_elevated_ps1(&apply_path) {
        (
            true,
            format!(
                "Requested UAC to block {} item(s). Backup saved in %LocalAppData%\\PowerOptimisation\\Backups.",
                targets.len()
            ),
        )
    } else {
        (false, "UAC elevation was canceled or failed.".into())
    }
}

pub fn run_rollback() -> (bool, String) {
    let dir = backup_dir();
    let rb = dir.join("rollback-services.ps1");
    if !rb.exists() {
        return (
            false,
            "No rollback script found in %LocalAppData%\\PowerOptimisation\\Backups.".into(),
        );
    }
    if run_elevated_ps1(&rb) {
        (true, "Rollback launched (UAC). Rescan after completion.".into())
    } else {
        (false, "Rollback was canceled or failed.".into())
    }
}

fn ensure_rollback_script(dir: &PathBuf) {
    let rb = dir.join("rollback-services.ps1");
    if rb.exists() {
        return;
    }
    let content = r#"#Requires -Version 5.1
#Requires -RunAsAdministrator
$ErrorActionPreference = 'Continue'
$backupDir = Split-Path -Parent $MyInvocation.MyCommand.Path
$svcFile = Join-Path $backupDir 'services-backup.json'
if (Test-Path $svcFile) {
    $services = Get-Content $svcFile -Raw | ConvertFrom-Json
    foreach ($svc in $services) {
        $scStart = switch ($svc.StartMode) { 'Auto' { 'auto' } 'Manual' { 'demand' } 'Disabled' { 'disabled' } default { 'demand' } }
        & sc.exe config "$($svc.Name)" start= $scStart | Out-Null
        if ($svc.State -eq 'Running') { Start-Service -Name $svc.Name -ErrorAction SilentlyContinue }
    }
}
"#;
    let _ = fs::write(rb, content);
}

fn run_elevated_ps1(path: &PathBuf) -> bool {
    let verb = to_wide("runas");
    let exe = to_wide("powershell.exe");
    let args = to_wide(&format!(
        "-NoProfile -ExecutionPolicy Bypass -File \"{}\"",
        path.display()
    ));
    let res = unsafe {
        ShellExecuteW(
            null_mut(),
            verb.as_ptr(),
            exe.as_ptr(),
            args.as_ptr(),
            null_mut(),
            SW_HIDE,
        )
    };
    (res as usize) > 32
}
