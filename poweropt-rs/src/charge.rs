use crate::battery::{
    is_process_elevated, read_bios_vendor_info, BatteryTelemetry, BiosVendorInfo,
    FLAG_BATTERY_CHARGING as BATTERY_CHARGING, FLAG_BATTERY_DISCHARGING as BATTERY_DISCHARGING,
};
use crate::power::to_wide;
use std::mem::size_of;
use std::os::windows::process::CommandExt;
use std::process::Command;
use std::ptr::{null, null_mut};
use windows_sys::Win32::Foundation::{
    CloseHandle, GetLastError, ERROR_ACCESS_DENIED, GENERIC_READ, GENERIC_WRITE,
    INVALID_HANDLE_VALUE,
};
use windows_sys::Win32::Storage::FileSystem::{
    CreateFileW, FILE_ATTRIBUTE_NORMAL, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING,
};
use windows_sys::Win32::System::IO::DeviceIoControl;

const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// One-shot verification delay (ms) after sending a hold/limit command to let the EC settle.
/// Killed immediately once it fires — 0 idle timers afterwards.
pub const BYPASS_VERIFY_DELAY_MS: u32 = 3500;

/// Maximum tolerated absolute battery current (mW) when true bypass is active.
/// Some EC sensors report ±50–100 mW of noise at 0 mW idle; anything larger indicates
/// active charging or discharging rather than true AC passthrough.
const MAX_BYPASS_CURRENT_MW: i32 = 150;

/// Active charging or discharging threshold used for runtime micro-cycling detection.
const UNSAFE_CURRENT_MW: i32 = 250;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChargeMode {
    Normal,
    Hold,
    Limit(u8),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DetectStatus {
    Supported,
    RequiresAdmin,
    Unsupported,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChargeError {
    AccessDenied,
    Unsupported,
    ReadbackUnsupported,
    CommandFailed(String),
}

impl std::fmt::Display for ChargeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::AccessDenied => write!(f, "Administrator privileges required"),
            Self::Unsupported => write!(f, "Not supported on this device"),
            Self::ReadbackUnsupported => write!(f, "EC readback unsupported"),
            Self::CommandFailed(s) => write!(f, "{s}"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FailSafeReason {
    StillCharging(Option<i32>),
    DischargingOnAc(Option<i32>),
    EcRejectedMode,
    TelemetryUnavailable,
    MicroCyclingDetected,
    BatteryDrainingOnAc { locked: i32, current: i32 },
    BatteryOvercharged { locked: i32, current: i32 },
    CommandFailed(String),
}

impl FailSafeReason {
    pub fn short_notice(&self) -> &'static str {
        match self {
            Self::MicroCyclingDetected => {
                "Disabled: Micro-cycling detected (battery protection)."
            }
            Self::BatteryDrainingOnAc { .. } | Self::DischargingOnAc(_) => {
                "Disabled: Battery discharging on AC — no true bypass (battery protection)."
            }
            Self::StillCharging(_) | Self::BatteryOvercharged { .. } | Self::EcRejectedMode => {
                "Disabled: True bypass not verified (battery protection)."
            }
            Self::TelemetryUnavailable => {
                "Disabled: Battery current telemetry unavailable (battery protection)."
            }
            Self::CommandFailed(_) => {
                "Disabled: EC charge-control command failed (reverted to Normal)."
            }
        }
    }

    pub fn log_detail(&self) -> String {
        match self {
            Self::StillCharging(Some(mw)) => {
                format!("Battery still charging at +{mw} mW after hold/limit command")
            }
            Self::StillCharging(None) => {
                "Battery still reporting BATTERY_CHARGING after hold/limit command".into()
            }
            Self::DischargingOnAc(Some(mw)) => {
                format!("Battery discharging at {mw} mW while on AC power")
            }
            Self::DischargingOnAc(None) => {
                "Battery reporting BATTERY_DISCHARGING while on AC power".into()
            }
            Self::EcRejectedMode => "EC readback still reports Normal charging mode".into(),
            Self::TelemetryUnavailable => {
                "IOCTL_BATTERY_QUERY_STATUS unavailable — cannot confirm zero current".into()
            }
            Self::MicroCyclingDetected => {
                "Oscillation between charging and discharging detected at limit".into()
            }
            Self::BatteryDrainingOnAc { locked, current } => {
                format!("Battery dropped from {locked}% to {current}% while on AC power")
            }
            Self::BatteryOvercharged { locked, current } => {
                format!("Battery rose from {locked}% to {current}% while Hold/Limit was active")
            }
            Self::CommandFailed(s) => format!("Backend error: {s}"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VerifyOutcome {
    Verified { rate_mw: Option<i32> },
    Failed(FailSafeReason),
}

pub trait ChargeControlBackend {
    fn vendor_name(&self) -> &'static str;
    fn supports_exact_hold(&self) -> bool;
    fn detect(&self) -> DetectStatus;
    fn get_mode(&self) -> Result<ChargeMode, ChargeError>;
    fn set_normal(&self) -> Result<(), ChargeError>;
    fn set_hold_or_limit(&self, percent: u8) -> Result<ChargeMode, ChargeError>;

    /// Strictly verifies that true AC bypass (zero charge/discharge current) is active.
    fn verify_bypass_active(
        &self,
        battery: &BatteryTelemetry,
        _expected: ChargeMode,
    ) -> VerifyOutcome {
        if !battery.has_ioctl_data {
            return VerifyOutcome::Failed(FailSafeReason::TelemetryUnavailable);
        }
        if !battery.is_ac_flag() {
            return VerifyOutcome::Failed(FailSafeReason::DischargingOnAc(battery.rate_mw));
        }
        if battery.is_charging_flag() {
            return VerifyOutcome::Failed(FailSafeReason::StillCharging(battery.rate_mw));
        }
        if battery.is_discharging_flag() {
            return VerifyOutcome::Failed(FailSafeReason::DischargingOnAc(battery.rate_mw));
        }
        if let Some(rate) = battery.rate_mw {
            if rate > MAX_BYPASS_CURRENT_MW {
                return VerifyOutcome::Failed(FailSafeReason::StillCharging(Some(rate)));
            }
            if rate < -MAX_BYPASS_CURRENT_MW {
                return VerifyOutcome::Failed(FailSafeReason::DischargingOnAc(Some(rate)));
            }
        }
        // Optional EC/WMI readback confirmation if the backend supports reading its own state
        match self.get_mode() {
            Ok(ChargeMode::Normal) => return VerifyOutcome::Failed(FailSafeReason::EcRejectedMode),
            Ok(ChargeMode::Hold | ChargeMode::Limit(_))
            | Err(ChargeError::ReadbackUnsupported) => {}
            Err(_) => {}
        }
        VerifyOutcome::Verified {
            rate_mw: battery.rate_mw,
        }
    }
}

// ============================================================================
// Helper: Run PowerShell CIM/WMI command cleanly (hidden, one-shot, never polled)
// ============================================================================

struct PsResult {
    exit_code: i32,
    stdout: String,
    stderr: String,
}

fn run_ps(script: &str) -> PsResult {
    match Command::new("powershell.exe")
        .args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", script])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
    {
        Ok(o) => PsResult {
            exit_code: o.status.code().unwrap_or(-1),
            stdout: String::from_utf8_lossy(&o.stdout).trim().to_string(),
            stderr: String::from_utf8_lossy(&o.stderr).trim().to_string(),
        },
        Err(e) => PsResult {
            exit_code: -1,
            stdout: String::new(),
            stderr: e.to_string(),
        },
    }
}

fn looks_like_access_denied(text: &str) -> bool {
    let l = text.to_ascii_lowercase();
    l.contains("access denied")
        || l.contains("access is denied")
        || l.contains("zugriff verweigert")
        || l.contains("not available to the client")
        || l.contains("0x80041003")
        || l.contains("unauthorized")
}

// ============================================================================
// 1. HP Backend (OmniBook, EliteBook, Envy, Pavilion, Omen, Victus)
//    root\WMI -> hpqBIntM -> hpqBIOSInt4 / hpqBIOSInt0
//    hpqBDataIn: Sign="SECU", Command=0x20008, CommandType=0x2B
//    0x0000 = Normal, 0x0500 = Hold/Pause
// ============================================================================

pub struct HpWmiBackend;

impl HpWmiBackend {
    fn send_battery_control(hold: bool) -> Result<(), ChargeError> {
        let data_bytes = if hold {
            "0x00, 0x05, 0x00, 0x00" // 0x0500 (little-endian u16) = Hold/Pause
        } else {
            "0x00, 0x00, 0x00, 0x00" // 0x0000 = Normal charging
        };
        let script = format!(
            r#"$ErrorActionPreference = 'Stop'
$inst = Get-WmiObject -Namespace root\WMI -Class hpqBIntM | Select-Object -First 1
if (-not $inst) {{ exit 2 }}
$inClass = [wmiclass]'root\WMI:hpqBDataIn'
$data = $inClass.CreateInstance()
$data.Sign = [byte[]](0x53, 0x45, 0x43, 0x55)
$data.Command = [uint32]0x20008
$data.CommandType = [uint32]0x2B
$data.Size = [uint32]4
$data.hpqBData = [byte[]]({data_bytes})
$out = $null
try {{
  $p = $inst.GetMethodParameters('hpqBIOSInt4')
  $p.InData = $data
  $out = $inst.InvokeMethod('hpqBIOSInt4', $p, $null)
}} catch {{
  $p = $inst.GetMethodParameters('hpqBIOSInt0')
  $p.InData = $data
  $out = $inst.InvokeMethod('hpqBIOSInt0', $p, $null)
}}
$rc = 0
if ($out -and $out.OutData -and ($null -ne $out.OutData.rwReturnCode)) {{
  $rc = [int]$out.OutData.rwReturnCode
}}
Write-Output "RC=$rc"
if ($rc -ne 0) {{ exit 3 }}"#
        );
        let res = run_ps(&script);
        if res.exit_code == 0 {
            Ok(())
        } else if res.exit_code == 2 {
            Err(ChargeError::Unsupported)
        } else if looks_like_access_denied(&res.stderr) {
            Err(ChargeError::AccessDenied)
        } else {
            Err(ChargeError::CommandFailed(if res.stderr.is_empty() {
                format!("HP WMI hpqBIntM returned {}", res.stdout)
            } else {
                res.stderr
            }))
        }
    }
}

impl ChargeControlBackend for HpWmiBackend {
    fn vendor_name(&self) -> &'static str {
        "HP"
    }

    fn supports_exact_hold(&self) -> bool {
        true
    }

    fn detect(&self) -> DetectStatus {
        let script = r#"$ErrorActionPreference = 'Stop'
$inst = Get-CimInstance -Namespace root\WMI -ClassName hpqBIntM | Select-Object -First 1
if ($inst) { Write-Output 'OK' } else { exit 2 }"#;
        let res = run_ps(script);
        if res.exit_code == 0 && res.stdout.contains("OK") {
            if is_process_elevated() {
                DetectStatus::Supported
            } else {
                DetectStatus::RequiresAdmin
            }
        } else if looks_like_access_denied(&res.stderr) {
            DetectStatus::RequiresAdmin
        } else {
            DetectStatus::Unsupported
        }
    }

    fn get_mode(&self) -> Result<ChargeMode, ChargeError> {
        // Querying CommandType 0x2B with Size=0 on hpqBIOSInt4 returns current state on
        // supported HP BIOS revisions; older/newer revisions that reject readback fall back
        // to strict IOCTL_BATTERY_QUERY_STATUS verification.
        let script = r#"$ErrorActionPreference = 'Stop'
$inst = Get-WmiObject -Namespace root\WMI -Class hpqBIntM | Select-Object -First 1
if (-not $inst) { exit 2 }
$inClass = [wmiclass]'root\WMI:hpqBDataIn'
$data = $inClass.CreateInstance()
$data.Sign = [byte[]](0x53, 0x45, 0x43, 0x55)
$data.Command = [uint32]0x20008
$data.CommandType = [uint32]0x2B
$data.Size = [uint32]0
$data.hpqBData = [byte[]]@()
$p = $inst.GetMethodParameters('hpqBIOSInt4')
$p.InData = $data
$out = $inst.InvokeMethod('hpqBIOSInt4', $p, $null)
if ($out -and $out.OutData -and ([int]$out.OutData.rwReturnCode -eq 0) -and $out.OutData.Data) {
  $b = [byte[]]$out.OutData.Data
  if ($b.Length -ge 2) {
    $val = ([int]$b[1] -shl 8) -bor [int]$b[0]
    Write-Output "VAL=$val"
    exit 0
  }
}
exit 4"#;
        let res = run_ps(script);
        if res.exit_code == 0 {
            if let Some(val_str) = res.stdout.strip_prefix("VAL=") {
                if let Ok(val) = val_str.trim().parse::<u32>() {
                    return if val == 0x0500 {
                        Ok(ChargeMode::Hold)
                    } else if val == 0x0000 {
                        Ok(ChargeMode::Normal)
                    } else {
                        Err(ChargeError::ReadbackUnsupported)
                    };
                }
            }
        }
        Err(ChargeError::ReadbackUnsupported)
    }

    fn set_normal(&self) -> Result<(), ChargeError> {
        Self::send_battery_control(false)
    }

    fn set_hold_or_limit(&self, _percent: u8) -> Result<ChargeMode, ChargeError> {
        Self::send_battery_control(true)?;
        Ok(ChargeMode::Hold)
    }
}

// ============================================================================
// 2. ASUS Backend (Zenbook, Vivobook, ROG, TUF)
//    Primary: Native Win32 DeviceIoControl on \\.\ATKACPI (IOCTL 0x0022240C)
//    Fallback: root\WMI -> AsusAtkWmi_WMNB (DEVS / DSTS)
//    Device_ID = 0x00120057 (ASUS_WMI_DEVID_RSOC / Battery Health Charging)
// ============================================================================

const ASUS_IOCTL_WMIFUNCTION: u32 = 0x0022_240C;
const ASUS_METHOD_DSTS: u32 = 0x5354_5344; // "DSTS"
const ASUS_METHOD_DEVS: u32 = 0x5356_4544; // "DEVS"
const ASUS_DEVID_BATTERY_LIMIT: u32 = 0x0012_0057;

#[repr(C)]
struct AsusDevsIn {
    method: u32,
    args_len: u32,
    device_id: u32,
    control_status: u32,
}

#[repr(C)]
struct AsusDstsIn {
    method: u32,
    args_len: u32,
    device_id: u32,
}

pub struct AsusBackend;

impl AsusBackend {
    fn open_atkacpi(write: bool) -> Result<*mut core::ffi::c_void, u32> {
        let path = to_wide("\\\\.\\ATKACPI");
        let access = if write {
            GENERIC_READ | GENERIC_WRITE
        } else {
            GENERIC_READ
        };
        unsafe {
            let h = CreateFileW(
                path.as_ptr(),
                access,
                FILE_SHARE_READ | FILE_SHARE_WRITE,
                null(),
                OPEN_EXISTING,
                FILE_ATTRIBUTE_NORMAL,
                null_mut(),
            );
            if h == INVALID_HANDLE_VALUE {
                Err(GetLastError())
            } else {
                Ok(h)
            }
        }
    }

    fn ioctl_devs(limit: u8) -> Result<(), ChargeError> {
        let h = Self::open_atkacpi(true).map_err(|e| {
            if e == ERROR_ACCESS_DENIED {
                ChargeError::AccessDenied
            } else {
                ChargeError::Unsupported
            }
        })?;
        let input = AsusDevsIn {
            method: ASUS_METHOD_DEVS,
            args_len: 8,
            device_id: ASUS_DEVID_BATTERY_LIMIT,
            control_status: limit as u32,
        };
        let mut out = [0u32; 4];
        let mut ret = 0u32;
        let ok = unsafe {
            let r = DeviceIoControl(
                h,
                ASUS_IOCTL_WMIFUNCTION,
                (&input as *const AsusDevsIn) as *const _,
                size_of::<AsusDevsIn>() as u32,
                out.as_mut_ptr() as *mut _,
                (out.len() * size_of::<u32>()) as u32,
                &mut ret,
                null_mut(),
            );
            CloseHandle(h);
            r
        };
        if ok != 0 && out[0] != 0xFFFF_FFFE {
            Ok(())
        } else {
            Err(ChargeError::CommandFailed(format!(
                "ATKACPI DEVS failed (out=0x{:08X})",
                out[0]
            )))
        }
    }

    fn ioctl_dsts() -> Result<u32, ChargeError> {
        let h = Self::open_atkacpi(false).map_err(|e| {
            if e == ERROR_ACCESS_DENIED {
                ChargeError::AccessDenied
            } else {
                ChargeError::Unsupported
            }
        })?;
        let input = AsusDstsIn {
            method: ASUS_METHOD_DSTS,
            args_len: 4,
            device_id: ASUS_DEVID_BATTERY_LIMIT,
        };
        let mut out = [0u32; 4];
        let mut ret = 0u32;
        let ok = unsafe {
            let r = DeviceIoControl(
                h,
                ASUS_IOCTL_WMIFUNCTION,
                (&input as *const AsusDstsIn) as *const _,
                size_of::<AsusDstsIn>() as u32,
                out.as_mut_ptr() as *mut _,
                (out.len() * size_of::<u32>()) as u32,
                &mut ret,
                null_mut(),
            );
            CloseHandle(h);
            r
        };
        if ok != 0 {
            Ok(out[0])
        } else {
            Err(ChargeError::ReadbackUnsupported)
        }
    }

    fn wmi_devs(limit: u8) -> Result<(), ChargeError> {
        let script = format!(
            r#"$ErrorActionPreference = 'Stop'
$inst = Get-CimInstance -Namespace root\WMI -ClassName AsusAtkWmi_WMNB | Select-Object -First 1
if (-not $inst) {{ exit 2 }}
$res = Invoke-CimMethod -InputObject $inst -MethodName DEVS -Arguments @{{Device_ID=[uint32]0x00120057; Control_status=[uint32]{limit}}}
if ($res.result -eq 0xFFFFFFFE) {{ exit 3 }}"#
        );
        let res = run_ps(&script);
        if res.exit_code == 0 {
            Ok(())
        } else if res.exit_code == 2 {
            Err(ChargeError::Unsupported)
        } else if looks_like_access_denied(&res.stderr) {
            Err(ChargeError::AccessDenied)
        } else {
            Err(ChargeError::CommandFailed(res.stderr))
        }
    }
}

impl ChargeControlBackend for AsusBackend {
    fn vendor_name(&self) -> &'static str {
        "ASUS"
    }

    fn supports_exact_hold(&self) -> bool {
        false
    }

    fn detect(&self) -> DetectStatus {
        match Self::open_atkacpi(true) {
            Ok(h) => {
                unsafe { CloseHandle(h) };
                return DetectStatus::Supported;
            }
            Err(ERROR_ACCESS_DENIED) => return DetectStatus::RequiresAdmin,
            Err(_) => {}
        }
        let script = r#"$ErrorActionPreference = 'Stop'
$inst = Get-CimInstance -Namespace root\WMI -ClassName AsusAtkWmi_WMNB | Select-Object -First 1
if ($inst) { Write-Output 'OK' } else { exit 2 }"#;
        let res = run_ps(script);
        if res.exit_code == 0 && res.stdout.contains("OK") {
            if is_process_elevated() {
                DetectStatus::Supported
            } else {
                DetectStatus::RequiresAdmin
            }
        } else if looks_like_access_denied(&res.stderr) {
            DetectStatus::RequiresAdmin
        } else {
            DetectStatus::Unsupported
        }
    }

    fn get_mode(&self) -> Result<ChargeMode, ChargeError> {
        if let Ok(val) = Self::ioctl_dsts() {
            if (val & 0x0001_0000) != 0 {
                let pct = (val & 0xFF) as u8;
                return if pct >= 100 || pct == 0 {
                    Ok(ChargeMode::Normal)
                } else {
                    Ok(ChargeMode::Limit(pct))
                };
            }
        }
        Err(ChargeError::ReadbackUnsupported)
    }

    fn set_normal(&self) -> Result<(), ChargeError> {
        match Self::ioctl_devs(100) {
            Ok(()) => Ok(()),
            Err(ChargeError::AccessDenied) => Err(ChargeError::AccessDenied),
            Err(_) => Self::wmi_devs(100),
        }
    }

    fn set_hold_or_limit(&self, percent: u8) -> Result<ChargeMode, ChargeError> {
        let clamped = percent.clamp(40, 100);
        match Self::ioctl_devs(clamped) {
            Ok(()) => Ok(ChargeMode::Limit(clamped)),
            Err(ChargeError::AccessDenied) => Err(ChargeError::AccessDenied),
            Err(_) => {
                Self::wmi_devs(clamped)?;
                Ok(ChargeMode::Limit(clamped))
            }
        }
    }
}

// ============================================================================
// 3. Lenovo Backend (ThinkPad, IdeaPad, Yoga, Legion)
//    - Native \\.\EnergyDrv (IdeaPad / Yoga / Legion Conservation Mode IOCTL)
//    - root\WMI -> Lenovo_BiosSetting / Lenovo_SetBiosSetting / Lenovo_SaveBiosSettings
// ============================================================================

const LENOVO_IOCTL_CONSERVATION: u32 = 0x8310_20F8;
const LENOVO_CMD_CONSERVATION_ON: u32 = 0x03;
const LENOVO_CMD_CONSERVATION_OFF: u32 = 0x05;

pub struct LenovoBackend;

impl LenovoBackend {
    fn open_energy_drv(write: bool) -> Result<*mut core::ffi::c_void, u32> {
        let path = to_wide("\\\\.\\EnergyDrv");
        let access = if write {
            GENERIC_READ | GENERIC_WRITE
        } else {
            GENERIC_READ
        };
        unsafe {
            let h = CreateFileW(
                path.as_ptr(),
                access,
                FILE_SHARE_READ | FILE_SHARE_WRITE,
                null(),
                OPEN_EXISTING,
                FILE_ATTRIBUTE_NORMAL,
                null_mut(),
            );
            if h == INVALID_HANDLE_VALUE {
                Err(GetLastError())
            } else {
                Ok(h)
            }
        }
    }

    fn energy_drv_set_conservation(enable: bool) -> Result<(), ChargeError> {
        let h = Self::open_energy_drv(true).map_err(|e| {
            if e == ERROR_ACCESS_DENIED {
                ChargeError::AccessDenied
            } else {
                ChargeError::Unsupported
            }
        })?;
        let cmd: u32 = if enable {
            LENOVO_CMD_CONSERVATION_ON
        } else {
            LENOVO_CMD_CONSERVATION_OFF
        };
        let mut out: u32 = 0;
        let mut ret = 0u32;
        let ok = unsafe {
            let r = DeviceIoControl(
                h,
                LENOVO_IOCTL_CONSERVATION,
                (&cmd as *const u32) as *const _,
                size_of::<u32>() as u32,
                (&mut out as *mut u32) as *mut _,
                size_of::<u32>() as u32,
                &mut ret,
                null_mut(),
            );
            CloseHandle(h);
            r
        };
        if ok != 0 {
            Ok(())
        } else {
            Err(ChargeError::CommandFailed(
                "Lenovo EnergyDrv conservation IOCTL failed".into(),
            ))
        }
    }

    fn wmi_set_conservation(enable: bool) -> Result<(), ChargeError> {
        let state = if enable { "Enable" } else { "Disable" };
        let script = format!(
            r#"$ErrorActionPreference = 'Stop'
$setter = Get-WmiObject -Namespace root\WMI -Class Lenovo_SetBiosSetting | Select-Object -First 1
if (-not $setter) {{ exit 2 }}
$res = $setter.SetBiosSetting("ConservationMode,{state}")
if ($res.return -ne 'Success') {{ exit 3 }}
$saver = Get-WmiObject -Namespace root\WMI -Class Lenovo_SaveBiosSettings | Select-Object -First 1
if ($saver) {{ $null = $saver.SaveBiosSettings() }}"#
        );
        let res = run_ps(&script);
        if res.exit_code == 0 {
            Ok(())
        } else if res.exit_code == 2 {
            Err(ChargeError::Unsupported)
        } else if looks_like_access_denied(&res.stderr) {
            Err(ChargeError::AccessDenied)
        } else {
            Err(ChargeError::CommandFailed(res.stderr))
        }
    }
}

impl ChargeControlBackend for LenovoBackend {
    fn vendor_name(&self) -> &'static str {
        "Lenovo"
    }

    fn supports_exact_hold(&self) -> bool {
        true
    }

    fn detect(&self) -> DetectStatus {
        match Self::open_energy_drv(true) {
            Ok(h) => {
                unsafe { CloseHandle(h) };
                return DetectStatus::Supported;
            }
            Err(ERROR_ACCESS_DENIED) => return DetectStatus::RequiresAdmin,
            Err(_) => {}
        }
        let script = r#"$ErrorActionPreference = 'Stop'
$hasSetter = Get-CimInstance -Namespace root\WMI -ClassName Lenovo_SetBiosSetting | Select-Object -First 1
if (-not $hasSetter) { exit 2 }
$match = Get-CimInstance -Namespace root\WMI -ClassName Lenovo_BiosSetting | Where-Object { $_.CurrentSetting -match 'ConservationMode|ChargeThreshold' } | Select-Object -First 1
if ($match) { Write-Output 'OK' } else { exit 2 }"#;
        let res = run_ps(script);
        if res.exit_code == 0 && res.stdout.contains("OK") {
            if is_process_elevated() {
                DetectStatus::Supported
            } else {
                DetectStatus::RequiresAdmin
            }
        } else if looks_like_access_denied(&res.stderr) {
            DetectStatus::RequiresAdmin
        } else {
            DetectStatus::Unsupported
        }
    }

    fn get_mode(&self) -> Result<ChargeMode, ChargeError> {
        let script = r#"$ErrorActionPreference = 'Stop'
$m = Get-CimInstance -Namespace root\WMI -ClassName Lenovo_BiosSetting | Where-Object { $_.CurrentSetting -match '^ConservationMode,' } | Select-Object -First 1
if ($m) { Write-Output $m.CurrentSetting } else { exit 4 }"#;
        let res = run_ps(script);
        if res.exit_code == 0 {
            if res.stdout.to_ascii_lowercase().contains("enable") {
                return Ok(ChargeMode::Hold);
            } else if res.stdout.to_ascii_lowercase().contains("disable") {
                return Ok(ChargeMode::Normal);
            }
        }
        Err(ChargeError::ReadbackUnsupported)
    }

    fn set_normal(&self) -> Result<(), ChargeError> {
        match Self::energy_drv_set_conservation(false) {
            Ok(()) => Ok(()),
            Err(ChargeError::AccessDenied) => Err(ChargeError::AccessDenied),
            Err(_) => Self::wmi_set_conservation(false),
        }
    }

    fn set_hold_or_limit(&self, _percent: u8) -> Result<ChargeMode, ChargeError> {
        match Self::energy_drv_set_conservation(true) {
            Ok(()) => Ok(ChargeMode::Hold),
            Err(ChargeError::AccessDenied) => Err(ChargeError::AccessDenied),
            Err(_) => {
                Self::wmi_set_conservation(true)?;
                Ok(ChargeMode::Hold)
            }
        }
    }
}

// ============================================================================
// 4. Dell Backend (Latitude, XPS, Inspiron, Precision)
//    root\dcim\sysman -> DCIM_BIOSService / PrimaryBattChargeCfg
// ============================================================================

pub struct DellWmiBackend;

impl DellWmiBackend {
    fn set_dell_charge(custom_limit: Option<u8>) -> Result<(), ChargeError> {
        let script = if let Some(stop) = custom_limit {
            let stop_clamped = stop.clamp(55, 100);
            let start_clamped = stop_clamped.saturating_sub(5).max(50);
            format!(
                r#"$ErrorActionPreference = 'Stop'
$svc = Get-CimInstance -Namespace root\dcim\sysman -ClassName DCIM_BIOSService | Select-Object -First 1
if (-not $svc) {{ exit 2 }}
$res = Invoke-CimMethod -InputObject $svc -MethodName SetBIOSAttributes -Arguments @{{
  AttributeName = [string[]]@('PrimaryBattChargeCfg', 'CustomChargeStart', 'CustomChargeStop')
  AttributeValue = [string[]]@('Custom', '{start_clamped}', '{stop_clamped}')
}}
if ($res.SetResult -and ($res.SetResult -contains 1 -or $res.SetResult -contains 2)) {{
  $res2 = Invoke-CimMethod -InputObject $svc -MethodName SetBIOSAttributes -Arguments @{{
    AttributeName = [string[]]@('PrimaryBattChargeCfg', 'CustomChargeStart', 'CustomChargeStop')
    AttributeValue = [string[]]@('3', '{start_clamped}', '{stop_clamped}')
  }}
  if ($res2.ReturnValue -ne 0) {{ exit 3 }}
}}"#
            )
        } else {
            r#"$ErrorActionPreference = 'Stop'
$svc = Get-CimInstance -Namespace root\dcim\sysman -ClassName DCIM_BIOSService | Select-Object -First 1
if (-not $svc) { exit 2 }
$res = Invoke-CimMethod -InputObject $svc -MethodName SetBIOSAttributes -Arguments @{
  AttributeName = [string[]]@('PrimaryBattChargeCfg')
  AttributeValue = [string[]]@('Standard')
}
if ($res.ReturnValue -ne 0) {
  $res2 = Invoke-CimMethod -InputObject $svc -MethodName SetBIOSAttributes -Arguments @{
    AttributeName = [string[]]@('PrimaryBattChargeCfg')
    AttributeValue = [string[]]@('1')
  }
  if ($res2.ReturnValue -ne 0) { exit 3 }
}"#
            .to_string()
        };

        let res = run_ps(&script);
        if res.exit_code == 0 {
            Ok(())
        } else if res.exit_code == 2 {
            Err(ChargeError::Unsupported)
        } else if looks_like_access_denied(&res.stderr) {
            Err(ChargeError::AccessDenied)
        } else {
            Err(ChargeError::CommandFailed(res.stderr))
        }
    }
}

impl ChargeControlBackend for DellWmiBackend {
    fn vendor_name(&self) -> &'static str {
        "Dell"
    }

    fn supports_exact_hold(&self) -> bool {
        false
    }

    fn detect(&self) -> DetectStatus {
        let script = r#"$ErrorActionPreference = 'Stop'
$svc = Get-CimInstance -Namespace root\dcim\sysman -ClassName DCIM_BIOSService | Select-Object -First 1
if (-not $svc) { exit 2 }
$attr = Get-CimInstance -Namespace root\dcim\sysman -ClassName DCIM_BIOSEnumeration | Where-Object { $_.AttributeName -eq 'PrimaryBattChargeCfg' } | Select-Object -First 1
if ($attr) { Write-Output 'OK' } else { exit 2 }"#;
        let res = run_ps(script);
        if res.exit_code == 0 && res.stdout.contains("OK") {
            if is_process_elevated() {
                DetectStatus::Supported
            } else {
                DetectStatus::RequiresAdmin
            }
        } else if looks_like_access_denied(&res.stderr) {
            DetectStatus::RequiresAdmin
        } else {
            DetectStatus::Unsupported
        }
    }

    fn get_mode(&self) -> Result<ChargeMode, ChargeError> {
        let script = r#"$ErrorActionPreference = 'Stop'
$a = Get-CimInstance -Namespace root\dcim\sysman -ClassName DCIM_BIOSEnumeration | Where-Object { $_.AttributeName -eq 'PrimaryBattChargeCfg' } | Select-Object -First 1
if (-not $a) { exit 4 }
$cur = ($a.CurrentValue | Select-Object -First 1)
Write-Output "VAL=$cur""#;
        let res = run_ps(script);
        if res.exit_code == 0 {
            let l = res.stdout.to_ascii_lowercase();
            if l.contains("custom") || l.contains("=3") {
                return Ok(ChargeMode::Limit(80));
            } else if l.contains("standard") || l.contains("=1") {
                return Ok(ChargeMode::Normal);
            }
        }
        Err(ChargeError::ReadbackUnsupported)
    }

    fn set_normal(&self) -> Result<(), ChargeError> {
        Self::set_dell_charge(None)
    }

    fn set_hold_or_limit(&self, percent: u8) -> Result<ChargeMode, ChargeError> {
        let clamped = percent.clamp(55, 100);
        Self::set_dell_charge(Some(clamped))?;
        Ok(ChargeMode::Limit(clamped))
    }
}

// ============================================================================
// 5. Acer / MSI / Generic Best-Effort Fallback Backend
//    - Acer: root\WMI -> BatteryControl (SetBatteryHealthControl / GetBatteryHealthControlStatus)
//    - Generic / MSI: best-effort probe for ACPI/WMI battery charge control classes
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum GenericVariant {
    AcerBatteryControl,
    MsiOrGenericWmi,
}

pub struct GenericWmiBackend {
    variant: GenericVariant,
    label: &'static str,
}

impl GenericWmiBackend {
    pub fn acer() -> Self {
        Self {
            variant: GenericVariant::AcerBatteryControl,
            label: "Acer",
        }
    }

    pub fn generic(label: &'static str) -> Self {
        Self {
            variant: GenericVariant::MsiOrGenericWmi,
            label,
        }
    }
}

impl ChargeControlBackend for GenericWmiBackend {
    fn vendor_name(&self) -> &'static str {
        self.label
    }

    fn supports_exact_hold(&self) -> bool {
        false
    }

    fn detect(&self) -> DetectStatus {
        let script = match self.variant {
            GenericVariant::AcerBatteryControl => {
                r#"$ErrorActionPreference = 'Stop'
$bc = Get-CimInstance -Namespace root\WMI -ClassName BatteryControl | Select-Object -First 1
if ($bc) { Write-Output 'OK' } else { exit 2 }"#
            }
            GenericVariant::MsiOrGenericWmi => {
                r#"$ErrorActionPreference = 'Stop'
foreach ($cls in @('BatteryControl', 'BatteryChargeControl', 'BatteryHealthControl', 'MSI_BatteryControl')) {
  $inst = Get-CimInstance -Namespace root\WMI -ClassName $cls -ErrorAction SilentlyContinue | Select-Object -First 1
  if ($inst) { Write-Output "OK:$cls"; exit 0 }
}
exit 2"#
            }
        };
        let res = run_ps(script);
        if res.exit_code == 0 && res.stdout.contains("OK") {
            if is_process_elevated() {
                DetectStatus::Supported
            } else {
                DetectStatus::RequiresAdmin
            }
        } else if looks_like_access_denied(&res.stderr) {
            DetectStatus::RequiresAdmin
        } else {
            DetectStatus::Unsupported
        }
    }

    fn get_mode(&self) -> Result<ChargeMode, ChargeError> {
        if self.variant == GenericVariant::AcerBatteryControl {
            let script = r#"$ErrorActionPreference = 'Stop'
$bc = Get-CimInstance -Namespace root\WMI -ClassName BatteryControl | Select-Object -First 1
if (-not $bc) { exit 4 }
$res = Invoke-CimMethod -InputObject $bc -MethodName GetBatteryHealthControlStatus -Arguments @{uBatteryNo=[byte]1; uFunctionQuery=[byte]1; uReservedIn=[byte[]]@(0,0,0,0,0)}
Write-Output "ST=$($res.uFunctionStatus)""#;
            let res = run_ps(script);
            if res.exit_code == 0 {
                if res.stdout.contains("ST=1") {
                    return Ok(ChargeMode::Limit(80));
                } else if res.stdout.contains("ST=0") {
                    return Ok(ChargeMode::Normal);
                }
            }
        }
        Err(ChargeError::ReadbackUnsupported)
    }

    fn set_normal(&self) -> Result<(), ChargeError> {
        let script = match self.variant {
            GenericVariant::AcerBatteryControl => {
                r#"$ErrorActionPreference = 'Stop'
$bc = Get-CimInstance -Namespace root\WMI -ClassName BatteryControl | Select-Object -First 1
if (-not $bc) { exit 2 }
$null = Invoke-CimMethod -InputObject $bc -MethodName SetBatteryHealthControl -Arguments @{uBatteryNo=[byte]1; uFunctionMask=[byte]1; uFunctionStatus=[byte]0; uReservedIn=[byte[]]@(0,0,0,0,0)}"#
            }
            GenericVariant::MsiOrGenericWmi => {
                r#"$ErrorActionPreference = 'Stop'
$bc = Get-CimInstance -Namespace root\WMI -ClassName BatteryControl -ErrorAction SilentlyContinue | Select-Object -First 1
if ($bc) {
  $null = Invoke-CimMethod -InputObject $bc -MethodName SetBatteryHealthControl -Arguments @{uBatteryNo=[byte]1; uFunctionMask=[byte]1; uFunctionStatus=[byte]0; uReservedIn=[byte[]]@(0,0,0,0,0)}
  exit 0
}
exit 2"#
            }
        };
        let res = run_ps(script);
        if res.exit_code == 0 {
            Ok(())
        } else if res.exit_code == 2 {
            Err(ChargeError::Unsupported)
        } else if looks_like_access_denied(&res.stderr) {
            Err(ChargeError::AccessDenied)
        } else {
            Err(ChargeError::CommandFailed(res.stderr))
        }
    }

    fn set_hold_or_limit(&self, _percent: u8) -> Result<ChargeMode, ChargeError> {
        let script = match self.variant {
            GenericVariant::AcerBatteryControl => {
                r#"$ErrorActionPreference = 'Stop'
$bc = Get-CimInstance -Namespace root\WMI -ClassName BatteryControl | Select-Object -First 1
if (-not $bc) { exit 2 }
$null = Invoke-CimMethod -InputObject $bc -MethodName SetBatteryHealthControl -Arguments @{uBatteryNo=[byte]1; uFunctionMask=[byte]1; uFunctionStatus=[byte]1; uReservedIn=[byte[]]@(0,0,0,0,0)}"#
            }
            GenericVariant::MsiOrGenericWmi => {
                r#"$ErrorActionPreference = 'Stop'
$bc = Get-CimInstance -Namespace root\WMI -ClassName BatteryControl -ErrorAction SilentlyContinue | Select-Object -First 1
if ($bc) {
  $null = Invoke-CimMethod -InputObject $bc -MethodName SetBatteryHealthControl -Arguments @{uBatteryNo=[byte]1; uFunctionMask=[byte]1; uFunctionStatus=[byte]1; uReservedIn=[byte[]]@(0,0,0,0,0)}
  exit 0
}
exit 2"#
            }
        };
        let res = run_ps(script);
        if res.exit_code == 0 {
            Ok(ChargeMode::Limit(80))
        } else if res.exit_code == 2 {
            Err(ChargeError::Unsupported)
        } else if looks_like_access_denied(&res.stderr) {
            Err(ChargeError::AccessDenied)
        } else {
            Err(ChargeError::CommandFailed(res.stderr))
        }
    }
}

// ============================================================================
// Auto-Detection across Multi-Vendor Backends
// ============================================================================

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HardwareAvailability {
    Supported {
        vendor: &'static str,
        supports_exact_hold: bool,
    },
    RequiresAdmin {
        vendor: &'static str,
    },
    NoBattery,
    Unsupported,
}

pub fn detect_system_backend(
    has_battery: bool,
) -> (HardwareAvailability, Option<Box<dyn ChargeControlBackend>>) {
    if !has_battery {
        return (HardwareAvailability::NoBattery, None);
    }

    let bios = read_bios_vendor_info();
    detect_backend_for_bios(&bios)
}

fn detect_backend_for_bios(
    bios: &BiosVendorInfo,
) -> (HardwareAvailability, Option<Box<dyn ChargeControlBackend>>) {
    let mfg = bios.manufacturer.to_ascii_lowercase();
    let prod = bios.product_name.to_ascii_lowercase();
    let combined = format!("{mfg} {prod}");

    // Order candidates starting with the detected OEM to avoid unnecessary WMI probes
    let candidates: Vec<Box<dyn ChargeControlBackend>> = if combined.contains("hp")
        || combined.contains("hewlett")
        || combined.contains("omnibook")
        || combined.contains("elitebook")
        || combined.contains("probook")
        || combined.contains("spectre")
        || combined.contains("envy")
        || combined.contains("pavilion")
        || combined.contains("omen")
        || combined.contains("victus")
    {
        vec![Box::new(HpWmiBackend)]
    } else if combined.contains("asus")
        || combined.contains("zenbook")
        || combined.contains("vivobook")
        || combined.contains("rog")
        || combined.contains("tuf")
    {
        vec![Box::new(AsusBackend)]
    } else if combined.contains("lenovo")
        || combined.contains("thinkpad")
        || combined.contains("ideapad")
        || combined.contains("yoga")
        || combined.contains("legion")
    {
        vec![Box::new(LenovoBackend)]
    } else if combined.contains("dell")
        || combined.contains("latitude")
        || combined.contains("xps")
        || combined.contains("inspiron")
        || combined.contains("precision")
    {
        vec![Box::new(DellWmiBackend)]
    } else if combined.contains("acer") {
        vec![Box::new(GenericWmiBackend::acer())]
    } else if combined.contains("msi") || combined.contains("micro-star") {
        vec![Box::new(GenericWmiBackend::generic("MSI"))]
    } else {
        vec![Box::new(GenericWmiBackend::generic("ACPI/WMI"))]
    };

    for backend in candidates {
        match backend.detect() {
            DetectStatus::Supported => {
                let avail = HardwareAvailability::Supported {
                    vendor: backend.vendor_name(),
                    supports_exact_hold: backend.supports_exact_hold(),
                };
                return (avail, Some(backend));
            }
            DetectStatus::RequiresAdmin => {
                let avail = HardwareAvailability::RequiresAdmin {
                    vendor: backend.vendor_name(),
                };
                return (avail, None);
            }
            DetectStatus::Unsupported => {}
        }
    }

    (HardwareAvailability::Unsupported, None)
}

// ============================================================================
// Event-Driven Smart Dock Charge Hold Controller (0% Idle CPU, Strict Fail-Safe)
// ============================================================================

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SmartDockPhase {
    Disabled,
    WaitingForDock,
    ChargingToLimit {
        target_percent: u8,
        current_percent: i32,
    },
    VerifyingBypass {
        target_percent: u8,
        locked_percent: i32,
        applied_mode: ChargeMode,
    },
    BypassActive {
        locked_percent: i32,
        applied_mode: ChargeMode,
        rate_mw: Option<i32>,
        last_power_state: u32,
        oscillation_count: u8,
    },
    FailSafeTripped(FailSafeReason),
}

#[derive(Debug, Default)]
pub struct DockEffect {
    pub arm_verify_timer_ms: Option<u32>,
    pub cancel_verify_timer: bool,
    pub disable_setting_and_save: bool,
    pub logs: Vec<String>,
    pub toast: Option<String>,
}

pub struct SmartDockController {
    availability: HardwareAvailability,
    backend: Option<Box<dyn ChargeControlBackend>>,
    phase: SmartDockPhase,
    last_docked: bool,
}

impl SmartDockController {
    pub fn new(
        availability: HardwareAvailability,
        backend: Option<Box<dyn ChargeControlBackend>>,
    ) -> Self {
        Self {
            availability,
            backend,
            phase: SmartDockPhase::Disabled,
            last_docked: false,
        }
    }

    pub fn detect_system(has_battery: bool) -> Self {
        let (avail, backend) = detect_system_backend(has_battery);
        Self::new(avail, backend)
    }

    pub fn availability(&self) -> &HardwareAvailability {
        &self.availability
    }

    #[cfg(test)]
    pub fn phase(&self) -> &SmartDockPhase {
        &self.phase
    }

    pub fn can_toggle(&self) -> bool {
        matches!(self.availability, HardwareAvailability::Supported { .. })
            && self.backend.is_some()
            && !matches!(self.phase, SmartDockPhase::FailSafeTripped(_))
    }

    pub fn header_badge(&self) -> Option<String> {
        match self.phase {
            SmartDockPhase::BypassActive {
                locked_percent,
                applied_mode,
                ..
            } => match applied_mode {
                ChargeMode::Hold => Some(format!("Hold {locked_percent}%")),
                ChargeMode::Limit(p) => Some(format!("Limit {p}%")),
                ChargeMode::Normal => None,
            },
            SmartDockPhase::VerifyingBypass { .. } => Some("Verifying Bypass...".into()),
            _ => None,
        }
    }

    /// Primary subtitle shown inside the Smart Dock Charge Hold toggle card.
    pub fn ui_status_line(&self, enabled: bool, limit_percent: u8) -> String {
        if let SmartDockPhase::FailSafeTripped(ref reason) = self.phase {
            return reason.short_notice().to_string();
        }
        match self.availability {
            HardwareAvailability::NoBattery => {
                "Disabled: No system battery detected.".into()
            }
            HardwareAvailability::Unsupported => {
                "Disabled: Not supported on this device.".into()
            }
            HardwareAvailability::RequiresAdmin { vendor } => {
                format!("Disabled [{vendor}]: Administrator rights required.")
            }
            HardwareAvailability::Supported {
                vendor,
                supports_exact_hold,
            } => {
                if !enabled {
                    let mode_hint = if supports_exact_hold {
                        format!("Holds at ≥{limit_percent}% when docked")
                    } else {
                        format!("Caps at {limit_percent}% when docked")
                    };
                    return format!("Ready [{vendor}] · {mode_hint} (AC + ext. display)");
                }
                match self.phase {
                    SmartDockPhase::Disabled | SmartDockPhase::WaitingForDock => {
                        format!("Waiting for dock [{vendor}] · AC + external display")
                    }
                    SmartDockPhase::ChargingToLimit {
                        target_percent,
                        current_percent,
                    } => {
                        format!(
                            "Charging [{vendor}] · {current_percent}% → {target_percent}% (will hold)"
                        )
                    }
                    SmartDockPhase::VerifyingBypass { locked_percent, .. } => {
                        format!(
                            "Verifying bypass [{vendor}] at {locked_percent}% · checking current..."
                        )
                    }
                    SmartDockPhase::BypassActive {
                        locked_percent,
                        applied_mode,
                        rate_mw,
                        ..
                    } => {
                        let mw_note = match rate_mw {
                            Some(mw) => format!(" ({mw} mW)"),
                            None => String::new(),
                        };
                        match applied_mode {
                            ChargeMode::Hold => format!(
                                "Active [{vendor}] · Bypass verified at {locked_percent}%{mw_note}"
                            ),
                            ChargeMode::Limit(p) => format!(
                                "Active [{vendor}] · {p}% limit verified at {locked_percent}%{mw_note}"
                            ),
                            ChargeMode::Normal => format!("Waiting for dock [{vendor}]"),
                        }
                    }
                    SmartDockPhase::FailSafeTripped(ref r) => r.short_notice().to_string(),
                }
            }
        }
    }

    /// Optional extra notice shown directly underneath the toggle when greyed out.
    pub fn disabled_notice(&self) -> Option<String> {
        if let SmartDockPhase::FailSafeTripped(ref reason) = self.phase {
            return Some(reason.short_notice().to_string());
        }
        match self.availability {
            HardwareAvailability::RequiresAdmin { .. } => {
                Some("Tip: Launch PowerOpt as Administrator to enable EC charge control.".into())
            }
            HardwareAvailability::Unsupported => {
                Some("No supported HP / ASUS / Lenovo / Dell / ACPI charge-control interface found.".into())
            }
            HardwareAvailability::NoBattery => {
                Some("Smart Dock Charge Hold requires a laptop with an internal battery.".into())
            }
            HardwareAvailability::Supported { .. } => None,
        }
    }

    /// Called on startup, `WM_POWERBROADCAST`, `WM_DISPLAYCHANGE`, `WM_DEVICECHANGE`, or when
    /// the user toggles the feature / changes the preferred limit.
    pub fn on_environment_event(
        &mut self,
        enabled: bool,
        limit_percent: u8,
        telemetry: &BatteryTelemetry,
        has_external_display: bool,
        source: &str,
    ) -> DockEffect {
        let mut eff = DockEffect::default();
        let limit = limit_percent.clamp(50, 95);
        let docked = telemetry.is_ac_online && has_external_display && telemetry.has_battery;

        if matches!(self.phase, SmartDockPhase::FailSafeTripped(_)) {
            self.last_docked = docked;
            return eff;
        }

        if !self.can_toggle() {
            self.phase = SmartDockPhase::Disabled;
            self.last_docked = docked;
            return eff;
        }

        if !enabled {
            let was_holding = matches!(
                self.phase,
                SmartDockPhase::VerifyingBypass { .. } | SmartDockPhase::BypassActive { .. }
            );
            self.phase = SmartDockPhase::Disabled;
            self.last_docked = docked;
            if was_holding {
                eff.cancel_verify_timer = true;
                self.restore_normal(&mut eff, source, "Feature disabled");
            }
            return eff;
        }

        // Case 1: Undocked (AC removed OR no external monitor)
        if !docked {
            let was_holding = matches!(
                self.phase,
                SmartDockPhase::VerifyingBypass { .. } | SmartDockPhase::BypassActive { .. }
            );
            self.phase = SmartDockPhase::WaitingForDock;
            if was_holding || self.last_docked {
                eff.cancel_verify_timer = true;
                if was_holding {
                    self.restore_normal(
                        &mut eff,
                        source,
                        "Undocked (AC or external monitor removed)",
                    );
                } else {
                    eff.logs.push(format!(
                        "[{source}] Smart Dock: Undocked → normal charging active."
                    ));
                }
            }
            self.last_docked = false;
            return eff;
        }

        // Case 2: Docked (AC online + external display connected)
        self.last_docked = true;
        let pct = telemetry.battery_percent;
        if pct < 0 {
            return eff;
        }

        // If already in BypassActive, run strict event-driven micro-cycling & safety guard!
        if let SmartDockPhase::BypassActive {
            locked_percent,
            applied_mode,
            last_power_state,
            oscillation_count,
            ..
        } = self.phase
        {
            return self.check_runtime_safety(
                locked_percent,
                applied_mode,
                last_power_state,
                oscillation_count,
                limit,
                telemetry,
                source,
            );
        }

        // If currently waiting for the one-shot verify timer, don't re-send command yet
        if matches!(self.phase, SmartDockPhase::VerifyingBypass { .. }) {
            return eff;
        }

        // Under threshold -> charge normally until limit is reached
        if pct < limit as i32 {
            self.phase = SmartDockPhase::ChargingToLimit {
                target_percent: limit,
                current_percent: pct,
            };
            return eff;
        }

        // At or above threshold -> activate Hold (if EC supports exact hold) or fixed Limit
        let Some(ref backend) = self.backend else {
            return eff;
        };
        let vendor = backend.vendor_name();
        match backend.set_hold_or_limit(limit) {
            Ok(applied_mode) => {
                let mode_desc = match applied_mode {
                    ChargeMode::Hold => format!("Hold/Bypass at {pct}%"),
                    ChargeMode::Limit(p) => format!("{p}% limit (battery at {pct}%)"),
                    ChargeMode::Normal => "Normal".into(),
                };
                eff.logs.push(format!(
                    "[{source}] Smart Dock [{vendor}]: Engaged {mode_desc} — verifying true bypass..."
                ));
                eff.toast = Some(format!(
                    "Smart Dock [{vendor}]: Verifying bypass at {pct}%..."
                ));
                self.phase = SmartDockPhase::VerifyingBypass {
                    target_percent: limit,
                    locked_percent: pct,
                    applied_mode,
                };
                eff.arm_verify_timer_ms = Some(BYPASS_VERIFY_DELAY_MS);
            }
            Err(ChargeError::AccessDenied) => {
                self.availability = HardwareAvailability::RequiresAdmin { vendor };
                self.backend = None;
                self.phase = SmartDockPhase::Disabled;
                eff.disable_setting_and_save = true;
                eff.logs.push(format!(
                    "[{source}] Smart Dock [{vendor}]: Access denied — Administrator rights required."
                ));
                eff.toast = Some("Smart Dock disabled: Administrator rights required.".into());
            }
            Err(err) => {
                self.trip_fail_safe(
                    FailSafeReason::CommandFailed(err.to_string()),
                    &mut eff,
                    source,
                );
            }
        }
        eff
    }

    /// Called once when the one-shot `BYPASS_VERIFY_DELAY_MS` timer fires.
    pub fn on_verify_timer(
        &mut self,
        telemetry: &BatteryTelemetry,
        has_external_display: bool,
    ) -> DockEffect {
        let mut eff = DockEffect::default();
        eff.cancel_verify_timer = true;

        let SmartDockPhase::VerifyingBypass {
            locked_percent,
            applied_mode,
            ..
        } = self.phase
        else {
            return eff;
        };

        // If user undocked during the verification delay, revert cleanly to Normal
        if !telemetry.is_ac_online || !has_external_display {
            self.phase = SmartDockPhase::WaitingForDock;
            self.last_docked = false;
            self.restore_normal(&mut eff, "Verify", "Undocked during bypass verification");
            return eff;
        }

        let Some(ref backend) = self.backend else {
            return eff;
        };
        let vendor = backend.vendor_name();

        match backend.verify_bypass_active(telemetry, applied_mode) {
            VerifyOutcome::Verified { rate_mw } => {
                let current_pct = if telemetry.battery_percent >= 0 {
                    telemetry.battery_percent
                } else {
                    locked_percent
                };
                self.phase = SmartDockPhase::BypassActive {
                    locked_percent: current_pct,
                    applied_mode,
                    rate_mw,
                    last_power_state: telemetry.power_state,
                    oscillation_count: 0,
                };
                let rate_str = rate_mw
                    .map(|r| format!("{r} mW"))
                    .unwrap_or_else(|| "0 mW (idle)".into());
                eff.logs.push(format!(
                    "[Verify] Smart Dock [{vendor}]: True bypass verified at {current_pct}% (rate: {rate_str})."
                ));
                eff.toast = Some(format!(
                    "Smart Dock [{vendor}]: Bypass verified at {current_pct}%."
                ));
            }
            VerifyOutcome::Failed(reason) => {
                self.trip_fail_safe(reason, &mut eff, "Verify");
            }
        }
        eff
    }

    /// Cleanly restores normal EC charging when the application exits.
    pub fn on_app_exit(&mut self) {
        if matches!(
            self.phase,
            SmartDockPhase::VerifyingBypass { .. } | SmartDockPhase::BypassActive { .. }
        ) {
            if let Some(ref backend) = self.backend {
                let _ = backend.set_normal();
            }
            self.phase = SmartDockPhase::Disabled;
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn check_runtime_safety(
        &mut self,
        locked_percent: i32,
        applied_mode: ChargeMode,
        last_power_state: u32,
        mut oscillation_count: u8,
        limit: u8,
        telemetry: &BatteryTelemetry,
        source: &str,
    ) -> DockEffect {
        let mut eff = DockEffect::default();
        let cur_pct = telemetry.battery_percent;

        // 1. Check for battery drain while on AC (not true bypass!)
        if cur_pct >= 0 && (cur_pct <= locked_percent - 2 || cur_pct < limit as i32 - 2) {
            self.trip_fail_safe(
                FailSafeReason::BatteryDrainingOnAc {
                    locked: locked_percent,
                    current: cur_pct,
                },
                &mut eff,
                source,
            );
            return eff;
        }

        // 2. Check if battery continued charging past the held percentage
        if cur_pct >= 0 && cur_pct >= locked_percent + 2 && cur_pct > limit as i32 + 1 {
            self.trip_fail_safe(
                FailSafeReason::BatteryOvercharged {
                    locked: locked_percent,
                    current: cur_pct,
                },
                &mut eff,
                source,
            );
            return eff;
        }

        // 3. Check for active discharging or micro-cycling oscillation while on AC
        if telemetry.has_ioctl_data {
            let discharging = telemetry.is_discharging_flag()
                || telemetry.rate_mw.map(|r| r < -UNSAFE_CURRENT_MW).unwrap_or(false);
            let charging = telemetry.is_charging_flag()
                || telemetry.rate_mw.map(|r| r > UNSAFE_CURRENT_MW).unwrap_or(false);

            let prev_chg_mask = last_power_state & (BATTERY_CHARGING | BATTERY_DISCHARGING);
            let cur_chg_mask = telemetry.power_state & (BATTERY_CHARGING | BATTERY_DISCHARGING);

            if discharging {
                // Discharging on AC while Hold is active is immediately unsafe (micro-cycling / fake bypass)
                self.trip_fail_safe(
                    if oscillation_count > 0 {
                        FailSafeReason::MicroCyclingDetected
                    } else {
                        FailSafeReason::DischargingOnAc(telemetry.rate_mw)
                    },
                    &mut eff,
                    source,
                );
                return eff;
            }

            if charging {
                if prev_chg_mask != cur_chg_mask {
                    oscillation_count = oscillation_count.saturating_add(1);
                }
                if oscillation_count >= 2
                    || telemetry.rate_mw.map(|r| r > UNSAFE_CURRENT_MW).unwrap_or(false)
                {
                    self.trip_fail_safe(
                        if oscillation_count >= 2 {
                            FailSafeReason::MicroCyclingDetected
                        } else {
                            FailSafeReason::StillCharging(telemetry.rate_mw)
                        },
                        &mut eff,
                        source,
                    );
                    return eff;
                }
            }

            self.phase = SmartDockPhase::BypassActive {
                locked_percent,
                applied_mode,
                rate_mw: telemetry.rate_mw,
                last_power_state: telemetry.power_state,
                oscillation_count,
            };
        }
        eff
    }

    fn restore_normal(&self, eff: &mut DockEffect, source: &str, reason: &str) {
        if let Some(ref backend) = self.backend {
            let vendor = backend.vendor_name();
            match backend.set_normal() {
                Ok(()) => {
                    eff.logs.push(format!(
                        "[{source}] Smart Dock [{vendor}]: Restored Normal charging ({reason})."
                    ));
                    eff.toast = Some(format!("Smart Dock [{vendor}]: Normal charging restored."));
                }
                Err(e) => {
                    eff.logs.push(format!(
                        "[{source}] Smart Dock [{vendor}]: Restore Normal warning: {e}"
                    ));
                }
            }
        }
    }

    fn trip_fail_safe(&mut self, reason: FailSafeReason, eff: &mut DockEffect, source: &str) {
        eff.cancel_verify_timer = true;
        eff.disable_setting_and_save = true;
        let detail = reason.log_detail();
        if let Some(ref backend) = self.backend {
            let vendor = backend.vendor_name();
            let revert_note = match backend.set_normal() {
                Ok(()) => "reverted EC to Normal charging",
                Err(_) => "attempted EC revert to Normal",
            };
            eff.logs.push(format!(
                "[{source}] Smart Dock FAIL-SAFE [{vendor}]: {detail} → {revert_note}."
            ));
        } else {
            eff.logs
                .push(format!("[{source}] Smart Dock FAIL-SAFE: {detail}."));
        }
        eff.toast = Some(reason.short_notice().to_string());
        self.phase = SmartDockPhase::FailSafeTripped(reason);
    }
}

// ============================================================================
// Unit Tests: Detection, Dock/Undock Transitions, Strict Bypass & Fail-Safe
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;
    use crate::battery::FLAG_BATTERY_POWER_ON_LINE as BATTERY_POWER_ON_LINE;
    use std::cell::{Cell, RefCell};
    use std::rc::Rc;

    struct MockLog {
        normal_calls: Cell<u32>,
        hold_calls: RefCell<Vec<u8>>,
        mode_readback: RefCell<Result<ChargeMode, ChargeError>>,
        fail_set_hold: Cell<bool>,
    }

    struct MockBackend {
        vendor: &'static str,
        exact_hold: bool,
        log: Rc<MockLog>,
    }

    impl MockBackend {
        fn new(vendor: &'static str, exact_hold: bool) -> (Self, Rc<MockLog>) {
            let log = Rc::new(MockLog {
                normal_calls: Cell::new(0),
                hold_calls: RefCell::new(Vec::new()),
                mode_readback: RefCell::new(Err(ChargeError::ReadbackUnsupported)),
                fail_set_hold: Cell::new(false),
            });
            (
                Self {
                    vendor,
                    exact_hold,
                    log: Rc::clone(&log),
                },
                log,
            )
        }
    }

    impl ChargeControlBackend for MockBackend {
        fn vendor_name(&self) -> &'static str {
            self.vendor
        }
        fn supports_exact_hold(&self) -> bool {
            self.exact_hold
        }
        fn detect(&self) -> DetectStatus {
            DetectStatus::Supported
        }
        fn get_mode(&self) -> Result<ChargeMode, ChargeError> {
            self.log.mode_readback.borrow().clone()
        }
        fn set_normal(&self) -> Result<(), ChargeError> {
            self.log.normal_calls.set(self.log.normal_calls.get() + 1);
            Ok(())
        }
        fn set_hold_or_limit(&self, percent: u8) -> Result<ChargeMode, ChargeError> {
            if self.log.fail_set_hold.get() {
                return Err(ChargeError::CommandFailed("simulated EC error".into()));
            }
            self.log.hold_calls.borrow_mut().push(percent);
            Ok(if self.exact_hold {
                ChargeMode::Hold
            } else {
                ChargeMode::Limit(percent)
            })
        }
    }

    fn telemetry_ac(pct: i32, power_state: u32, rate_mw: Option<i32>) -> BatteryTelemetry {
        BatteryTelemetry {
            has_battery: true,
            is_ac_online: true,
            battery_percent: pct,
            has_ioctl_data: true,
            power_state: BATTERY_POWER_ON_LINE | power_state,
            rate_mw,
            capacity_mwh: Some(45000),
            voltage_mv: Some(15400),
        }
    }

    fn telemetry_dc(pct: i32) -> BatteryTelemetry {
        BatteryTelemetry {
            has_battery: true,
            is_ac_online: false,
            battery_percent: pct,
            has_ioctl_data: true,
            power_state: BATTERY_DISCHARGING,
            rate_mw: Some(-8500),
            capacity_mwh: Some(45000),
            voltage_mv: Some(15100),
        }
    }

    #[test]
    fn docked_under_80_charges_then_holds_at_80_and_restores_on_undock() {
        let (mock, log) = MockBackend::new("HP", true);
        let mut ctrl = SmartDockController::new(
            HardwareAvailability::Supported {
                vendor: "HP",
                supports_exact_hold: true,
            },
            Some(Box::new(mock)),
        );

        // 1. Docked at 65% -> stays Normal, charges toward 80%
        let e1 = ctrl.on_environment_event(
            true,
            80,
            &telemetry_ac(65, BATTERY_CHARGING, Some(22000)),
            true,
            "Test",
        );
        assert!(e1.arm_verify_timer_ms.is_none());
        assert_eq!(log.hold_calls.borrow().len(), 0);
        assert_eq!(
            ctrl.phase(),
            &SmartDockPhase::ChargingToLimit {
                target_percent: 80,
                current_percent: 65
            }
        );

        // 2. Reaches 80% -> sends Hold and arms one-shot verify timer
        let e2 = ctrl.on_environment_event(
            true,
            80,
            &telemetry_ac(80, BATTERY_CHARGING, Some(18000)),
            true,
            "Test",
        );
        assert_eq!(e2.arm_verify_timer_ms, Some(BYPASS_VERIFY_DELAY_MS));
        assert_eq!(*log.hold_calls.borrow(), vec![80]);
        assert!(matches!(ctrl.phase(), SmartDockPhase::VerifyingBypass { .. }));

        // 3. One-shot timer fires with 0 mW & !BATTERY_CHARGING -> BypassActive
        let e3 = ctrl.on_verify_timer(&telemetry_ac(80, 0, Some(0)), true);
        assert!(e3.cancel_verify_timer);
        assert!(!e3.disable_setting_and_save);
        assert!(matches!(
            ctrl.phase(),
            SmartDockPhase::BypassActive {
                locked_percent: 80,
                applied_mode: ChargeMode::Hold,
                ..
            }
        ));

        // 4. Undock (external monitor removed while still on AC) -> restores Normal
        let e4 = ctrl.on_environment_event(true, 80, &telemetry_ac(80, 0, Some(0)), false, "Display");
        assert_eq!(log.normal_calls.get(), 1);
        assert_eq!(ctrl.phase(), &SmartDockPhase::WaitingForDock);
        assert!(e4.cancel_verify_timer);
    }

    #[test]
    fn docked_above_80_holds_exact_percent_on_hp_and_sets_80_limit_on_asus() {
        // HP: holds at 88%
        let (hp_mock, hp_log) = MockBackend::new("HP", true);
        let mut hp_ctrl = SmartDockController::new(
            HardwareAvailability::Supported {
                vendor: "HP",
                supports_exact_hold: true,
            },
            Some(Box::new(hp_mock)),
        );
        let e = hp_ctrl.on_environment_event(
            true,
            80,
            &telemetry_ac(88, BATTERY_CHARGING, Some(12000)),
            true,
            "Dock",
        );
        assert_eq!(e.arm_verify_timer_ms, Some(BYPASS_VERIFY_DELAY_MS));
        let _ = hp_ctrl.on_verify_timer(&telemetry_ac(88, 0, Some(0)), true);
        assert!(hp_ctrl.ui_status_line(true, 80).contains("Bypass verified at 88%"));
        assert_eq!(hp_log.normal_calls.get(), 0);

        // ASUS: sets fixed 80% limit even at 88%
        let (asus_mock, asus_log) = MockBackend::new("ASUS", false);
        let mut asus_ctrl = SmartDockController::new(
            HardwareAvailability::Supported {
                vendor: "ASUS",
                supports_exact_hold: false,
            },
            Some(Box::new(asus_mock)),
        );
        let _ = asus_ctrl.on_environment_event(
            true,
            80,
            &telemetry_ac(88, BATTERY_CHARGING, Some(10000)),
            true,
            "Dock",
        );
        let _ = asus_ctrl.on_verify_timer(&telemetry_ac(88, 0, Some(0)), true);
        assert_eq!(*asus_log.hold_calls.borrow(), vec![80]);
        assert!(asus_ctrl.ui_status_line(true, 80).contains("80% limit verified at 88%"));

        // Unplug AC -> restores Normal
        let _ = asus_ctrl.on_environment_event(true, 80, &telemetry_dc(88), true, "Unplug");
        assert_eq!(asus_log.normal_calls.get(), 1);
    }

    #[test]
    fn bypass_verification_failure_trips_failsafe_and_reverts_to_normal() {
        let (mock, log) = MockBackend::new("HP", true);
        let mut ctrl = SmartDockController::new(
            HardwareAvailability::Supported {
                vendor: "HP",
                supports_exact_hold: true,
            },
            Some(Box::new(mock)),
        );

        let _ = ctrl.on_environment_event(
            true,
            80,
            &telemetry_ac(85, BATTERY_CHARGING, Some(15000)),
            true,
            "Dock",
        );
        // After 3.5s, battery is STILL charging at +14000 mW -> FAIL-SAFE!
        let eff = ctrl.on_verify_timer(
            &telemetry_ac(85, BATTERY_CHARGING, Some(14000)),
            true,
        );
        assert!(eff.disable_setting_and_save);
        assert_eq!(log.normal_calls.get(), 1);
        assert!(!ctrl.can_toggle());
        assert!(matches!(
            ctrl.phase(),
            SmartDockPhase::FailSafeTripped(FailSafeReason::StillCharging(_))
        ));
        assert!(ctrl.ui_status_line(false, 80).contains("True bypass not verified"));
    }

    #[test]
    fn micro_cycling_or_ac_drain_during_active_hold_trips_failsafe() {
        let (mock, log) = MockBackend::new("Lenovo", true);
        let mut ctrl = SmartDockController::new(
            HardwareAvailability::Supported {
                vendor: "Lenovo",
                supports_exact_hold: true,
            },
            Some(Box::new(mock)),
        );

        let _ = ctrl.on_environment_event(
            true,
            80,
            &telemetry_ac(84, BATTERY_CHARGING, Some(12000)),
            true,
            "Dock",
        );
        let _ = ctrl.on_verify_timer(&telemetry_ac(84, 0, Some(0)), true);
        assert!(matches!(ctrl.phase(), SmartDockPhase::BypassActive { .. }));

        // Battery starts discharging while on AC -> immediately trip fail-safe & revert to Normal
        let eff = ctrl.on_environment_event(
            true,
            80,
            &telemetry_ac(84, BATTERY_DISCHARGING, Some(-4500)),
            true,
            "PowerEvent",
        );
        assert!(eff.disable_setting_and_save);
        assert_eq!(log.normal_calls.get(), 1);
        assert!(!ctrl.can_toggle());
        assert!(matches!(
            ctrl.phase(),
            SmartDockPhase::FailSafeTripped(FailSafeReason::DischargingOnAc(_))
        ));
    }

    #[test]
    fn unsupported_and_requires_admin_disable_toggle_with_clear_notices() {
        let unsup = SmartDockController::new(HardwareAvailability::Unsupported, None);
        assert!(!unsup.can_toggle());
        assert!(unsup.ui_status_line(false, 80).contains("Not supported"));
        assert!(unsup.disabled_notice().is_some());

        let admin = SmartDockController::new(
            HardwareAvailability::RequiresAdmin { vendor: "HP" },
            None,
        );
        assert!(!admin.can_toggle());
        assert!(admin.ui_status_line(false, 80).contains("Administrator rights required"));
        assert!(admin.disabled_notice().unwrap().contains("Administrator"));
    }

    #[test]
    fn ec_readback_rejection_and_missing_telemetry_trip_failsafe() {
        // Case A: EC readback still returns Normal despite 0 mW
        let (mock_a, log_a) = MockBackend::new("Dell", false);
        *log_a.mode_readback.borrow_mut() = Ok(ChargeMode::Normal);
        let mut ctrl_a = SmartDockController::new(
            HardwareAvailability::Supported {
                vendor: "Dell",
                supports_exact_hold: false,
            },
            Some(Box::new(mock_a)),
        );
        let _ = ctrl_a.on_environment_event(
            true,
            80,
            &telemetry_ac(82, BATTERY_CHARGING, Some(8000)),
            true,
            "Dock",
        );
        let eff_a = ctrl_a.on_verify_timer(&telemetry_ac(82, 0, Some(0)), true);
        assert!(eff_a.disable_setting_and_save);
        assert_eq!(log_a.normal_calls.get(), 1);
        assert!(matches!(
            ctrl_a.phase(),
            SmartDockPhase::FailSafeTripped(FailSafeReason::EcRejectedMode)
        ));

        // Case B: IOCTL telemetry missing -> cannot prove true bypass -> fail-safe
        let (mock_b, log_b) = MockBackend::new("HP", true);
        let mut ctrl_b = SmartDockController::new(
            HardwareAvailability::Supported {
                vendor: "HP",
                supports_exact_hold: true,
            },
            Some(Box::new(mock_b)),
        );
        let _ = ctrl_b.on_environment_event(
            true,
            80,
            &telemetry_ac(85, BATTERY_CHARGING, Some(10000)),
            true,
            "Dock",
        );
        let no_ioctl = BatteryTelemetry {
            has_battery: true,
            is_ac_online: true,
            battery_percent: 85,
            has_ioctl_data: false,
            power_state: 0,
            rate_mw: None,
            capacity_mwh: None,
            voltage_mv: None,
        };
        let eff_b = ctrl_b.on_verify_timer(&no_ioctl, true);
        assert!(eff_b.disable_setting_and_save);
        assert_eq!(log_b.normal_calls.get(), 1);
        assert!(matches!(
            ctrl_b.phase(),
            SmartDockPhase::FailSafeTripped(FailSafeReason::TelemetryUnavailable)
        ));
    }

    #[test]
    fn ac_battery_drain_and_manual_disable_and_app_exit_restore_normal() {
        // Battery drops 88% -> 86% while on AC -> Fail-safe triggers set_normal()
        let (mock1, log1) = MockBackend::new("HP", true);
        let mut ctrl1 = SmartDockController::new(
            HardwareAvailability::Supported {
                vendor: "HP",
                supports_exact_hold: true,
            },
            Some(Box::new(mock1)),
        );
        let _ = ctrl1.on_environment_event(
            true,
            80,
            &telemetry_ac(88, BATTERY_CHARGING, Some(9000)),
            true,
            "Dock",
        );
        let _ = ctrl1.on_verify_timer(&telemetry_ac(88, 0, Some(0)), true);
        let eff = ctrl1.on_environment_event(true, 80, &telemetry_ac(86, 0, Some(0)), true, "Power");
        assert!(eff.disable_setting_and_save);
        assert_eq!(log1.normal_calls.get(), 1);
        assert!(matches!(
            ctrl1.phase(),
            SmartDockPhase::FailSafeTripped(FailSafeReason::BatteryDrainingOnAc {
                locked: 88,
                current: 86
            })
        ));

        // Disabling feature restores normal
        let (mock2, log2) = MockBackend::new("ASUS", false);
        let mut ctrl2 = SmartDockController::new(
            HardwareAvailability::Supported {
                vendor: "ASUS",
                supports_exact_hold: false,
            },
            Some(Box::new(mock2)),
        );
        let _ = ctrl2.on_environment_event(
            true,
            80,
            &telemetry_ac(82, BATTERY_CHARGING, Some(9000)),
            true,
            "Dock",
        );
        let _ = ctrl2.on_verify_timer(&telemetry_ac(82, 0, Some(0)), true);
        let _ = ctrl2.on_environment_event(false, 80, &telemetry_ac(82, 0, Some(0)), true, "Toggle");
        assert_eq!(log2.normal_calls.get(), 1);
        assert_eq!(ctrl2.phase(), &SmartDockPhase::Disabled);

        // App exit restores normal if currently holding
        let (mock3, log3) = MockBackend::new("HP", true);
        let mut ctrl3 = SmartDockController::new(
            HardwareAvailability::Supported {
                vendor: "HP",
                supports_exact_hold: true,
            },
            Some(Box::new(mock3)),
        );
        let _ = ctrl3.on_environment_event(
            true,
            80,
            &telemetry_ac(90, BATTERY_CHARGING, Some(5000)),
            true,
            "Dock",
        );
        let _ = ctrl3.on_verify_timer(&telemetry_ac(90, 0, Some(0)), true);
        ctrl3.on_app_exit();
        assert_eq!(log3.normal_calls.get(), 1);
    }
}
