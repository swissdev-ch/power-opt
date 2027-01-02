use crate::power::to_wide;
use std::mem::size_of;
use std::ptr::{null, null_mut};
use windows_sys::core::GUID;
use windows_sys::Win32::Devices::DeviceAndDriverInstallation::{
    SetupDiDestroyDeviceInfoList, SetupDiEnumDeviceInterfaces, SetupDiGetClassDevsW,
    SetupDiGetDeviceInterfaceDetailW, DIGCF_DEVICEINTERFACE, DIGCF_PRESENT,
    SP_DEVICE_INTERFACE_DATA, SP_DEVICE_INTERFACE_DETAIL_DATA_W,
};
use windows_sys::Win32::Foundation::{
    CloseHandle, GENERIC_READ, GENERIC_WRITE, INVALID_HANDLE_VALUE,
};
use windows_sys::Win32::Security::{
    GetTokenInformation, TokenElevation, TOKEN_ELEVATION, TOKEN_QUERY,
};
use windows_sys::Win32::Storage::FileSystem::{
    CreateFileW, FILE_ATTRIBUTE_NORMAL, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING,
};
use windows_sys::Win32::System::IO::DeviceIoControl;
use windows_sys::Win32::System::Power::{
    GetSystemPowerStatus, BATTERY_CHARGING, BATTERY_DISCHARGING, BATTERY_POWER_ON_LINE,
    BATTERY_STATUS, BATTERY_UNKNOWN_CAPACITY, BATTERY_UNKNOWN_VOLTAGE, BATTERY_WAIT_STATUS,
    IOCTL_BATTERY_QUERY_STATUS, IOCTL_BATTERY_QUERY_TAG, SYSTEM_POWER_STATUS,
};
use windows_sys::Win32::System::Registry::{
    RegCloseKey, RegOpenKeyExW, RegQueryValueExW, HKEY, HKEY_LOCAL_MACHINE, KEY_READ, REG_SZ,
};
use windows_sys::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};

// Windows Battery Device Interface GUID {72631E54-78A4-11D0-BCF7-00AA00B7B32A}
const GUID_DEVICE_BATTERY: GUID = GUID {
    data1: 0x7263_1E54,
    data2: 0x78A4,
    data3: 0x11D0,
    data4: [0xBC, 0xF7, 0x00, 0xAA, 0x00, 0xB7, 0xB3, 0x2A],
};

pub use windows_sys::Win32::System::Power::{
    BATTERY_CHARGING as FLAG_BATTERY_CHARGING, BATTERY_DISCHARGING as FLAG_BATTERY_DISCHARGING,
};
#[cfg(test)]
pub use windows_sys::Win32::System::Power::BATTERY_POWER_ON_LINE as FLAG_BATTERY_POWER_ON_LINE;

const BATTERY_UNKNOWN_RATE: i32 = i32::MIN; // 0x80000000
const BATTERY_FLAG_NO_SYSTEM_BATTERY: u8 = 128;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BatteryTelemetry {
    pub has_battery: bool,
    pub is_ac_online: bool,
    pub battery_percent: i32,
    pub has_ioctl_data: bool,
    pub power_state: u32,
    pub rate_mw: Option<i32>,
    pub capacity_mwh: Option<u32>,
    pub voltage_mv: Option<u32>,
}

impl BatteryTelemetry {
    pub fn is_charging_flag(&self) -> bool {
        (self.power_state & BATTERY_CHARGING) != 0
    }

    pub fn is_discharging_flag(&self) -> bool {
        (self.power_state & BATTERY_DISCHARGING) != 0
    }

    pub fn is_ac_flag(&self) -> bool {
        self.is_ac_online && (!self.has_ioctl_data || (self.power_state & BATTERY_POWER_ON_LINE) != 0)
    }
}

#[derive(Debug, Clone)]
pub struct BiosVendorInfo {
    pub manufacturer: String,
    pub product_name: String,
}

pub fn read_bios_vendor_info() -> BiosVendorInfo {
    let mut manufacturer = String::new();
    let mut product_name = String::new();
    unsafe {
        let mut hkey: HKEY = null_mut();
        let subkey = to_wide("HARDWARE\\DESCRIPTION\\System\\BIOS");
        if RegOpenKeyExW(HKEY_LOCAL_MACHINE, subkey.as_ptr(), 0, KEY_READ, &mut hkey) == 0 {
            manufacturer = read_reg_sz(hkey, "SystemManufacturer").unwrap_or_default();
            product_name = read_reg_sz(hkey, "SystemProductName").unwrap_or_default();
            RegCloseKey(hkey);
        }
    }
    BiosVendorInfo {
        manufacturer: manufacturer.trim().to_string(),
        product_name: product_name.trim().to_string(),
    }
}

unsafe fn read_reg_sz(hkey: HKEY, name: &str) -> Option<String> {
    let wname = to_wide(name);
    let mut typ = 0u32;
    let mut size = 0u32;
    if RegQueryValueExW(hkey, wname.as_ptr(), null_mut(), &mut typ, null_mut(), &mut size) != 0
        || typ != REG_SZ
        || size < 2
    {
        return None;
    }
    let mut buf = vec![0u16; (size as usize + 1) / 2];
    if RegQueryValueExW(
        hkey,
        wname.as_ptr(),
        null_mut(),
        &mut typ,
        buf.as_mut_ptr() as *mut u8,
        &mut size,
    ) != 0
    {
        return None;
    }
    let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    Some(String::from_utf16_lossy(&buf[..end]))
}

pub fn is_process_elevated() -> bool {
    unsafe {
        let mut token = null_mut();
        if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) == 0 {
            return false;
        }
        let mut elev: TOKEN_ELEVATION = std::mem::zeroed();
        let mut ret_len = 0u32;
        let ok = GetTokenInformation(
            token,
            TokenElevation,
            (&mut elev as *mut TOKEN_ELEVATION) as *mut _,
            size_of::<TOKEN_ELEVATION>() as u32,
            &mut ret_len,
        );
        CloseHandle(token);
        ok != 0 && elev.TokenIsElevated != 0
    }
}

pub fn query_battery_telemetry() -> BatteryTelemetry {
    let mut sps: SYSTEM_POWER_STATUS = unsafe { std::mem::zeroed() };
    let (has_battery, is_ac_online, battery_percent) = if unsafe { GetSystemPowerStatus(&mut sps) } != 0
    {
        let no_batt = (sps.BatteryFlag & BATTERY_FLAG_NO_SYSTEM_BATTERY) != 0
            || sps.BatteryLifePercent > 100;
        let pct = if sps.BatteryLifePercent <= 100 {
            sps.BatteryLifePercent as i32
        } else {
            -1
        };
        (!no_batt, sps.ACLineStatus == 1, pct)
    } else {
        (false, true, -1)
    };

    if !has_battery {
        return BatteryTelemetry {
            has_battery: false,
            is_ac_online,
            battery_percent,
            has_ioctl_data: false,
            power_state: 0,
            rate_mw: None,
            capacity_mwh: None,
            voltage_mv: None,
        };
    }

    if let Some(bs) = query_first_battery_ioctl() {
        BatteryTelemetry {
            has_battery: true,
            is_ac_online,
            battery_percent,
            has_ioctl_data: true,
            power_state: bs.PowerState,
            rate_mw: if bs.Rate == BATTERY_UNKNOWN_RATE {
                None
            } else {
                Some(bs.Rate)
            },
            capacity_mwh: if bs.Capacity == BATTERY_UNKNOWN_CAPACITY {
                None
            } else {
                Some(bs.Capacity)
            },
            voltage_mv: if bs.Voltage == BATTERY_UNKNOWN_VOLTAGE {
                None
            } else {
                Some(bs.Voltage)
            },
        }
    } else {
        BatteryTelemetry {
            has_battery: true,
            is_ac_online,
            battery_percent,
            has_ioctl_data: false,
            power_state: 0,
            rate_mw: None,
            capacity_mwh: None,
            voltage_mv: None,
        }
    }
}

fn query_first_battery_ioctl() -> Option<BATTERY_STATUS> {
    unsafe {
        let hdev = SetupDiGetClassDevsW(
            &GUID_DEVICE_BATTERY,
            null(),
            null_mut(),
            DIGCF_PRESENT | DIGCF_DEVICEINTERFACE,
        );
        if hdev == INVALID_HANDLE_VALUE as isize || hdev == 0 {
            return None;
        }

        let mut result: Option<BATTERY_STATUS> = None;
        let mut idx = 0u32;

        loop {
            let mut iface: SP_DEVICE_INTERFACE_DATA = std::mem::zeroed();
            iface.cbSize = size_of::<SP_DEVICE_INTERFACE_DATA>() as u32;
            if SetupDiEnumDeviceInterfaces(hdev, null(), &GUID_DEVICE_BATTERY, idx, &mut iface) == 0
            {
                break;
            }
            idx += 1;

            let mut required = 0u32;
            SetupDiGetDeviceInterfaceDetailW(
                hdev,
                &iface,
                null_mut(),
                0,
                &mut required,
                null_mut(),
            );
            if required < size_of::<SP_DEVICE_INTERFACE_DETAIL_DATA_W>() as u32 {
                continue;
            }

            let mut buf = vec![0u32; (required as usize + 3) / 4];
            let detail = buf.as_mut_ptr() as *mut SP_DEVICE_INTERFACE_DETAIL_DATA_W;
            (*detail).cbSize = size_of::<SP_DEVICE_INTERFACE_DETAIL_DATA_W>() as u32;

            if SetupDiGetDeviceInterfaceDetailW(
                hdev,
                &iface,
                detail,
                required,
                null_mut(),
                null_mut(),
            ) == 0
            {
                continue;
            }

            let dev_path = (*detail).DevicePath.as_ptr();
            let mut handle = CreateFileW(
                dev_path,
                GENERIC_READ | GENERIC_WRITE,
                FILE_SHARE_READ | FILE_SHARE_WRITE,
                null(),
                OPEN_EXISTING,
                FILE_ATTRIBUTE_NORMAL,
                null_mut(),
            );
            if handle == INVALID_HANDLE_VALUE {
                handle = CreateFileW(
                    dev_path,
                    GENERIC_READ,
                    FILE_SHARE_READ | FILE_SHARE_WRITE,
                    null(),
                    OPEN_EXISTING,
                    FILE_ATTRIBUTE_NORMAL,
                    null_mut(),
                );
            }
            if handle == INVALID_HANDLE_VALUE {
                continue;
            }

            let wait_timeout: u32 = 0;
            let mut battery_tag: u32 = 0;
            let mut bytes_ret: u32 = 0;
            let tag_ok = DeviceIoControl(
                handle,
                IOCTL_BATTERY_QUERY_TAG,
                (&wait_timeout as *const u32) as *const _,
                size_of::<u32>() as u32,
                (&mut battery_tag as *mut u32) as *mut _,
                size_of::<u32>() as u32,
                &mut bytes_ret,
                null_mut(),
            );

            if tag_ok != 0 && battery_tag != 0 {
                let bws = BATTERY_WAIT_STATUS {
                    BatteryTag: battery_tag,
                    Timeout: 0,
                    PowerState: 0,
                    LowCapacity: 0,
                    HighCapacity: 0,
                };
                let mut bs: BATTERY_STATUS = std::mem::zeroed();
                let st_ok = DeviceIoControl(
                    handle,
                    IOCTL_BATTERY_QUERY_STATUS,
                    (&bws as *const BATTERY_WAIT_STATUS) as *const _,
                    size_of::<BATTERY_WAIT_STATUS>() as u32,
                    (&mut bs as *mut BATTERY_STATUS) as *mut _,
                    size_of::<BATTERY_STATUS>() as u32,
                    &mut bytes_ret,
                    null_mut(),
                );
                if st_ok != 0 {
                    CloseHandle(handle);
                    result = Some(bs);
                    break;
                }
            }
            CloseHandle(handle);
        }

        SetupDiDestroyDeviceInfoList(hdev);
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn native_win32_telemetry_and_bios_queries_do_not_panic() {
        let bios = read_bios_vendor_info();
        let telem = query_battery_telemetry();
        let ext = crate::display::external_display_count();
        let elevated = is_process_elevated();
        println!(
            "Live probe: mfg='{}', prod='{}', elevated={}, has_batt={}, ac={}, pct={}%, ioctl={}, state=0x{:X}, rate={:?}mW, ext_displays={}",
            bios.manufacturer,
            bios.product_name,
            elevated,
            telem.has_battery,
            telem.is_ac_online,
            telem.battery_percent,
            telem.has_ioctl_data,
            telem.power_state,
            telem.rate_mw,
            ext
        );
        // Verify battery percent is always in valid range when a battery is present
        if telem.has_battery {
            assert!((0..=100).contains(&telem.battery_percent));
        }
    }
}
