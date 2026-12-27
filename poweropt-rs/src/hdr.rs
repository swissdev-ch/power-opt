use std::mem::size_of;
use std::ptr::null_mut;
use windows_sys::Win32::Devices::Display::{
    DisplayConfigGetDeviceInfo, DisplayConfigSetDeviceInfo, GetDisplayConfigBufferSizes,
    QueryDisplayConfig, DISPLAYCONFIG_DEVICE_INFO_GET_ADVANCED_COLOR_INFO,
    DISPLAYCONFIG_DEVICE_INFO_HEADER, DISPLAYCONFIG_DEVICE_INFO_SET_ADVANCED_COLOR_STATE,
    DISPLAYCONFIG_MODE_INFO, DISPLAYCONFIG_PATH_INFO, QDC_ONLY_ACTIVE_PATHS,
};
use windows_sys::Win32::Foundation::LUID;

#[derive(Debug, Clone, Copy)]
pub struct HdrStatus {
    pub supported: bool,
    pub enabled: bool,
}

#[allow(dead_code)]
pub struct HdrChangeResult {
    pub success: bool,
    pub message: String,
}

#[repr(C)]
struct GetAdvancedColorInfo {
    header: DISPLAYCONFIG_DEVICE_INFO_HEADER,
    value: u32,
    color_encoding: u32,
    bits_per_color_channel: u32,
}

#[repr(C)]
struct SetAdvancedColorState {
    header: DISPLAYCONFIG_DEVICE_INFO_HEADER,
    value: u32,
}

fn get_primary_target() -> Option<(LUID, u32)> {
    let mut path_count = 0u32;
    let mut mode_count = 0u32;
    let rc = unsafe { GetDisplayConfigBufferSizes(QDC_ONLY_ACTIVE_PATHS, &mut path_count, &mut mode_count) };
    if rc != 0 || path_count == 0 {
        return None;
    }

    let mut paths: Vec<DISPLAYCONFIG_PATH_INFO> = vec![unsafe { std::mem::zeroed() }; path_count as usize];
    let mut modes: Vec<DISPLAYCONFIG_MODE_INFO> = vec![unsafe { std::mem::zeroed() }; mode_count as usize];

    let qrc = unsafe {
        QueryDisplayConfig(
            QDC_ONLY_ACTIVE_PATHS,
            &mut path_count,
            paths.as_mut_ptr(),
            &mut mode_count,
            modes.as_mut_ptr(),
            null_mut(),
        )
    };
    if qrc != 0 {
        return None;
    }

    for p in paths.iter().take(path_count as usize) {
        if p.targetInfo.targetAvailable != 0 {
            return Some((p.targetInfo.adapterId, p.targetInfo.id));
        }
    }
    None
}

pub fn get_primary_hdr_status() -> HdrStatus {
    let Some((adapter_id, target_id)) = get_primary_target() else {
        return HdrStatus {
            supported: false,
            enabled: false,
        };
    };

    let mut info = GetAdvancedColorInfo {
        header: DISPLAYCONFIG_DEVICE_INFO_HEADER {
            r#type: DISPLAYCONFIG_DEVICE_INFO_GET_ADVANCED_COLOR_INFO,
            size: size_of::<GetAdvancedColorInfo>() as u32,
            adapterId: adapter_id,
            id: target_id,
        },
        value: 0,
        color_encoding: 0,
        bits_per_color_channel: 0,
    };

    let rc = unsafe { DisplayConfigGetDeviceInfo(&mut info.header) };
    if rc != 0 {
        return HdrStatus {
            supported: false,
            enabled: false,
        };
    }

    HdrStatus {
        supported: (info.value & 0x1) != 0,
        enabled: (info.value & 0x2) != 0,
    }
}

pub fn set_primary_hdr(enable: bool) -> HdrChangeResult {
    let Some((adapter_id, target_id)) = get_primary_target() else {
        return HdrChangeResult {
            success: false,
            message: "HDR: No active display path found.".into(),
        };
    };

    let status = get_primary_hdr_status();
    if !status.supported {
        return HdrChangeResult {
            success: false,
            message: "HDR: Not supported on this display.".into(),
        };
    }
    if status.enabled == enable {
        return HdrChangeResult {
            success: true,
            message: if enable {
                "HDR: Already enabled.".into()
            } else {
                "HDR: Already disabled.".into()
            },
        };
    }

    let mut req = SetAdvancedColorState {
        header: DISPLAYCONFIG_DEVICE_INFO_HEADER {
            r#type: DISPLAYCONFIG_DEVICE_INFO_SET_ADVANCED_COLOR_STATE,
            size: size_of::<SetAdvancedColorState>() as u32,
            adapterId: adapter_id,
            id: target_id,
        },
        value: if enable { 1 } else { 0 },
    };

    let rc = unsafe { DisplayConfigSetDeviceInfo(&mut req.header) };
    if rc == 0 {
        HdrChangeResult {
            success: true,
            message: if enable {
                "HDR: Enabled.".into()
            } else {
                "HDR: Disabled.".into()
            },
        }
    } else {
        HdrChangeResult {
            success: false,
            message: format!("HDR: Switch failed (Win32 error {rc})."),
        }
    }
}
