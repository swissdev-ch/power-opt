use crate::battery;
use crate::charge::{DockEffect, HardwareAvailability, SmartDockController};
use crate::display::{self, DisplayModeInfo};
use crate::hdr;
use crate::models::{
    AppSettings, BatterySaverOption, CpuBoostOption, HdrOption, PowerModeId, PowerPlanOption,
    TransparencyOption,
};
use crate::power::{self, to_wide};
use crate::scanner::{self, ScanItem};
use crate::tray::{NativeTrayIcon, TrayAction, WM_TRAYICON};
use std::mem::size_of;
use std::path::PathBuf;
use std::ptr::{null, null_mut};
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows_sys::Win32::Graphics::Dwm::{DwmSetWindowAttribute, DWMWA_USE_IMMERSIVE_DARK_MODE};
use windows_sys::Win32::Graphics::Gdi::{
    BeginPaint, BitBlt, CreateCompatibleBitmap, CreateCompatibleDC, CreateFontW, CreatePen,
    CreateSolidBrush, DeleteDC, DeleteObject, DrawTextW, EndPaint, FillRect, GetStockObject,
    InvalidateRect, RoundRect, SelectObject, SetBkMode, SetTextColor, CLEARTYPE_QUALITY,
    DEFAULT_CHARSET, DEFAULT_PITCH, DT_CENTER, DT_END_ELLIPSIS, DT_LEFT, DT_NOPREFIX, DT_RIGHT,
    DT_SINGLELINE, DT_VCENTER, FF_DONTCARE, FW_NORMAL, FW_SEMIBOLD, HFONT, NULL_PEN,
    OUT_DEFAULT_PRECIS, PAINTSTRUCT, PS_SOLID, SRCCOPY, TRANSPARENT,
};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::Controls::Dialogs::{
    GetOpenFileNameW, GetSaveFileNameW, OFN_FILEMUSTEXIST, OFN_OVERWRITEPROMPT, OFN_PATHMUSTEXIST,
    OPENFILENAMEW,
};
use windows_sys::Win32::UI::HiDpi::GetDpiForWindow;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::VK_ESCAPE;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetClientRect, GetMessageW,
    GetSystemMetrics, GetWindowLongPtrW, IsZoomed, KillTimer, LoadCursorW, LoadIconW,
    PostQuitMessage, RegisterClassExW, SetForegroundWindow, SetTimer, SetWindowLongPtrW,
    SetWindowPos, ShowWindow, TranslateMessage, CS_HREDRAW, CS_VREDRAW, CW_USEDEFAULT,
    GWLP_USERDATA, IDC_ARROW, IDC_HAND, MINMAXINFO, MSG, PBT_APMPOWERSTATUSCHANGE, SC_MINIMIZE,
    SM_CXSCREEN, SM_CYSCREEN, SWP_NOACTIVATE, SWP_NOZORDER, SW_HIDE, SW_RESTORE, SW_SHOW,
    WM_CLOSE, WM_CREATE, WM_DESTROY, WM_DEVICECHANGE, WM_DISPLAYCHANGE, WM_DPICHANGED,
    WM_ERASEBKGND, WM_GETMINMAXINFO, WM_KEYDOWN, WM_LBUTTONDOWN, WM_MOUSEMOVE, WM_MOUSEWHEEL,
    WM_NCDESTROY, WM_PAINT, WM_POWERBROADCAST, WM_SETCURSOR, WM_SIZE, WM_SYSCOMMAND, WM_TIMER,
    WNDCLASSEXW, WS_CLIPCHILDREN, WS_OVERLAPPEDWINDOW,
};

const DWMWA_CAPTION_COLOR: u32 = 35;
const TIMER_BYPASS_VERIFY: usize = 0x504F;
const DBT_DEVNODES_CHANGED: usize = 0x0007;
const DBT_DEVICEARRIVAL: usize = 0x8000;
const DBT_DEVICEREMOVECOMPLETE: usize = 0x8004;

// Win32 COLORREF is 0x00BBGGRR
const fn rgb(r: u8, g: u8, b: u8) -> u32 {
    (r as u32) | ((g as u32) << 8) | ((b as u32) << 16)
}

const COL_BG: u32 = rgb(0x00, 0x00, 0x00);
const COL_ROW: u32 = rgb(0x0A, 0x0A, 0x0A);
const COL_ROW_HOVER: u32 = rgb(0x13, 0x13, 0x16);
const COL_ROW_ACTIVE: u32 = rgb(0x16, 0x16, 0x19);
const COL_DROPDOWN_BG: u32 = rgb(0x0D, 0x0D, 0x10);
const COL_DROPDOWN_HOVER: u32 = rgb(0x1C, 0x1C, 0x22);
const COL_BORDER: u32 = rgb(0x22, 0x22, 0x26);
const COL_BORDER_ACT: u32 = rgb(0x4A, 0x4A, 0x54);
const COL_TEXT: u32 = rgb(0xF4, 0xF4, 0xF5);
const COL_MUTED: u32 = rgb(0x88, 0x88, 0x90);
const COL_ACCENT: u32 = rgb(0xF4, 0xF4, 0xF5);
const COL_TOGGLE_OFF: u32 = rgb(0x20, 0x20, 0x24);
const COL_DISABLED_BG: u32 = rgb(0x06, 0x06, 0x07);
const COL_DISABLED_BORDER: u32 = rgb(0x18, 0x18, 0x1C);
const COL_DISABLED_TEXT: u32 = rgb(0x55, 0x55, 0x5E);
const COL_DISABLED_TOGGLE: u32 = rgb(0x14, 0x14, 0x18);
const COL_DISABLED_KNOB: u32 = rgb(0x3C, 0x3C, 0x44);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SettingsTab {
    Profiles,
    Behavior,
    Scan,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum HitId {
    ToggleSettings,
    ModeEco,
    ModeEntertainment,
    ModeBalanced,
    ModePerformance,
    ModeOff,
    ToggleLog,
    TabProfiles,
    TabBehavior,
    TabScan,
    PickProfile,
    DupProfile,
    DelProfile,
    ExportProfile,
    ImportProfile,
    EditEco,
    EditEntertainment,
    EditBalanced,
    EditPerformance,
    OptHz,
    OptHdr,
    OptPlan,
    OptBatterySaver,
    OptCpuBoost,
    OptMaxCpu,
    OptTransparency,
    OptBrightness,
    OptAutoUnplug,
    OptAutoPlug,
    TglMinToTray,
    TglCloseToTray,
    TglAutostart,
    TglSmartDock,
    OptDockLimit,
    ScanRun,
    ScanBlock,
    ScanRollback,
    ScanRow(usize),
    DropdownItem(usize),
}

struct HitRect {
    rect: RECT,
    id: HitId,
}

struct DropdownState {
    owner: HitId,
    anchor: RECT,
    items: Vec<(String, bool)>,
    popup_rect: RECT,
}

struct AppState {
    hwnd: HWND,
    dpi: u32,
    settings: AppSettings,
    started_minimized: bool,
    settings_open: bool,
    settings_tab: SettingsTab,
    editing_mode: PowerModeId,
    log_open: bool,
    allow_real_close: bool,
    last_ac_online: bool,
    display_info: DisplayModeInfo,
    hdr_supported: bool,
    hdr_enabled: bool,
    smart_dock: SmartDockController,
    toast: String,
    logs: Vec<String>,
    scan_items: Vec<ScanItem>,
    scan_scroll: usize,
    tray: Option<NativeTrayIcon>,
    hits: Vec<HitRect>,
    hover: Option<HitId>,
    dropdown: Option<DropdownState>,
    font_title: HFONT,
    font_bold: HFONT,
    font_regular: HFONT,
    font_small: HFONT,
    font_mono: HFONT,
}

impl AppState {
    fn new(started_minimized: bool) -> Self {
        let mut settings = AppSettings::load();
        let display_info = display::get_current_mode();
        let hdr_st = hdr::get_primary_hdr_status();
        let pwr = power::get_power_info();
        let batt = battery::query_battery_telemetry();
        let smart_dock = SmartDockController::detect_system(batt.has_battery);
        if !smart_dock.can_toggle() && settings.smart_dock_charge_hold {
            settings.smart_dock_charge_hold = false;
            settings.save();
        }
        let mut init_logs = vec!["PowerOpt native Rust engine ready (0% idle CPU).".into()];
        let dock_init_log = match smart_dock.availability() {
            HardwareAvailability::Supported {
                vendor,
                supports_exact_hold,
            } => format!(
                "Smart Dock Charge Hold: {vendor} backend ready ({}).",
                if *supports_exact_hold {
                    "exact Hold/Bypass"
                } else {
                    "percent Limit"
                }
            ),
            HardwareAvailability::RequiresAdmin { vendor } => format!(
                "Smart Dock Charge Hold: {vendor} detected — Administrator rights required."
            ),
            HardwareAvailability::NoBattery => {
                "Smart Dock Charge Hold: Disabled (no internal battery).".into()
            }
            HardwareAvailability::Unsupported => {
                "Smart Dock Charge Hold: Not supported on this device.".into()
            }
        };
        init_logs.push(dock_init_log);
        Self {
            hwnd: null_mut(),
            dpi: 96,
            settings,
            started_minimized,
            settings_open: false,
            settings_tab: SettingsTab::Profiles,
            editing_mode: PowerModeId::Eco,
            log_open: false,
            allow_real_close: false,
            last_ac_online: pwr.is_ac_online,
            display_info,
            hdr_supported: hdr_st.supported,
            hdr_enabled: hdr_st.enabled,
            smart_dock,
            toast: "Ready".into(),
            logs: init_logs,
            scan_items: Vec::new(),
            scan_scroll: 0,
            tray: None,
            hits: Vec::new(),
            hover: None,
            dropdown: None,
            font_title: null_mut(),
            font_bold: null_mut(),
            font_regular: null_mut(),
            font_small: null_mut(),
            font_mono: null_mut(),
        }
    }

    fn s(&self, px: i32) -> i32 {
        (px * self.dpi as i32 + 48) / 96
    }

    fn rebuild_fonts(&mut self) {
        self.destroy_fonts();
        unsafe {
            let mk = |pt: i32, weight: i32, face: &str| -> HFONT {
                let h = -(pt * self.dpi as i32) / 72;
                let wface = to_wide(face);
                CreateFontW(
                    h,
                    0,
                    0,
                    0,
                    weight,
                    0,
                    0,
                    0,
                    DEFAULT_CHARSET as u32,
                    OUT_DEFAULT_PRECIS as u32,
                    0,
                    CLEARTYPE_QUALITY as u32,
                    (DEFAULT_PITCH | FF_DONTCARE) as u32,
                    wface.as_ptr(),
                )
            };
            self.font_title = mk(12, FW_SEMIBOLD as i32, "Segoe UI");
            self.font_bold = mk(10, FW_SEMIBOLD as i32, "Segoe UI");
            self.font_regular = mk(9, FW_NORMAL as i32, "Segoe UI");
            self.font_small = mk(8, FW_NORMAL as i32, "Segoe UI");
            self.font_mono = mk(8, FW_NORMAL as i32, "Consolas");
        }
    }

    fn destroy_fonts(&mut self) {
        unsafe {
            for f in [
                &mut self.font_title,
                &mut self.font_bold,
                &mut self.font_regular,
                &mut self.font_small,
                &mut self.font_mono,
            ] {
                if !f.is_null() {
                    DeleteObject(*f as _);
                    *f = null_mut();
                }
            }
        }
    }

    fn refresh_live_status(&mut self) {
        self.display_info = display::get_current_mode();
        let h = hdr::get_primary_hdr_status();
        self.hdr_supported = h.supported;
        self.hdr_enabled = h.enabled;
    }

    fn append_log(&mut self, msg: String) {
        self.logs.push(msg);
        if self.logs.len() > 80 {
            self.logs.remove(0);
        }
    }

    fn ensure_tray(&mut self) {
        if self.tray.is_none() && !self.hwnd.is_null() {
            self.tray = Some(NativeTrayIcon::new(self.hwnd, self.settings.active_mode));
        }
    }

    fn sync_tray_visibility(&mut self) {
        let p = self.settings.active_profile();
        if p.minimize_to_tray || p.close_to_tray || self.started_minimized {
            self.ensure_tray();
            if let Some(t) = self.tray.as_mut() {
                t.update_mode(self.settings.active_mode);
            }
        } else {
            self.tray = None;
        }
    }

    fn minimize_to_tray(&mut self) {
        self.dropdown = None;
        self.ensure_tray();
        unsafe {
            ShowWindow(self.hwnd, SW_HIDE);
        }
        power::trim_memory();
    }

    fn restore_from_tray(&mut self) {
        self.refresh_live_status();
        unsafe {
            ShowWindow(self.hwnd, SW_SHOW);
            ShowWindow(self.hwnd, SW_RESTORE);
            SetForegroundWindow(self.hwnd);
            InvalidateRect(self.hwnd, null(), 0);
        }
    }

    fn apply_mode(&mut self, mode: PowerModeId, source: &str) {
        let disp_msg: Option<(bool, String)>;
        let pwr_res = if mode == PowerModeId::None {
            self.append_log(format!("[{source}] Off (Windows Default)..."));
            disp_msg = None;
            power::reset_to_windows_default(&mut self.settings)
        } else {
            let prof_name = self.settings.active_profile().name.clone();
            let cfg = self.settings.active_profile().mode_config(mode).clone();
            let label = mode.label();
            self.append_log(format!("[{source}] {label} ({prof_name})..."));

            if cfg.target_refresh_rate_hz > 0 {
                let dr = display::set_refresh_rate(cfg.target_refresh_rate_hz);
                self.append_log(format!("  {}", dr.message));
                disp_msg = Some((dr.success, dr.message));
            } else {
                disp_msg = None;
            }
            power::apply_mode_config(&cfg, label, &mut self.settings)
        };

        for line in pwr_res.details {
            self.append_log(format!("  {line}"));
        }

        self.settings.active_mode = mode;
        self.settings.save();
        self.refresh_live_status();
        if let Some(t) = self.tray.as_mut() {
            t.update_mode(mode);
        }

        self.toast = match disp_msg {
            Some((false, m)) => format!("{m} · {}", pwr_res.summary),
            _ => pwr_res.summary,
        };
        unsafe {
            InvalidateRect(self.hwnd, null(), 0);
        }
    }

    fn evaluate_auto_rules(&mut self, source: &str, force_check: bool) {
        let pwr = power::get_power_info();
        self.refresh_live_status();
        let changed = pwr.is_ac_online != self.last_ac_online;
        self.last_ac_online = pwr.is_ac_online;

        if !force_check && !changed {
            unsafe {
                InvalidateRect(self.hwnd, null(), 0);
            }
            return;
        }

        let target = if pwr.is_ac_online {
            self.settings.active_profile().auto_on_plug
        } else {
            self.settings.active_profile().auto_on_unplug
        };

        if target != PowerModeId::None && self.settings.active_mode != target {
            let tag = if pwr.is_ac_online {
                format!("{source} · Auto-AC")
            } else {
                format!("{source} · Auto-DC")
            };
            self.apply_mode(target, &tag);
        } else {
            unsafe {
                InvalidateRect(self.hwnd, null(), 0);
            }
        }
    }

    fn apply_dock_effect(&mut self, eff: DockEffect) {
        if eff.cancel_verify_timer && !self.hwnd.is_null() {
            unsafe {
                KillTimer(self.hwnd, TIMER_BYPASS_VERIFY);
            }
        }
        if let Some(delay_ms) = eff.arm_verify_timer_ms {
            if !self.hwnd.is_null() {
                unsafe {
                    SetTimer(self.hwnd, TIMER_BYPASS_VERIFY, delay_ms, None);
                }
            }
        }
        if eff.disable_setting_and_save && self.settings.smart_dock_charge_hold {
            self.settings.smart_dock_charge_hold = false;
            self.settings.save();
        }
        for line in eff.logs {
            self.append_log(line);
        }
        if let Some(t) = eff.toast {
            self.toast = t;
        }
    }

    fn evaluate_smart_dock(&mut self, source: &str) {
        let telemetry = battery::query_battery_telemetry();
        let has_ext = display::has_external_display();
        let eff = self.smart_dock.on_environment_event(
            self.settings.smart_dock_charge_hold,
            self.settings.smart_dock_charge_limit_percent,
            &telemetry,
            has_ext,
            source,
        );
        self.apply_dock_effect(eff);
    }

    fn handle_verify_timer(&mut self) {
        if !self.hwnd.is_null() {
            unsafe {
                KillTimer(self.hwnd, TIMER_BYPASS_VERIFY);
            }
        }
        let telemetry = battery::query_battery_telemetry();
        let has_ext = display::has_external_display();
        let eff = self.smart_dock.on_verify_timer(&telemetry, has_ext);
        self.apply_dock_effect(eff);
        unsafe {
            InvalidateRect(self.hwnd, null(), 0);
        }
    }

    fn open_dark_dropdown(&mut self, owner: HitId, anchor: RECT, items: Vec<(String, bool)>) {
        // Toggle closed if clicking the same selector again
        if let Some(dd) = &self.dropdown {
            if dd.owner == owner {
                self.dropdown = None;
                return;
            }
        }
        let mut client: RECT = unsafe { std::mem::zeroed() };
        unsafe {
            GetClientRect(self.hwnd, &mut client);
        }
        let item_h = self.s(28);
        let pad_y = self.s(4);
        let total_h = (items.len() as i32) * item_h + pad_y * 2;
        let pop_w = (anchor.right - anchor.left).clamp(self.s(220), self.s(300));
        let left = (anchor.right - pop_w).max(self.s(12));
        let right = left + pop_w;

        // Open downward by default, flip upward if it would clip the bottom
        let mut top = anchor.bottom + self.s(2);
        let mut bottom = top + total_h;
        if bottom > client.bottom - self.s(8) {
            bottom = (anchor.top - self.s(2)).max(total_h + self.s(8));
            top = (bottom - total_h).max(self.s(8));
        }

        self.dropdown = Some(DropdownState {
            owner,
            anchor,
            items,
            popup_rect: RECT { left, top, right, bottom },
        });
    }

    fn apply_dropdown_selection(&mut self, owner: HitId, idx: usize) {
        match owner {
            HitId::PickProfile => {
                if let Some(p) = self.settings.profiles.get(idx) {
                    let chosen = p.name.clone();
                    self.settings.active_profile_name = chosen.clone();
                    self.settings.save();
                    self.sync_tray_visibility();
                    self.evaluate_auto_rules("Profile", true);
                    self.toast = format!("Loaded profile \"{chosen}\".");
                }
            }
            HitId::OptHz => {
                let mut vals = vec![0i32];
                if self.display_info.supported_rates.is_empty() {
                    vals.extend([60, 120]);
                } else {
                    vals.extend(self.display_info.supported_rates.iter().copied());
                }
                if let Some(&hz) = vals.get(idx) {
                    self.settings.active_profile_mut().mode_config_mut(self.editing_mode).target_refresh_rate_hz = hz;
                    self.settings.save();
                    self.toast = "Refresh rate saved.".into();
                }
            }
            HitId::OptHdr => {
                let opts = [HdrOption::Unchanged, HdrOption::Enable, HdrOption::Disable];
                if let Some(&v) = opts.get(idx) {
                    self.settings.active_profile_mut().mode_config_mut(self.editing_mode).hdr = v;
                    self.settings.save();
                    self.toast = "HDR setting saved.".into();
                }
            }
            HitId::OptPlan => {
                let opts = [
                    PowerPlanOption::Unchanged,
                    PowerPlanOption::PowerSaver,
                    PowerPlanOption::Balanced,
                    PowerPlanOption::BestPerformance,
                ];
                if let Some(&v) = opts.get(idx) {
                    self.settings.active_profile_mut().mode_config_mut(self.editing_mode).power_plan = v;
                    self.settings.save();
                    self.toast = "Power plan saved.".into();
                }
            }
            HitId::OptBatterySaver => {
                let opts = [
                    BatterySaverOption::Unchanged,
                    BatterySaverOption::EnableAlways,
                    BatterySaverOption::Default20,
                    BatterySaverOption::DisableAlways,
                ];
                if let Some(&v) = opts.get(idx) {
                    self.settings.active_profile_mut().mode_config_mut(self.editing_mode).battery_saver = v;
                    self.settings.save();
                    self.toast = "Battery Saver saved.".into();
                }
            }
            HitId::OptCpuBoost => {
                let opts = [CpuBoostOption::Unchanged, CpuBoostOption::Disable, CpuBoostOption::Enable];
                if let Some(&v) = opts.get(idx) {
                    self.settings.active_profile_mut().mode_config_mut(self.editing_mode).cpu_boost = v;
                    self.settings.save();
                    self.toast = "CPU Turbo Boost saved.".into();
                }
            }
            HitId::OptMaxCpu => {
                let vals = [0, 50, 60, 70, 80, 90, 100];
                if let Some(&v) = vals.get(idx) {
                    self.settings.active_profile_mut().mode_config_mut(self.editing_mode).max_cpu_state_percent = v;
                    self.settings.save();
                    self.toast = "Max CPU state saved.".into();
                }
            }
            HitId::OptTransparency => {
                let opts = [
                    TransparencyOption::Unchanged,
                    TransparencyOption::Disable,
                    TransparencyOption::Restore,
                ];
                if let Some(&v) = opts.get(idx) {
                    self.settings.active_profile_mut().mode_config_mut(self.editing_mode).transparency = v;
                    self.settings.save();
                    self.toast = "Transparency saved.".into();
                }
            }
            HitId::OptBrightness => {
                let vals = [-1, 20, 35, 50, 70, 85, 100];
                if let Some(&v) = vals.get(idx) {
                    self.settings.active_profile_mut().mode_config_mut(self.editing_mode).brightness_percent = v;
                    self.settings.save();
                    self.toast = "Brightness saved.".into();
                }
            }
            HitId::OptAutoUnplug | HitId::OptAutoPlug => {
                let opts = [
                    PowerModeId::None,
                    PowerModeId::Eco,
                    PowerModeId::Entertainment,
                    PowerModeId::Balanced60,
                    PowerModeId::Performance,
                ];
                if let Some(&v) = opts.get(idx) {
                    if owner == HitId::OptAutoPlug {
                        self.settings.active_profile_mut().auto_on_plug = v;
                    } else {
                        self.settings.active_profile_mut().auto_on_unplug = v;
                    }
                    self.settings.save();
                    self.evaluate_auto_rules("Rule", true);
                    self.toast = "Auto-rule saved.".into();
                }
            }
            HitId::OptDockLimit => {
                let vals = [60u8, 70, 80, 85, 90];
                if let Some(&v) = vals.get(idx) {
                    self.settings.smart_dock_charge_limit_percent = v;
                    self.settings.save();
                    self.toast = format!("Dock charge limit set to {v}%.");
                    self.evaluate_smart_dock("Limit Change");
                }
            }
            _ => {}
        }
    }

    fn handle_click(&mut self, hit: HitId, anchor: RECT) {
        if let HitId::DropdownItem(idx) = hit {
            if let Some(dd) = self.dropdown.take() {
                self.apply_dropdown_selection(dd.owner, idx);
            }
            unsafe {
                InvalidateRect(self.hwnd, null(), 0);
            }
            return;
        }

        match hit {
            HitId::ToggleSettings => {
                self.dropdown = None;
                self.settings_open = !self.settings_open;
            }
            HitId::ModeEco => self.apply_mode(PowerModeId::Eco, "Manual"),
            HitId::ModeEntertainment => self.apply_mode(PowerModeId::Entertainment, "Manual"),
            HitId::ModeBalanced => self.apply_mode(PowerModeId::Balanced60, "Manual"),
            HitId::ModePerformance => self.apply_mode(PowerModeId::Performance, "Manual"),
            HitId::ModeOff => self.apply_mode(PowerModeId::None, "Manual"),
            HitId::ToggleLog => {
                self.dropdown = None;
                self.log_open = !self.log_open;
                self.resize_for_log();
            }
            HitId::TabProfiles => {
                self.dropdown = None;
                self.settings_tab = SettingsTab::Profiles;
            }
            HitId::TabBehavior => {
                self.dropdown = None;
                self.settings_tab = SettingsTab::Behavior;
            }
            HitId::TabScan => {
                self.dropdown = None;
                self.settings_tab = SettingsTab::Scan;
            }

            HitId::PickProfile => {
                let items: Vec<(String, bool)> = self
                    .settings
                    .profiles
                    .iter()
                    .map(|p| {
                        (
                            p.name.clone(),
                            p.name.eq_ignore_ascii_case(&self.settings.active_profile_name),
                        )
                    })
                    .collect();
                self.open_dark_dropdown(HitId::PickProfile, anchor, items);
            }
            HitId::DupProfile => {
                self.dropdown = None;
                let mut copy = self.settings.active_profile().clone();
                let base = format!("{} (Copy)", copy.name);
                let mut name = base.clone();
                let mut i = 2;
                while self.settings.profiles.iter().any(|p| p.name.eq_ignore_ascii_case(&name)) {
                    name = format!("{base} {i}");
                    i += 1;
                }
                copy.name = name.clone();
                self.settings.profiles.push(copy);
                self.settings.active_profile_name = name.clone();
                self.settings.save();
                self.toast = format!("Created profile \"{name}\".");
            }
            HitId::DelProfile => {
                self.dropdown = None;
                if self.settings.profiles.len() > 1 {
                    let cur = self.settings.active_profile_name.clone();
                    self.settings.profiles.retain(|p| !p.name.eq_ignore_ascii_case(&cur));
                    self.settings.active_profile_name = self.settings.profiles[0].name.clone();
                    self.settings.save();
                    self.toast = format!("Deleted profile \"{cur}\".");
                }
            }
            HitId::ExportProfile => {
                self.dropdown = None;
                if let Some(path) = save_json_dialog(self.hwnd, &self.settings.active_profile().name) {
                    match AppSettings::export_profile(self.settings.active_profile(), &path) {
                        Ok(()) => self.toast = "Profile exported.".into(),
                        Err(e) => self.toast = format!("Export failed: {e}"),
                    }
                }
            }
            HitId::ImportProfile => {
                self.dropdown = None;
                if let Some(path) = open_json_dialog(self.hwnd) {
                    match AppSettings::import_profile(&path) {
                        Ok(mut prof) => {
                            let base = if prof.name.trim().is_empty() {
                                "Imported".to_string()
                            } else {
                                prof.name.trim().to_string()
                            };
                            let mut name = base.clone();
                            let mut i = 2;
                            while self.settings.profiles.iter().any(|p| p.name.eq_ignore_ascii_case(&name)) {
                                name = format!("{base} ({i})");
                                i += 1;
                            }
                            prof.name = name.clone();
                            self.settings.profiles.push(prof);
                            self.settings.active_profile_name = name.clone();
                            self.settings.save();
                            self.toast = format!("Imported profile \"{name}\".");
                        }
                        Err(e) => self.toast = format!("Import failed: {e}"),
                    }
                }
            }

            HitId::EditEco => {
                self.dropdown = None;
                self.editing_mode = PowerModeId::Eco;
            }
            HitId::EditEntertainment => {
                self.dropdown = None;
                self.editing_mode = PowerModeId::Entertainment;
            }
            HitId::EditBalanced => {
                self.dropdown = None;
                self.editing_mode = PowerModeId::Balanced60;
            }
            HitId::EditPerformance => {
                self.dropdown = None;
                self.editing_mode = PowerModeId::Performance;
            }

            HitId::OptHz => {
                let cur = self.settings.active_profile().mode_config(self.editing_mode).target_refresh_rate_hz;
                let mut items = vec![("Unchanged".into(), cur == 0)];
                let rates = if self.display_info.supported_rates.is_empty() {
                    vec![60, 120]
                } else {
                    self.display_info.supported_rates.clone()
                };
                for r in rates {
                    items.push((format!("{r} Hz"), r == cur));
                }
                self.open_dark_dropdown(HitId::OptHz, anchor, items);
            }
            HitId::OptHdr => {
                let cur = self.settings.active_profile().mode_config(self.editing_mode).hdr;
                let items = [HdrOption::Unchanged, HdrOption::Enable, HdrOption::Disable]
                    .iter()
                    .map(|o| (o.label().into(), *o == cur))
                    .collect();
                self.open_dark_dropdown(HitId::OptHdr, anchor, items);
            }
            HitId::OptPlan => {
                let cur = self.settings.active_profile().mode_config(self.editing_mode).power_plan;
                let items = [
                    PowerPlanOption::Unchanged,
                    PowerPlanOption::PowerSaver,
                    PowerPlanOption::Balanced,
                    PowerPlanOption::BestPerformance,
                ]
                .iter()
                .map(|o| (o.label().into(), *o == cur))
                .collect();
                self.open_dark_dropdown(HitId::OptPlan, anchor, items);
            }
            HitId::OptBatterySaver => {
                let cur = self.settings.active_profile().mode_config(self.editing_mode).battery_saver;
                let items = [
                    BatterySaverOption::Unchanged,
                    BatterySaverOption::EnableAlways,
                    BatterySaverOption::Default20,
                    BatterySaverOption::DisableAlways,
                ]
                .iter()
                .map(|o| (o.label().into(), *o == cur))
                .collect();
                self.open_dark_dropdown(HitId::OptBatterySaver, anchor, items);
            }
            HitId::OptCpuBoost => {
                let cur = self.settings.active_profile().mode_config(self.editing_mode).cpu_boost;
                let items = [CpuBoostOption::Unchanged, CpuBoostOption::Disable, CpuBoostOption::Enable]
                    .iter()
                    .map(|o| (o.label().into(), *o == cur))
                    .collect();
                self.open_dark_dropdown(HitId::OptCpuBoost, anchor, items);
            }
            HitId::OptMaxCpu => {
                let cur = self.settings.active_profile().mode_config(self.editing_mode).max_cpu_state_percent;
                let items = [
                    (0, "Unchanged"),
                    (50, "50% (ultra-quiet)"),
                    (60, "60%"),
                    (70, "70% (recommended for Eco / Video)"),
                    (80, "80%"),
                    (90, "90%"),
                    (100, "100% (Full CPU)"),
                ]
                .iter()
                .map(|(v, l)| ((*l).into(), *v == cur))
                .collect();
                self.open_dark_dropdown(HitId::OptMaxCpu, anchor, items);
            }
            HitId::OptTransparency => {
                let cur = self.settings.active_profile().mode_config(self.editing_mode).transparency;
                let items = [
                    TransparencyOption::Unchanged,
                    TransparencyOption::Disable,
                    TransparencyOption::Restore,
                ]
                .iter()
                .map(|o| (o.label().into(), *o == cur))
                .collect();
                self.open_dark_dropdown(HitId::OptTransparency, anchor, items);
            }
            HitId::OptBrightness => {
                let cur = self.settings.active_profile().mode_config(self.editing_mode).brightness_percent;
                let items = [
                    (-1, "Unchanged (Ambient / Manual)"),
                    (20, "20%"),
                    (35, "35%"),
                    (50, "50%"),
                    (70, "70%"),
                    (85, "85%"),
                    (100, "100%"),
                ]
                .iter()
                .map(|(v, l)| ((*l).into(), *v == cur))
                .collect();
                self.open_dark_dropdown(HitId::OptBrightness, anchor, items);
            }

            HitId::OptAutoUnplug | HitId::OptAutoPlug => {
                let cur = if hit == HitId::OptAutoPlug {
                    self.settings.active_profile().auto_on_plug
                } else {
                    self.settings.active_profile().auto_on_unplug
                };
                let items = [
                    PowerModeId::None,
                    PowerModeId::Eco,
                    PowerModeId::Entertainment,
                    PowerModeId::Balanced60,
                    PowerModeId::Performance,
                ]
                .iter()
                .map(|o| (o.label().into(), *o == cur))
                .collect();
                self.open_dark_dropdown(hit, anchor, items);
            }
            HitId::TglMinToTray => {
                self.dropdown = None;
                let p = self.settings.active_profile_mut();
                p.minimize_to_tray = !p.minimize_to_tray;
                self.settings.save();
                self.sync_tray_visibility();
                self.toast = "Tray behavior saved.".into();
            }
            HitId::TglCloseToTray => {
                self.dropdown = None;
                let p = self.settings.active_profile_mut();
                p.close_to_tray = !p.close_to_tray;
                self.settings.save();
                self.sync_tray_visibility();
                self.toast = "Close behavior saved.".into();
            }
            HitId::TglAutostart => {
                self.dropdown = None;
                let next = !power::autostart_is_enabled();
                let ok = power::autostart_set_enabled(next);
                self.toast = if ok {
                    if next {
                        "Autostart enabled (minimized in tray).".into()
                    } else {
                        "Autostart disabled.".into()
                    }
                } else {
                    "Could not update autostart entry.".into()
                };
            }
            HitId::TglSmartDock => {
                self.dropdown = None;
                if self.smart_dock.can_toggle() {
                    let next = !self.settings.smart_dock_charge_hold;
                    self.settings.smart_dock_charge_hold = next;
                    self.settings.save();
                    if next {
                        self.toast = format!(
                            "Smart Dock Charge Hold enabled ({}%).",
                            self.settings.smart_dock_charge_limit_percent
                        );
                    } else {
                        self.toast = "Smart Dock Charge Hold disabled.".into();
                    }
                    self.evaluate_smart_dock("Toggle");
                }
            }
            HitId::OptDockLimit => {
                if self.smart_dock.can_toggle() {
                    let cur = self.settings.smart_dock_charge_limit_percent;
                    let items = [
                        (60u8, "60% (maximum longevity)"),
                        (70u8, "70%"),
                        (80u8, "80% (recommended)"),
                        (85u8, "85%"),
                        (90u8, "90%"),
                    ]
                    .iter()
                    .map(|(v, l)| ((*l).into(), *v == cur))
                    .collect();
                    self.open_dark_dropdown(HitId::OptDockLimit, anchor, items);
                }
            }
            HitId::ScanRun => {
                self.dropdown = None;
                self.scan_items = scanner::scan_system();
                self.scan_scroll = 0;
                let active_count = self.scan_items.iter().filter(|i| !i.is_already_blocked()).count();
                self.toast = format!(
                    "Scan complete: {} items ({active_count} active).",
                    self.scan_items.len()
                );
                self.append_log(format!("[Scan] {}", self.toast));
            }
            HitId::ScanBlock => {
                self.dropdown = None;
                let (_ok, msg) = scanner::block_selected_with_backup(&self.scan_items);
                self.append_log(format!("[Block] {msg}"));
                self.toast = msg;
            }
            HitId::ScanRollback => {
                self.dropdown = None;
                let (_ok, msg) = scanner::run_rollback();
                self.append_log(format!("[Rollback] {msg}"));
                self.toast = msg;
            }
            HitId::ScanRow(idx) => {
                if let Some(item) = self.scan_items.get_mut(idx) {
                    if !item.is_already_blocked() {
                        item.selected = !item.selected;
                    }
                }
            }
            HitId::DropdownItem(_) => {}
        }
        unsafe {
            InvalidateRect(self.hwnd, null(), 0);
        }
    }

    fn resize_for_log(&self) {
        // Don't force-resize when the window is maximized
        if unsafe { IsZoomed(self.hwnd) } != 0 {
            return;
        }
        let base_h = if self.log_open { 600 } else { 510 };
        let mut rc: RECT = unsafe { std::mem::zeroed() };
        unsafe {
            windows_sys::Win32::UI::WindowsAndMessaging::GetWindowRect(self.hwnd, &mut rc);
            let cur_w = (rc.right - rc.left).max(self.s(550));
            SetWindowPos(
                self.hwnd,
                null_mut(),
                0,
                0,
                cur_w,
                self.s(base_h),
                SWP_NOZORDER | SWP_NOACTIVATE | 0x0002,
            );
        }
    }

    fn paint(&mut self) {
        self.hits.clear();
        unsafe {
            let mut ps: PAINTSTRUCT = std::mem::zeroed();
            let hdc = BeginPaint(self.hwnd, &mut ps);
            let mut rc: RECT = std::mem::zeroed();
            GetClientRect(self.hwnd, &mut rc);
            let w = rc.right - rc.left;
            let h = rc.bottom - rc.top;
            if w <= 0 || h <= 0 {
                EndPaint(self.hwnd, &ps);
                return;
            }

            let mem_dc = CreateCompatibleDC(hdc);
            let bmp = CreateCompatibleBitmap(hdc, w, h);
            let old_bmp = SelectObject(mem_dc, bmp as _);

            let bg_brush = CreateSolidBrush(COL_BG);
            FillRect(mem_dc, &rc, bg_brush);
            DeleteObject(bg_brush as _);
            SetBkMode(mem_dc, TRANSPARENT as i32);

            // Center content gracefully when maximized on wide displays
            let max_content = self.s(760);
            let pad = self.s(18);
            let content_w = (w - pad * 2).min(max_content);
            let cx = (w - content_w) / 2;
            let mut y = self.s(14);

            // Header
            let prof_name = self.settings.active_profile().name.clone();
            let title = format!("PowerOpt  ·  {prof_name}");
            draw_text(mem_dc, self.font_title, COL_TEXT, cx, y, content_w - self.s(74), self.s(22), &title, DT_LEFT);

            let pwr = power::get_power_info();
            let mut meta_parts = Vec::new();
            if self.display_info.width > 0 {
                meta_parts.push(format!(
                    "{} × {} · {} Hz",
                    self.display_info.width, self.display_info.height, self.display_info.refresh_rate_hz
                ));
            }
            if self.hdr_supported {
                meta_parts.push(if self.hdr_enabled { "HDR On".into() } else { "HDR Off".into() });
            }
            let mut pstr = if pwr.is_ac_online { "AC Power".to_string() } else { "Battery".to_string() };
            if pwr.battery_percent >= 0 {
                pstr.push_str(&format!(" {}%", pwr.battery_percent));
            }
            meta_parts.push(pstr);
            if let Some(badge) = self.smart_dock.header_badge() {
                meta_parts.push(badge);
            }
            draw_text(
                mem_dc,
                self.font_small,
                COL_MUTED,
                cx,
                y + self.s(22),
                content_w - self.s(74),
                self.s(18),
                &meta_parts.join("  ·  "),
                DT_LEFT,
            );

            // Gear / Back button
            let gear_w = self.s(if self.settings_open { 64 } else { 32 });
            let gear_rc = RECT {
                left: cx + content_w - gear_w,
                top: y + self.s(4),
                right: cx + content_w,
                bottom: y + self.s(34),
            };
            self.draw_button(
                mem_dc,
                gear_rc,
                if self.settings_open { "← Back" } else { "⚙" },
                self.hover == Some(HitId::ToggleSettings),
                false,
            );
            self.hits.push(HitRect { rect: gear_rc, id: HitId::ToggleSettings });

            y += self.s(50);

            let log_h = if self.log_open { self.s(86) } else { 0 };
            let footer_y = h - self.s(28) - log_h;

            if !self.settings_open {
                self.paint_main_view(mem_dc, cx, y, content_w);
            } else {
                self.paint_settings_view(mem_dc, cx, y, content_w, footer_y - y - self.s(8));
            }

            // Footer
            draw_text(mem_dc, self.font_small, COL_MUTED, cx, footer_y, content_w - self.s(70), self.s(20), &self.toast, DT_LEFT);

            let log_btn = RECT {
                left: cx + content_w - self.s(64),
                top: footer_y,
                right: cx + content_w,
                bottom: footer_y + self.s(20),
            };
            let log_lbl = if self.log_open { "Hide Log" } else { "Log" };
            draw_text(
                mem_dc,
                self.font_small,
                if self.hover == Some(HitId::ToggleLog) { COL_TEXT } else { COL_MUTED },
                log_btn.left,
                log_btn.top,
                log_btn.right - log_btn.left,
                log_btn.bottom - log_btn.top,
                log_lbl,
                DT_RIGHT,
            );
            self.hits.push(HitRect { rect: log_btn, id: HitId::ToggleLog });

            if self.log_open {
                let lrc = RECT {
                    left: cx,
                    top: footer_y + self.s(24),
                    right: cx + content_w,
                    bottom: h - self.s(10),
                };
                draw_round_box(mem_dc, lrc, rgb(0x06, 0x06, 0x06), COL_BORDER, self.s(4));
                let start = self.logs.len().saturating_sub(5);
                let mut ly = lrc.top + self.s(6);
                for line in &self.logs[start..] {
                    draw_text(mem_dc, self.font_mono, COL_MUTED, lrc.left + self.s(8), ly, lrc.right - lrc.left - self.s(16), self.s(14), line, DT_LEFT);
                    ly += self.s(14);
                }
            }

            // Pure Dark-Mode Dropdown Overlay (rendered on top of everything)
            if let Some(dd) = &self.dropdown {
                let pr = dd.popup_rect;
                draw_round_box(mem_dc, pr, COL_DROPDOWN_BG, COL_BORDER_ACT, self.s(6));
                let item_h = self.s(28);
                let mut iy = pr.top + self.s(4);
                let mut dd_hits = Vec::with_capacity(dd.items.len());
                for (idx, (label, checked)) in dd.items.iter().enumerate() {
                    let ir = RECT {
                        left: pr.left + self.s(4),
                        top: iy,
                        right: pr.right - self.s(4),
                        bottom: iy + item_h,
                    };
                    let hid = HitId::DropdownItem(idx);
                    if self.hover == Some(hid) {
                        draw_round_box(mem_dc, ir, COL_DROPDOWN_HOVER, COL_DROPDOWN_HOVER, self.s(4));
                    }
                    if *checked {
                        draw_text(mem_dc, self.font_bold, COL_ACCENT, ir.left + self.s(8), ir.top, self.s(16), item_h, "✓", DT_LEFT);
                    }
                    draw_text(
                        mem_dc,
                        if *checked { self.font_bold } else { self.font_small },
                        COL_TEXT,
                        ir.left + self.s(26),
                        ir.top,
                        ir.right - ir.left - self.s(34),
                        item_h,
                        label,
                        DT_LEFT,
                    );
                    dd_hits.push(HitRect { rect: ir, id: hid });
                    iy += item_h;
                }
                // Put dropdown hits at the front so they take priority over underlying controls
                self.hits.splice(0..0, dd_hits);
            }

            BitBlt(hdc, 0, 0, w, h, mem_dc, 0, 0, SRCCOPY);
            SelectObject(mem_dc, old_bmp);
            DeleteObject(bmp as _);
            DeleteDC(mem_dc);
            EndPaint(self.hwnd, &ps);
        }
    }

    fn paint_main_view(&mut self, hdc: *mut core::ffi::c_void, x: i32, mut y: i32, w: i32) {
        let p = self.settings.active_profile().clone();
        let rows = [
            (PowerModeId::Eco, HitId::ModeEco, "Eco Mode", p.eco.build_summary()),
            (PowerModeId::Entertainment, HitId::ModeEntertainment, "Entertainment", p.entertainment.build_summary()),
            (PowerModeId::Balanced60, HitId::ModeBalanced, "Balanced", p.balanced60.build_summary()),
            (PowerModeId::Performance, HitId::ModePerformance, "Performance", p.performance.build_summary()),
            (PowerModeId::None, HitId::ModeOff, "Off (Windows Default)", "Let Windows manage power and display settings".into()),
        ];

        for (mode, hit_id, title, sub) in rows {
            let row_h = self.s(if mode == PowerModeId::None { 50 } else { 58 });
            let r = RECT { left: x, top: y, right: x + w, bottom: y + row_h };
            let active = self.settings.active_mode == mode;
            let hovered = self.hover == Some(hit_id);

            let bg = if active { COL_ROW_ACTIVE } else if hovered { COL_ROW_HOVER } else { COL_ROW };
            let border = if active { COL_BORDER_ACT } else { COL_BORDER };
            draw_round_box(hdc, r, bg, border, self.s(6));

            if active {
                let bar = RECT {
                    left: r.left + 1,
                    top: r.top + self.s(6),
                    right: r.left + self.s(4),
                    bottom: r.bottom - self.s(6),
                };
                unsafe {
                    let br = CreateSolidBrush(COL_ACCENT);
                    FillRect(hdc, &bar, br);
                    DeleteObject(br as _);
                }
            }

            draw_text(hdc, self.font_bold, COL_TEXT, r.left + self.s(15), r.top + self.s(10), w - self.s(75), self.s(18), title, DT_LEFT);
            draw_text(hdc, self.font_small, COL_MUTED, r.left + self.s(15), r.top + self.s(30), w - self.s(75), self.s(16), &sub, DT_LEFT);

            if active {
                draw_text(hdc, self.font_small, COL_TEXT, r.right - self.s(62), r.top, self.s(48), row_h, "Active", DT_RIGHT);
            }

            self.hits.push(HitRect { rect: r, id: hit_id });
            y += row_h + self.s(8);
        }
    }

    fn paint_settings_view(&mut self, hdc: *mut core::ffi::c_void, x: i32, mut y: i32, w: i32, avail_h: i32) {
        let tabs = [
            (SettingsTab::Profiles, HitId::TabProfiles, "Profiles", self.s(70)),
            (SettingsTab::Behavior, HitId::TabBehavior, "Behavior", self.s(78)),
            (SettingsTab::Scan, HitId::TabScan, "System Scan", self.s(96)),
        ];
        let mut tx = x;
        for (t, hid, label, tw) in tabs {
            let tr = RECT { left: tx, top: y, right: tx + tw, bottom: y + self.s(26) };
            let active = self.settings_tab == t;
            draw_text(
                hdc,
                self.font_bold,
                if active { COL_TEXT } else { COL_MUTED },
                tr.left,
                tr.top,
                tw,
                self.s(22),
                label,
                DT_LEFT,
            );
            if active {
                let ul = RECT { left: tr.left, top: tr.bottom - self.s(2), right: tr.left + tw - self.s(14), bottom: tr.bottom };
                unsafe {
                    let br = CreateSolidBrush(COL_ACCENT);
                    FillRect(hdc, &ul, br);
                    DeleteObject(br as _);
                }
            }
            self.hits.push(HitRect { rect: tr, id: hid });
            tx += tw + self.s(4);
        }

        y += self.s(34);
        let body_h = (avail_h - self.s(34)).max(self.s(200));

        match self.settings_tab {
            SettingsTab::Profiles => self.paint_profiles_tab(hdc, x, y, w),
            SettingsTab::Behavior => self.paint_behavior_tab(hdc, x, y, w),
            SettingsTab::Scan => self.paint_scan_tab(hdc, x, y, w, body_h),
        }
    }

    fn paint_profiles_tab(&mut self, hdc: *mut core::ffi::c_void, x: i32, mut y: i32, w: i32) {
        let picker_rc = RECT { left: x, top: y, right: x + w, bottom: y + self.s(28) };
        let prof_name = self.settings.active_profile().name.clone();
        self.draw_selector_row(hdc, picker_rc, "Active Profile", &prof_name, HitId::PickProfile);
        y += self.s(34);

        let btns = [
            (HitId::DupProfile, "Duplicate", self.s(76)),
            (HitId::DelProfile, "Delete", self.s(62)),
            (HitId::ExportProfile, "Export", self.s(62)),
            (HitId::ImportProfile, "Import", self.s(62)),
        ];
        let mut bx = x;
        for (hid, lbl, bw) in btns {
            let br = RECT { left: bx, top: y, right: bx + bw, bottom: y + self.s(25) };
            self.draw_button(hdc, br, lbl, self.hover == Some(hid), false);
            self.hits.push(HitRect { rect: br, id: hid });
            bx += bw + self.s(6);
        }
        y += self.s(33);

        let modes = [
            (PowerModeId::Eco, HitId::EditEco, "Eco", self.s(54)),
            (PowerModeId::Entertainment, HitId::EditEntertainment, "Entertainment", self.s(102)),
            (PowerModeId::Balanced60, HitId::EditBalanced, "Balanced", self.s(74)),
            (PowerModeId::Performance, HitId::EditPerformance, "Performance", self.s(92)),
        ];
        let mut mx = x;
        for (m, hid, lbl, mw) in modes {
            let mr = RECT { left: mx, top: y, right: mx + mw, bottom: y + self.s(24) };
            self.draw_button(hdc, mr, lbl, self.hover == Some(hid), self.editing_mode == m);
            self.hits.push(HitRect { rect: mr, id: hid });
            mx += mw + self.s(6);
        }
        y += self.s(30);

        let cfg = self.settings.active_profile().mode_config(self.editing_mode).clone();
        let hz_str = if cfg.target_refresh_rate_hz > 0 {
            format!("{} Hz", cfg.target_refresh_rate_hz)
        } else {
            "Unchanged".into()
        };
        let cpu_str = if cfg.max_cpu_state_percent > 0 {
            format!("{}%", cfg.max_cpu_state_percent)
        } else {
            "Unchanged".into()
        };
        let bright_str = if cfg.brightness_percent >= 0 {
            format!("{}%", cfg.brightness_percent)
        } else {
            "Unchanged (Ambient/Manual)".into()
        };

        let fields = [
            ("Refresh Rate", hz_str, HitId::OptHz),
            ("HDR", cfg.hdr.label().into(), HitId::OptHdr),
            ("Power Plan", cfg.power_plan.label().into(), HitId::OptPlan),
            ("Battery Saver", cfg.battery_saver.label().into(), HitId::OptBatterySaver),
            ("CPU Turbo Boost", cfg.cpu_boost.label().into(), HitId::OptCpuBoost),
            ("Max CPU State", cpu_str, HitId::OptMaxCpu),
            ("Transparency", cfg.transparency.label().into(), HitId::OptTransparency),
            ("Brightness", bright_str, HitId::OptBrightness),
        ];

        for (lbl, val, hid) in fields {
            let r = RECT { left: x, top: y, right: x + w, bottom: y + self.s(26) };
            self.draw_selector_row(hdc, r, lbl, &val, hid);
            y += self.s(29);
        }
    }

    fn paint_behavior_tab(&mut self, hdc: *mut core::ffi::c_void, x: i32, mut y: i32, w: i32) {
        let p = self.settings.active_profile().clone();

        let r1 = RECT { left: x, top: y, right: x + w, bottom: y + self.s(30) };
        self.draw_selector_row(hdc, r1, "On Unplug (Battery / DC)", p.auto_on_unplug.label(), HitId::OptAutoUnplug);
        y += self.s(35);

        let r2 = RECT { left: x, top: y, right: x + w, bottom: y + self.s(30) };
        self.draw_selector_row(hdc, r2, "On Plug-In (AC Power)", p.auto_on_plug.label(), HitId::OptAutoPlug);
        y += self.s(38);

        let toggles = [
            ("Minimize to System Tray", "Hides window from taskbar when minimized", p.minimize_to_tray, HitId::TglMinToTray),
            ("Close (X) to System Tray", "Keep running in tray (use Tray -> Exit to quit)", p.close_to_tray, HitId::TglCloseToTray),
            ("Start with Windows", "Launches silently minimized in tray at login", power::autostart_is_enabled(), HitId::TglAutostart),
        ];

        for (title, sub, on, hid) in toggles {
            let row_h = self.s(41);
            let r = RECT { left: x, top: y, right: x + w, bottom: y + row_h };
            let bg = if self.hover == Some(hid) { COL_ROW_HOVER } else { COL_ROW };
            draw_round_box(hdc, r, bg, COL_BORDER, self.s(5));
            draw_text(hdc, self.font_regular, COL_TEXT, r.left + self.s(12), r.top + self.s(5), w - self.s(70), self.s(16), title, DT_LEFT);
            draw_text(hdc, self.font_small, COL_MUTED, r.left + self.s(12), r.top + self.s(21), w - self.s(70), self.s(15), sub, DT_LEFT);

            let tw = self.s(36);
            let th = self.s(18);
            let tr = RECT {
                left: r.right - self.s(12) - tw,
                top: r.top + (row_h - th) / 2,
                right: r.right - self.s(12),
                bottom: r.top + (row_h + th) / 2,
            };
            draw_round_box(hdc, tr, if on { COL_ACCENT } else { COL_TOGGLE_OFF }, if on { COL_ACCENT } else { COL_BORDER_ACT }, th);
            let knob_sz = self.s(12);
            let kx = if on { tr.right - knob_sz - self.s(3) } else { tr.left + self.s(3) };
            let ky = tr.top + (th - knob_sz) / 2;
            let kr = RECT { left: kx, top: ky, right: kx + knob_sz, bottom: ky + knob_sz };
            draw_round_box(hdc, kr, if on { COL_BG } else { COL_MUTED }, if on { COL_BG } else { COL_MUTED }, knob_sz);

            self.hits.push(HitRect { rect: r, id: hid });
            y += row_h + self.s(5);
        }

        // Smart Dock Charge Hold (80% / Hold) — Multi-Vendor + Strict Bypass Protection
        y += self.s(4);
        let can_toggle = self.smart_dock.can_toggle();
        let dock_on = can_toggle && self.settings.smart_dock_charge_hold;
        let dock_limit = self.settings.smart_dock_charge_limit_percent;
        let dock_title = format!("Smart Dock Charge Hold ({dock_limit}% / Hold)");
        let dock_status = self.smart_dock.ui_status_line(dock_on, dock_limit);

        let dock_h = self.s(44);
        let dock_r = RECT { left: x, top: y, right: x + w, bottom: y + dock_h };
        let (card_bg, card_border, title_col, sub_col) = if can_toggle {
            let bg = if self.hover == Some(HitId::TglSmartDock) { COL_ROW_HOVER } else { COL_ROW };
            let border = if dock_on { COL_BORDER_ACT } else { COL_BORDER };
            (bg, border, COL_TEXT, COL_MUTED)
        } else {
            (COL_DISABLED_BG, COL_DISABLED_BORDER, COL_DISABLED_TEXT, COL_DISABLED_TEXT)
        };
        draw_round_box(hdc, dock_r, card_bg, card_border, self.s(5));
        draw_text(hdc, self.font_regular, title_col, dock_r.left + self.s(12), dock_r.top + self.s(6), w - self.s(70), self.s(16), &dock_title, DT_LEFT);
        draw_text(hdc, self.font_small, sub_col, dock_r.left + self.s(12), dock_r.top + self.s(23), w - self.s(70), self.s(15), &dock_status, DT_LEFT);

        let tw = self.s(36);
        let th = self.s(18);
        let tr = RECT {
            left: dock_r.right - self.s(12) - tw,
            top: dock_r.top + (dock_h - th) / 2,
            right: dock_r.right - self.s(12),
            bottom: dock_r.top + (dock_h + th) / 2,
        };
        let (tgl_bg, tgl_border, knob_col) = if !can_toggle {
            (COL_DISABLED_TOGGLE, COL_DISABLED_BORDER, COL_DISABLED_KNOB)
        } else if dock_on {
            (COL_ACCENT, COL_ACCENT, COL_BG)
        } else {
            (COL_TOGGLE_OFF, COL_BORDER_ACT, COL_MUTED)
        };
        draw_round_box(hdc, tr, tgl_bg, tgl_border, th);
        let knob_sz = self.s(12);
        let kx = if dock_on { tr.right - knob_sz - self.s(3) } else { tr.left + self.s(3) };
        let ky = tr.top + (th - knob_sz) / 2;
        let kr = RECT { left: kx, top: ky, right: kx + knob_sz, bottom: ky + knob_sz };
        draw_round_box(hdc, kr, knob_col, knob_col, knob_sz);

        if can_toggle {
            self.hits.push(HitRect { rect: dock_r, id: HitId::TglSmartDock });
        }
        y += dock_h + self.s(5);

        if can_toggle {
            let lim_rc = RECT { left: x, top: y, right: x + w, bottom: y + self.s(27) };
            let lim_val = format!("{dock_limit}%");
            self.draw_selector_row(hdc, lim_rc, "Dock Charge Threshold", &lim_val, HitId::OptDockLimit);
        } else if let Some(notice) = self.smart_dock.disabled_notice() {
            draw_text(hdc, self.font_small, COL_MUTED, x + self.s(4), y, w - self.s(8), self.s(18), &notice, DT_LEFT);
        }
    }

    fn paint_scan_tab(&mut self, hdc: *mut core::ffi::c_void, x: i32, mut y: i32, w: i32, body_h: i32) {
        let btns = [
            (HitId::ScanRun, "Scan System", self.s(92)),
            (HitId::ScanBlock, "Block Selected (Backup)", self.s(152)),
            (HitId::ScanRollback, "Rollback", self.s(72)),
        ];
        let mut bx = x;
        for (hid, lbl, bw) in btns {
            let br = RECT { left: bx, top: y, right: bx + bw, bottom: y + self.s(26) };
            self.draw_button(hdc, br, lbl, self.hover == Some(hid), false);
            self.hits.push(HitRect { rect: br, id: hid });
            bx += bw + self.s(6);
        }
        y += self.s(32);

        draw_text(
            hdc,
            self.font_small,
            COL_MUTED,
            x,
            y,
            w,
            self.s(16),
            "Microsoft Defender / Windows Security is strictly protected and never touched.",
            DT_LEFT,
        );
        y += self.s(22);

        let list_h = (body_h - self.s(54)).max(self.s(140));
        let list_rc = RECT { left: x, top: y, right: x + w, bottom: y + list_h };
        draw_round_box(hdc, list_rc, rgb(0x06, 0x06, 0x06), COL_BORDER, self.s(5));

        if self.scan_items.is_empty() {
            draw_text(
                hdc,
                self.font_small,
                COL_MUTED,
                list_rc.left + self.s(12),
                list_rc.top + self.s(14),
                w - self.s(24),
                self.s(20),
                "Click \"Scan System\" to inspect dispensable background services.",
                DT_LEFT,
            );
            return;
        }

        let row_h = self.s(24);
        let max_rows = ((list_rc.bottom - list_rc.top - self.s(8)) / row_h).max(1) as usize;
        let mut ry = list_rc.top + self.s(4);

        for (offset, idx) in (self.scan_scroll..self.scan_items.len()).take(max_rows).enumerate() {
            let item = &self.scan_items[idx];
            let r = RECT { left: list_rc.left + self.s(4), top: ry, right: list_rc.right - self.s(4), bottom: ry + row_h };
            let hid = HitId::ScanRow(idx);
            if self.hover == Some(hid) || offset % 2 == 1 {
                let bg = if self.hover == Some(hid) { COL_ROW_HOVER } else { COL_ROW };
                unsafe {
                    let br = CreateSolidBrush(bg);
                    FillRect(hdc, &r, br);
                    DeleteObject(br as _);
                }
            }
            let mark = if item.is_already_blocked() { "—" } else if item.selected { "[x]" } else { "[ ]" };
            let line = format!("{mark}  {}  ({} · {})", item.name, item.category, item.current_state);
            let col = if item.is_already_blocked() { COL_MUTED } else { COL_TEXT };
            draw_text(hdc, self.font_small, col, r.left + self.s(8), r.top, r.right - r.left - self.s(16), row_h, &line, DT_LEFT);
            self.hits.push(HitRect { rect: r, id: hid });
            ry += row_h;
        }
    }

    fn draw_selector_row(&mut self, hdc: *mut core::ffi::c_void, r: RECT, label: &str, value: &str, id: HitId) {
        let is_open = self.dropdown.as_ref().map(|d| d.owner == id).unwrap_or(false);
        let hovered = self.hover == Some(id) || is_open;
        draw_round_box(hdc, r, if hovered { COL_ROW_HOVER } else { COL_ROW }, if hovered { COL_BORDER_ACT } else { COL_BORDER }, self.s(4));
        let h = r.bottom - r.top;
        draw_text(hdc, self.font_small, COL_MUTED, r.left + self.s(10), r.top, self.s(165), h, label, DT_LEFT);
        let val_disp = format!("{value}  ▾");
        draw_text(hdc, self.font_small, COL_TEXT, r.left + self.s(175), r.top, r.right - r.left - self.s(185), h, &val_disp, DT_RIGHT);
        self.hits.push(HitRect { rect: r, id });
    }

    fn draw_button(&self, hdc: *mut core::ffi::c_void, r: RECT, text: &str, hovered: bool, active: bool) {
        let bg = if active { COL_ROW_ACTIVE } else if hovered { COL_ROW_HOVER } else { COL_ROW };
        let border = if active { COL_ACCENT } else if hovered { COL_BORDER_ACT } else { COL_BORDER };
        draw_round_box(hdc, r, bg, border, self.s(4));
        draw_text(
            hdc,
            self.font_small,
            if active || hovered { COL_TEXT } else { rgb(0xD4, 0xD4, 0xD8) },
            r.left,
            r.top,
            r.right - r.left,
            r.bottom - r.top,
            text,
            DT_CENTER,
        );
    }
}

fn draw_round_box(hdc: *mut core::ffi::c_void, r: RECT, fill: u32, border: u32, radius: i32) {
    unsafe {
        let br = CreateSolidBrush(fill);
        let pen = CreatePen(PS_SOLID as i32, 1, border);
        let old_br = SelectObject(hdc, br as _);
        let old_pen = SelectObject(hdc, pen as _);
        RoundRect(hdc, r.left, r.top, r.right, r.bottom, radius, radius);
        SelectObject(hdc, old_br);
        SelectObject(hdc, old_pen);
        DeleteObject(br as _);
        DeleteObject(pen as _);
    }
}

fn draw_text(
    hdc: *mut core::ffi::c_void,
    font: HFONT,
    color: u32,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    text: &str,
    align: u32,
) {
    if w <= 0 || h <= 0 {
        return;
    }
    unsafe {
        let old_font = SelectObject(hdc, font as _);
        SetTextColor(hdc, color);
        let mut r = RECT {
            left: x,
            top: y,
            right: x + w,
            bottom: y + h,
        };
        let mut wide: Vec<u16> = text.encode_utf16().collect();
        DrawTextW(
            hdc,
            wide.as_mut_ptr(),
            wide.len() as i32,
            &mut r,
            align | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX,
        );
        SelectObject(hdc, old_font);
        let _ = GetStockObject(NULL_PEN);
    }
}

fn point_in_rect(x: i32, y: i32, r: RECT) -> bool {
    x >= r.left && x <= r.right && y >= r.top && y <= r.bottom
}

fn save_json_dialog(hwnd: HWND, default_name: &str) -> Option<PathBuf> {
    let mut buf = [0u16; 520];
    let clean: String = default_name
        .chars()
        .map(|c| if c.is_alphanumeric() || c == '-' || c == '_' { c } else { '_' })
        .collect();
    let initial = format!("{clean}.json");
    for (d, s) in buf.iter_mut().zip(initial.encode_utf16()) {
        *d = s;
    }
    let filter: Vec<u16> = "JSON Profile (*.json)\0*.json\0\0".encode_utf16().collect();
    let def_ext = to_wide("json");
    let mut ofn: OPENFILENAMEW = unsafe { std::mem::zeroed() };
    ofn.lStructSize = size_of::<OPENFILENAMEW>() as u32;
    ofn.hwndOwner = hwnd;
    ofn.lpstrFilter = filter.as_ptr();
    ofn.lpstrFile = buf.as_mut_ptr();
    ofn.nMaxFile = buf.len() as u32;
    ofn.lpstrDefExt = def_ext.as_ptr();
    ofn.Flags = OFN_OVERWRITEPROMPT | OFN_PATHMUSTEXIST;
    if unsafe { GetSaveFileNameW(&mut ofn) } != 0 {
        let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
        Some(PathBuf::from(String::from_utf16_lossy(&buf[..end])))
    } else {
        None
    }
}

fn open_json_dialog(hwnd: HWND) -> Option<PathBuf> {
    let mut buf = [0u16; 520];
    let filter: Vec<u16> = "JSON Profile (*.json)\0*.json\0\0".encode_utf16().collect();
    let mut ofn: OPENFILENAMEW = unsafe { std::mem::zeroed() };
    ofn.lStructSize = size_of::<OPENFILENAMEW>() as u32;
    ofn.hwndOwner = hwnd;
    ofn.lpstrFilter = filter.as_ptr();
    ofn.lpstrFile = buf.as_mut_ptr();
    ofn.nMaxFile = buf.len() as u32;
    ofn.Flags = OFN_FILEMUSTEXIST | OFN_PATHMUSTEXIST;
    if unsafe { GetOpenFileNameW(&mut ofn) } != 0 {
        let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
        Some(PathBuf::from(String::from_utf16_lossy(&buf[..end])))
    } else {
        None
    }
}

unsafe extern "system" fn wnd_proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if msg == WM_CREATE {
        let cs = &*(lparam as *const windows_sys::Win32::UI::WindowsAndMessaging::CREATESTRUCTW);
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, cs.lpCreateParams as isize);
        let state = &mut *(cs.lpCreateParams as *mut AppState);
        state.hwnd = hwnd;
        state.dpi = GetDpiForWindow(hwnd).max(96);
        state.rebuild_fonts();

        let dark: i32 = 1;
        let _ = DwmSetWindowAttribute(hwnd, DWMWA_USE_IMMERSIVE_DARK_MODE as u32, &dark as *const _ as _, 4);
        let black: u32 = 0x0000_0000;
        let _ = DwmSetWindowAttribute(hwnd, DWMWA_CAPTION_COLOR, &black as *const _ as _, 4);

        state.sync_tray_visibility();
        state.evaluate_auto_rules("Startup", true);
        state.evaluate_smart_dock("Startup");
        return 0;
    }

    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut AppState;
    if ptr.is_null() {
        return DefWindowProcW(hwnd, msg, wparam, lparam);
    }
    let state = &mut *ptr;

    match msg {
        WM_ERASEBKGND => 1,
        WM_GETMINMAXINFO => {
            let mmi = &mut *(lparam as *mut MINMAXINFO);
            mmi.ptMinTrackSize = POINT {
                x: state.s(500),
                y: state.s(490),
            };
            0
        }
        WM_SIZE => {
            state.dropdown = None;
            InvalidateRect(hwnd, null(), 0);
            0
        }
        WM_PAINT => {
            state.paint();
            0
        }
        WM_DPICHANGED => {
            state.dpi = ((wparam as u32) & 0xFFFF).max(96);
            state.dropdown = None;
            state.rebuild_fonts();
            let suggested = &*(lparam as *const RECT);
            SetWindowPos(
                hwnd,
                null_mut(),
                suggested.left,
                suggested.top,
                suggested.right - suggested.left,
                suggested.bottom - suggested.top,
                SWP_NOZORDER | SWP_NOACTIVATE,
            );
            InvalidateRect(hwnd, null(), 0);
            0
        }
        WM_KEYDOWN => {
            if wparam as u16 == VK_ESCAPE && state.dropdown.is_some() {
                state.dropdown = None;
                InvalidateRect(hwnd, null(), 0);
            }
            0
        }
        WM_MOUSEMOVE => {
            let x = (lparam as i32 & 0xFFFF) as i16 as i32;
            let y = ((lparam as i32 >> 16) & 0xFFFF) as i16 as i32;
            let found = if let Some(dd) = &state.dropdown {
                if point_in_rect(x, y, dd.popup_rect) {
                    state
                        .hits
                        .iter()
                        .find(|h| matches!(h.id, HitId::DropdownItem(_)) && point_in_rect(x, y, h.rect))
                        .map(|h| h.id)
                } else {
                    None
                }
            } else {
                state.hits.iter().find(|h| point_in_rect(x, y, h.rect)).map(|h| h.id)
            };
            if found != state.hover {
                state.hover = found;
                InvalidateRect(hwnd, null(), 0);
            }
            0
        }
        WM_SETCURSOR => {
            if (lparam as u32 & 0xFFFF) == 1 {
                let cursor = if state.hover.is_some() { IDC_HAND } else { IDC_ARROW };
                windows_sys::Win32::UI::WindowsAndMessaging::SetCursor(LoadCursorW(null_mut(), cursor));
                return 1;
            }
            DefWindowProcW(hwnd, msg, wparam, lparam)
        }
        WM_LBUTTONDOWN => {
            let x = (lparam as i32 & 0xFFFF) as i16 as i32;
            let y = ((lparam as i32 >> 16) & 0xFFFF) as i16 as i32;

            // If dark dropdown is open, handle click inside it or dismiss when clicking outside
            if let Some(dd) = &state.dropdown {
                if point_in_rect(x, y, dd.popup_rect) {
                    let item_hit = state
                        .hits
                        .iter()
                        .find(|h| matches!(h.id, HitId::DropdownItem(_)) && point_in_rect(x, y, h.rect))
                        .map(|h| (h.id, h.rect));
                    if let Some((id, anchor)) = item_hit {
                        state.handle_click(id, anchor);
                    }
                    return 0;
                } else {
                    let was_owner_anchor = point_in_rect(x, y, dd.anchor);
                    state.dropdown = None;
                    InvalidateRect(hwnd, null(), 0);
                    if was_owner_anchor {
                        return 0;
                    }
                }
            }

            let hit = state
                .hits
                .iter()
                .find(|h| !matches!(h.id, HitId::DropdownItem(_)) && point_in_rect(x, y, h.rect))
                .map(|h| (h.id, h.rect));
            if let Some((id, anchor)) = hit {
                state.handle_click(id, anchor);
            }
            0
        }
        WM_MOUSEWHEEL => {
            if state.settings_open && state.settings_tab == SettingsTab::Scan && !state.scan_items.is_empty() {
                let delta = ((wparam >> 16) as u16) as i16;
                if delta < 0 && state.scan_scroll + 1 < state.scan_items.len() {
                    state.scan_scroll += 1;
                    InvalidateRect(hwnd, null(), 0);
                } else if delta > 0 && state.scan_scroll > 0 {
                    state.scan_scroll -= 1;
                    InvalidateRect(hwnd, null(), 0);
                }
            }
            0
        }
        WM_SYSCOMMAND => {
            if ((wparam as u32) & 0xFFF0) == SC_MINIMIZE && state.settings.active_profile().minimize_to_tray {
                state.minimize_to_tray();
                return 0;
            }
            DefWindowProcW(hwnd, msg, wparam, lparam)
        }
        WM_POWERBROADCAST => {
            if wparam as u32 == PBT_APMPOWERSTATUSCHANGE {
                state.evaluate_auto_rules("Power Event", false);
                state.evaluate_smart_dock("Power Event");
                InvalidateRect(hwnd, null(), 0);
            }
            1
        }
        WM_DISPLAYCHANGE => {
            state.refresh_live_status();
            state.evaluate_smart_dock("Display Event");
            InvalidateRect(hwnd, null(), 0);
            0
        }
        WM_DEVICECHANGE => {
            if wparam == DBT_DEVNODES_CHANGED
                || wparam == DBT_DEVICEARRIVAL
                || wparam == DBT_DEVICEREMOVECOMPLETE
            {
                state.evaluate_smart_dock("Device Event");
                InvalidateRect(hwnd, null(), 0);
            }
            1
        }
        WM_TIMER => {
            if wparam == TIMER_BYPASS_VERIFY {
                state.handle_verify_timer();
            }
            0
        }
        WM_TRAYICON => {
            let action = state.tray.as_ref().and_then(|t| t.handle_message(lparam));
            if let Some(act) = action {
                match act {
                    TrayAction::Mode(m) => state.apply_mode(m, "Tray"),
                    TrayAction::Open => state.restore_from_tray(),
                    TrayAction::Exit => {
                        state.allow_real_close = true;
                        DestroyWindow(hwnd);
                    }
                }
            }
            0
        }
        WM_CLOSE => {
            if !state.allow_real_close && state.settings.active_profile().close_to_tray {
                state.minimize_to_tray();
                return 0;
            }
            DestroyWindow(hwnd);
            0
        }
        WM_DESTROY => {
            KillTimer(hwnd, TIMER_BYPASS_VERIFY);
            state.smart_dock.on_app_exit();
            state.tray = None;
            state.destroy_fonts();
            PostQuitMessage(0);
            0
        }
        WM_NCDESTROY => {
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
            drop(Box::from_raw(ptr));
            0
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

pub fn run(start_minimized: bool) {
    unsafe {
        let hinstance = GetModuleHandleW(null());
        let class_name = to_wide("PowerOptNativeWindow");
        let title = to_wide("PowerOpt");
        let hicon = LoadIconW(hinstance, 1 as *const u16);

        let wc = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(wnd_proc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: hinstance,
            hIcon: hicon,
            hCursor: LoadCursorW(null_mut(), IDC_ARROW),
            hbrBackground: null_mut(),
            lpszMenuName: null(),
            lpszClassName: class_name.as_ptr(),
            hIconSm: hicon,
        };
        RegisterClassExW(&wc);

        let state = Box::new(AppState::new(start_minimized));
        let state_ptr = Box::into_raw(state);

        let init_w = 550;
        let init_h = 510;
        let sx = GetSystemMetrics(SM_CXSCREEN);
        let sy = GetSystemMetrics(SM_CYSCREEN);
        let px = if sx > init_w { (sx - init_w) / 2 } else { CW_USEDEFAULT };
        let py = if sy > init_h { (sy - init_h) / 2 } else { CW_USEDEFAULT };

        let hwnd = CreateWindowExW(
            0,
            class_name.as_ptr(),
            title.as_ptr(),
            WS_OVERLAPPEDWINDOW | WS_CLIPCHILDREN,
            px,
            py,
            init_w,
            init_h,
            null_mut(),
            null_mut(),
            hinstance,
            state_ptr as *mut _,
        );

        if hwnd.is_null() {
            drop(Box::from_raw(state_ptr));
            return;
        }

        let dpi = GetDpiForWindow(hwnd).max(96) as i32;
        let sw = (init_w * dpi + 48) / 96;
        let sh = (init_h * dpi + 48) / 96;
        let cx = if sx > sw { (sx - sw) / 2 } else { 40 };
        let cy = if sy > sh { (sy - sh) / 2 } else { 40 };
        SetWindowPos(hwnd, null_mut(), cx, cy, sw, sh, SWP_NOZORDER);

        if start_minimized {
            (*state_ptr).minimize_to_tray();
        } else {
            ShowWindow(hwnd, SW_SHOW);
        }

        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}
