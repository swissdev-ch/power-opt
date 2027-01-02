use std::collections::BTreeSet;
use std::mem::size_of;
use std::ptr::null_mut;
use windows_sys::Win32::Devices::Display::{
    GetDisplayConfigBufferSizes, QueryDisplayConfig, DISPLAYCONFIG_MODE_INFO,
    DISPLAYCONFIG_OUTPUT_TECHNOLOGY_DISPLAYPORT_EMBEDDED,
    DISPLAYCONFIG_OUTPUT_TECHNOLOGY_INTERNAL, DISPLAYCONFIG_OUTPUT_TECHNOLOGY_LVDS,
    DISPLAYCONFIG_OUTPUT_TECHNOLOGY_UDI_EMBEDDED, DISPLAYCONFIG_PATH_INFO, QDC_ONLY_ACTIVE_PATHS,
};
use windows_sys::Win32::Graphics::Gdi::{
    ChangeDisplaySettingsExW, EnumDisplaySettingsExW, CDS_TEST, CDS_UPDATEREGISTRY, DEVMODEW,
    DISP_CHANGE_BADMODE, DISP_CHANGE_RESTART, DISP_CHANGE_SUCCESSFUL, DM_DISPLAYFREQUENCY,
    ENUM_CURRENT_SETTINGS,
};

#[derive(Debug, Clone)]
pub struct DisplayModeInfo {
    pub width: u32,
    pub height: u32,
    pub refresh_rate_hz: u32,
    pub supported_rates: Vec<i32>,
}

pub struct DisplayChangeResult {
    pub success: bool,
    pub message: String,
}

fn zero_devmode() -> DEVMODEW {
    let mut dm: DEVMODEW = unsafe { std::mem::zeroed() };
    dm.dmSize = size_of::<DEVMODEW>() as u16;
    dm
}

pub fn get_current_mode() -> DisplayModeInfo {
    let mut current = zero_devmode();
    let ok = unsafe { EnumDisplaySettingsExW(null_mut(), ENUM_CURRENT_SETTINGS, &mut current, 0) };
    if ok == 0 {
        return DisplayModeInfo {
            width: 0,
            height: 0,
            refresh_rate_hz: 0,
            supported_rates: vec![60, 120],
        };
    }

    let mut rates = BTreeSet::new();
    let mut idx = 0u32;
    loop {
        let mut probe = zero_devmode();
        if unsafe { EnumDisplaySettingsExW(null_mut(), idx, &mut probe, 0) } == 0 {
            break;
        }
        if probe.dmPelsWidth == current.dmPelsWidth
            && probe.dmPelsHeight == current.dmPelsHeight
            && probe.dmBitsPerPel == current.dmBitsPerPel
            && probe.dmDisplayFrequency > 0
        {
            rates.insert(probe.dmDisplayFrequency as i32);
        }
        idx += 1;
    }

    DisplayModeInfo {
        width: current.dmPelsWidth,
        height: current.dmPelsHeight,
        refresh_rate_hz: current.dmDisplayFrequency,
        supported_rates: rates.into_iter().collect(),
    }
}

pub fn set_refresh_rate(target_hz: i32) -> DisplayChangeResult {
    let mut current = zero_devmode();
    if unsafe { EnumDisplaySettingsExW(null_mut(), ENUM_CURRENT_SETTINGS, &mut current, 0) } == 0 {
        return DisplayChangeResult {
            success: false,
            message: "Unable to read current display mode.".into(),
        };
    }

    if current.dmDisplayFrequency == target_hz as u32 {
        return DisplayChangeResult {
            success: true,
            message: format!(
                "Display already at {}x{} @ {} Hz.",
                current.dmPelsWidth, current.dmPelsHeight, target_hz
            ),
        };
    }

    let info = get_current_mode();
    if !info.supported_rates.is_empty() && !info.supported_rates.contains(&target_hz) {
        let avail: Vec<String> = info.supported_rates.iter().map(|r| format!("{r} Hz")).collect();
        return DisplayChangeResult {
            success: false,
            message: format!(
                "{} Hz unavailable at {}x{} (supported: {}).",
                target_hz,
                current.dmPelsWidth,
                current.dmPelsHeight,
                avail.join(", ")
            ),
        };
    }

    current.dmFields = DM_DISPLAYFREQUENCY;
    current.dmDisplayFrequency = target_hz as u32;

    let test = unsafe {
        ChangeDisplaySettingsExW(null_mut(), &current, null_mut(), CDS_TEST, null_mut())
    };
    if test != DISP_CHANGE_SUCCESSFUL {
        let reason = if test == DISP_CHANGE_BADMODE {
            "unsupported mode"
        } else {
            "driver rejected"
        };
        return DisplayChangeResult {
            success: false,
            message: format!("Display test for {target_hz} Hz failed (code {test}: {reason})."),
        };
    }

    let res = unsafe {
        ChangeDisplaySettingsExW(null_mut(), &current, null_mut(), CDS_UPDATEREGISTRY, null_mut())
    };
    if res == DISP_CHANGE_SUCCESSFUL {
        DisplayChangeResult {
            success: true,
            message: format!(
                "Display set to {}x{} @ {} Hz.",
                current.dmPelsWidth, current.dmPelsHeight, target_hz
            ),
        }
    } else if res == DISP_CHANGE_RESTART {
        DisplayChangeResult {
            success: true,
            message: format!("{target_hz} Hz applied (restart required by driver)."),
        }
    } else {
        DisplayChangeResult {
            success: false,
            message: format!("ChangeDisplaySettingsEx failed (code {res})."),
        }
    }
}

fn is_internal_output_technology(tech: i32) -> bool {
    tech == DISPLAYCONFIG_OUTPUT_TECHNOLOGY_INTERNAL
        || tech == DISPLAYCONFIG_OUTPUT_TECHNOLOGY_LVDS
        || tech == DISPLAYCONFIG_OUTPUT_TECHNOLOGY_DISPLAYPORT_EMBEDDED
        || tech == DISPLAYCONFIG_OUTPUT_TECHNOLOGY_UDI_EMBEDDED
}

pub fn external_display_count() -> u32 {
    let mut path_count = 0u32;
    let mut mode_count = 0u32;
    let rc = unsafe {
        GetDisplayConfigBufferSizes(QDC_ONLY_ACTIVE_PATHS, &mut path_count, &mut mode_count)
    };
    if rc != 0 || path_count == 0 {
        return 0;
    }

    let mut paths: Vec<DISPLAYCONFIG_PATH_INFO> =
        vec![unsafe { std::mem::zeroed() }; path_count as usize];
    let mut modes: Vec<DISPLAYCONFIG_MODE_INFO> =
        vec![unsafe { std::mem::zeroed() }; mode_count as usize];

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
        return 0;
    }

    let mut seen_targets = BTreeSet::new();
    let mut external_count = 0u32;
    for p in paths.iter().take(path_count as usize) {
        if p.targetInfo.targetAvailable == 0 {
            continue;
        }
        let key = (
            p.targetInfo.adapterId.HighPart,
            p.targetInfo.adapterId.LowPart,
            p.targetInfo.id,
        );
        if seen_targets.insert(key) && !is_internal_output_technology(p.targetInfo.outputTechnology) {
            external_count += 1;
        }
    }
    external_count
}

pub fn has_external_display() -> bool {
    external_display_count() > 0
}
