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
    DEFAULT_CHARSET, DEFAULT_PITCH, DT_END_ELLIPSIS, DT_LEFT, DT_RIGHT, DT_SINGLELINE,
    DT_VCENTER, FF_DONTCARE, FW_NORMAL, FW_SEMIBOLD, HFONT, NULL_PEN, OUT_DEFAULT_PRECIS,
    PAINTSTRUCT, PS_SOLID, SRCCOPY, TRANSPARENT,
};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::Controls::Dialogs::{
    GetOpenFileNameW, GetSaveFileNameW, OFN_FILEMUSTEXIST, OFN_OVERWRITEPROMPT, OFN_PATHMUSTEXIST,
    OPENFILENAMEW,
};
use windows_sys::Win32::UI::HiDpi::GetDpiForWindow;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreatePopupMenu, CreateWindowExW, DefWindowProcW, DestroyMenu, DestroyWindow,
    DispatchMessageW, GetClientRect, GetMessageW, GetSystemMetrics, GetWindowLongPtrW,
    LoadCursorW, LoadIconW, PostQuitMessage, RegisterClassExW, SetForegroundWindow,
    SetWindowLongPtrW, SetWindowPos, ShowWindow, TrackPopupMenuEx, TranslateMessage,
    CS_HREDRAW, CS_VREDRAW, CW_USEDEFAULT, GWLP_USERDATA, IDC_ARROW, IDC_HAND, MF_CHECKED,
    MF_STRING, MSG, PBT_APMPOWERSTATUSCHANGE, SC_MINIMIZE, SM_CXSCREEN, SM_CYSCREEN, SWP_NOACTIVATE,
    SWP_NOZORDER, SW_HIDE, SW_RESTORE, SW_SHOW, TPM_LEFTALIGN, TPM_RETURNCMD, WM_CLOSE, WM_CREATE,
    WM_DESTROY, WM_DPICHANGED, WM_ERASEBKGND, WM_LBUTTONDOWN, WM_MOUSEMOVE, WM_MOUSEWHEEL,
    WM_NCDESTROY, WM_PAINT, WM_POWERBROADCAST, WM_SETCURSOR, WM_SYSCOMMAND, WNDCLASSEXW,
    WS_CAPTION, WS_CLIPCHILDREN, WS_MINIMIZEBOX, WS_SYSMENU,
};

const DWMWA_CAPTION_COLOR: u32 = 35;

// Win32 COLORREF is 0x00BBGGRR
const fn rgb(r: u8, g: u8, b: u8) -> u32 {
    (r as u32) | ((g as u32) << 8) | ((b as u32) << 16)
}

const COL_BG: u32 = rgb(0x00, 0x00, 0x00);
const COL_ROW: u32 = rgb(0x0A, 0x0A, 0x0A);
const COL_ROW_HOVER: u32 = rgb(0x12, 0x12, 0x12);
const COL_ROW_ACTIVE: u32 = rgb(0x16, 0x16, 0x18);
const COL_BORDER: u32 = rgb(0x22, 0x22, 0x26);
const COL_BORDER_ACT: u32 = rgb(0x45, 0x45, 0x4C);
const COL_TEXT: u32 = rgb(0xF4, 0xF4, 0xF5);
const COL_MUTED: u32 = rgb(0x88, 0x88, 0x90);
const COL_ACCENT: u32 = rgb(0xF4, 0xF4, 0xF5);
const COL_TOGGLE_OFF: u32 = rgb(0x20, 0x20, 0x24);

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
    ScanRun,
    ScanBlock,
    ScanRollback,
    ScanRow(usize),
}

struct HitRect {
    rect: RECT,
    id: HitId,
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
    toast: String,
    logs: Vec<String>,
    scan_items: Vec<ScanItem>,
    scan_scroll: usize,
    tray: Option<NativeTrayIcon>,
    hits: Vec<HitRect>,
    hover: Option<HitId>,
    font_title: HFONT,
    font_bold: HFONT,
    font_regular: HFONT,
    font_small: HFONT,
    font_mono: HFONT,
}

impl AppState {
    fn new(started_minimized: bool) -> Self {
        let settings = AppSettings::load();
        let display_info = display::get_current_mode();
        let hdr_st = hdr::get_primary_hdr_status();
        let pwr = power::get_power_info();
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
            toast: "Ready".into(),
            logs: vec!["PowerOpt native Rust engine ready (0% idle CPU).".into()],
            scan_items: Vec::new(),
            scan_scroll: 0,
            tray: None,
            hits: Vec::new(),
            hover: None,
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

    fn show_popup_choices(&self, anchor: RECT, items: &[(&str, bool)]) -> Option<usize> {
        unsafe {
            let hmenu = CreatePopupMenu();
            if hmenu.is_null() {
                return None;
            }
            for (idx, (label, checked)) in items.iter().enumerate() {
                let w = to_wide(label);
                let flags = MF_STRING | if *checked { MF_CHECKED } else { 0 };
                AppendMenuW(hmenu, flags, idx + 1, w.as_ptr());
            }
            let mut pt = POINT {
                x: anchor.left,
                y: anchor.bottom,
            };
            windows_sys::Win32::Graphics::Gdi::ClientToScreen(self.hwnd, &mut pt);
            SetForegroundWindow(self.hwnd);
            let cmd = TrackPopupMenuEx(
                hmenu,
                TPM_RETURNCMD | TPM_LEFTALIGN,
                pt.x,
                pt.y,
                self.hwnd,
                null_mut(),
            ) as usize;
            DestroyMenu(hmenu);
            if cmd > 0 {
                Some(cmd - 1)
            } else {
                None
            }
        }
    }

    fn handle_click(&mut self, hit: HitId, anchor: RECT) {
        match hit {
            HitId::ToggleSettings => {
                self.settings_open = !self.settings_open;
            }
            HitId::ModeEco => self.apply_mode(PowerModeId::Eco, "Manual"),
            HitId::ModeEntertainment => self.apply_mode(PowerModeId::Entertainment, "Manual"),
            HitId::ModeBalanced => self.apply_mode(PowerModeId::Balanced60, "Manual"),
            HitId::ModePerformance => self.apply_mode(PowerModeId::Performance, "Manual"),
            HitId::ModeOff => self.apply_mode(PowerModeId::None, "Manual"),
            HitId::ToggleLog => {
                self.log_open = !self.log_open;
                self.resize_for_log();
            }
            HitId::TabProfiles => self.settings_tab = SettingsTab::Profiles,
            HitId::TabBehavior => self.settings_tab = SettingsTab::Behavior,
            HitId::TabScan => self.settings_tab = SettingsTab::Scan,

            HitId::PickProfile => {
                let names: Vec<(String, bool)> = self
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
                let refs: Vec<(&str, bool)> = names.iter().map(|(s, c)| (s.as_str(), *c)).collect();
                if let Some(idx) = self.show_popup_choices(anchor, &refs) {
                    let chosen = self.settings.profiles[idx].name.clone();
                    self.settings.active_profile_name = chosen.clone();
                    self.settings.save();
                    self.sync_tray_visibility();
                    self.evaluate_auto_rules("Profile", true);
                    self.toast = format!("Loaded profile \"{chosen}\".");
                }
            }
            HitId::DupProfile => {
                let mut copy = self.settings.active_profile().clone();
                let base = format!("{} (Copy)", copy.name);
                let mut name = base.clone();
                let mut i = 2;
                while self
                    .settings
                    .profiles
                    .iter()
                    .any(|p| p.name.eq_ignore_ascii_case(&name))
                {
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
                if self.settings.profiles.len() > 1 {
                    let cur = self.settings.active_profile_name.clone();
                    self.settings
                        .profiles
                        .retain(|p| !p.name.eq_ignore_ascii_case(&cur));
                    self.settings.active_profile_name = self.settings.profiles[0].name.clone();
                    self.settings.save();
                    self.toast = format!("Deleted profile \"{cur}\".");
                }
            }
            HitId::ExportProfile => {
                if let Some(path) = save_json_dialog(self.hwnd, &self.settings.active_profile().name) {
                    match AppSettings::export_profile(self.settings.active_profile(), &path) {
                        Ok(()) => self.toast = "Profile exported.".into(),
                        Err(e) => self.toast = format!("Export failed: {e}"),
                    }
                }
            }
            HitId::ImportProfile => {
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
                            while self
                                .settings
                                .profiles
                                .iter()
                                .any(|p| p.name.eq_ignore_ascii_case(&name))
                            {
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

            HitId::EditEco => self.editing_mode = PowerModeId::Eco,
            HitId::EditEntertainment => self.editing_mode = PowerModeId::Entertainment,
            HitId::EditBalanced => self.editing_mode = PowerModeId::Balanced60,
            HitId::EditPerformance => self.editing_mode = PowerModeId::Performance,

            HitId::OptHz => {
                let cur = self.settings.active_profile().mode_config(self.editing_mode).target_refresh_rate_hz;
                let mut opts: Vec<(i32, String)> = vec![(0, "Unchanged".into())];
                let rates = if self.display_info.supported_rates.is_empty() {
                    vec![60, 120]
                } else {
                    self.display_info.supported_rates.clone()
                };
                for r in rates {
                    opts.push((r, format!("{r} Hz")));
                }
                let menu: Vec<(&str, bool)> = opts.iter().map(|(v, l)| (l.as_str(), *v == cur)).collect();
                if let Some(i) = self.show_popup_choices(anchor, &menu) {
                    self.settings.active_profile_mut().mode_config_mut(self.editing_mode).target_refresh_rate_hz = opts[i].0;
                    self.settings.save();
                    self.toast = "Refresh rate saved.".into();
                }
            }
            HitId::OptHdr => {
                let cur = self.settings.active_profile().mode_config(self.editing_mode).hdr;
                let opts = [HdrOption::Unchanged, HdrOption::Enable, HdrOption::Disable];
                let menu: Vec<(&str, bool)> = opts.iter().map(|o| (o.label(), *o == cur)).collect();
                if let Some(i) = self.show_popup_choices(anchor, &menu) {
                    self.settings.active_profile_mut().mode_config_mut(self.editing_mode).hdr = opts[i];
                    self.settings.save();
                    self.toast = "HDR setting saved.".into();
                }
            }
            HitId::OptPlan => {
                let cur = self.settings.active_profile().mode_config(self.editing_mode).power_plan;
                let opts = [
                    PowerPlanOption::Unchanged,
                    PowerPlanOption::PowerSaver,
                    PowerPlanOption::Balanced,
                    PowerPlanOption::BestPerformance,
                ];
                let menu: Vec<(&str, bool)> = opts.iter().map(|o| (o.label(), *o == cur)).collect();
                if let Some(i) = self.show_popup_choices(anchor, &menu) {
                    self.settings.active_profile_mut().mode_config_mut(self.editing_mode).power_plan = opts[i];
                    self.settings.save();
                    self.toast = "Power plan saved.".into();
                }
            }
            HitId::OptBatterySaver => {
                let cur = self.settings.active_profile().mode_config(self.editing_mode).battery_saver;
                let opts = [
                    BatterySaverOption::Unchanged,
                    BatterySaverOption::EnableAlways,
                    BatterySaverOption::Default20,
                    BatterySaverOption::DisableAlways,
                ];
                let menu: Vec<(&str, bool)> = opts.iter().map(|o| (o.label(), *o == cur)).collect();
                if let Some(i) = self.show_popup_choices(anchor, &menu) {
                    self.settings.active_profile_mut().mode_config_mut(self.editing_mode).battery_saver = opts[i];
                    self.settings.save();
                    self.toast = "Battery Saver saved.".into();
                }
            }
            HitId::OptCpuBoost => {
                let cur = self.settings.active_profile().mode_config(self.editing_mode).cpu_boost;
                let opts = [CpuBoostOption::Unchanged, CpuBoostOption::Disable, CpuBoostOption::Enable];
                let menu: Vec<(&str, bool)> = opts.iter().map(|o| (o.label(), *o == cur)).collect();
                if let Some(i) = self.show_popup_choices(anchor, &menu) {
                    self.settings.active_profile_mut().mode_config_mut(self.editing_mode).cpu_boost = opts[i];
                    self.settings.save();
                    self.toast = "CPU Turbo Boost saved.".into();
                }
            }
            HitId::OptMaxCpu => {
                let cur = self.settings.active_profile().mode_config(self.editing_mode).max_cpu_state_percent;
                let opts = [
                    (0, "Unchanged"),
                    (50, "50% (ultra-quiet)"),
                    (60, "60%"),
                    (70, "70% (recommended for Eco / Video)"),
                    (80, "80%"),
                    (90, "90%"),
                    (100, "100% (Full CPU)"),
                ];
                let menu: Vec<(&str, bool)> = opts.iter().map(|(v, l)| (*l, *v == cur)).collect();
                if let Some(i) = self.show_popup_choices(anchor, &menu) {
                    self.settings.active_profile_mut().mode_config_mut(self.editing_mode).max_cpu_state_percent = opts[i].0;
                    self.settings.save();
                    self.toast = "Max CPU state saved.".into();
                }
            }
            HitId::OptTransparency => {
                let cur = self.settings.active_profile().mode_config(self.editing_mode).transparency;
                let opts = [
                    TransparencyOption::Unchanged,
                    TransparencyOption::Disable,
                    TransparencyOption::Restore,
                ];
                let menu: Vec<(&str, bool)> = opts.iter().map(|o| (o.label(), *o == cur)).collect();
                if let Some(i) = self.show_popup_choices(anchor, &menu) {
                    self.settings.active_profile_mut().mode_config_mut(self.editing_mode).transparency = opts[i];
                    self.settings.save();
                    self.toast = "Transparency saved.".into();
                }
            }
            HitId::OptBrightness => {
                let cur = self.settings.active_profile().mode_config(self.editing_mode).brightness_percent;
                let opts = [
                    (-1, "Unchanged (Ambient / Manual)"),
                    (20, "20%"),
                    (35, "35%"),
                    (50, "50%"),
                    (70, "70%"),
                    (85, "85%"),
                    (100, "100%"),
                ];
                let menu: Vec<(&str, bool)> = opts.iter().map(|(v, l)| (*l, *v == cur)).collect();
                if let Some(i) = self.show_popup_choices(anchor, &menu) {
                    self.settings.active_profile_mut().mode_config_mut(self.editing_mode).brightness_percent = opts[i].0;
                    self.settings.save();
                    self.toast = "Brightness saved.".into();
                }
            }

            HitId::OptAutoUnplug | HitId::OptAutoPlug => {
                let is_plug = hit == HitId::OptAutoPlug;
                let cur = if is_plug {
                    self.settings.active_profile().auto_on_plug
                } else {
                    self.settings.active_profile().auto_on_unplug
                };
                let opts = [
                    PowerModeId::None,
                    PowerModeId::Eco,
                    PowerModeId::Entertainment,
                    PowerModeId::Balanced60,
                    PowerModeId::Performance,
                ];
                let menu: Vec<(&str, bool)> = opts.iter().map(|o| (o.label(), *o == cur)).collect();
                if let Some(i) = self.show_popup_choices(anchor, &menu) {
                    if is_plug {
                        self.settings.active_profile_mut().auto_on_plug = opts[i];
                    } else {
                        self.settings.active_profile_mut().auto_on_unplug = opts[i];
                    }
                    self.settings.save();
                    self.evaluate_auto_rules("Rule", true);
                    self.toast = "Auto-rule saved.".into();
                }
            }
            HitId::TglMinToTray => {
                let p = self.settings.active_profile_mut();
                p.minimize_to_tray = !p.minimize_to_tray;
                self.settings.save();
                self.sync_tray_visibility();
                self.toast = "Tray behavior saved.".into();
            }
            HitId::TglCloseToTray => {
                let p = self.settings.active_profile_mut();
                p.close_to_tray = !p.close_to_tray;
                self.settings.save();
                self.sync_tray_visibility();
                self.toast = "Close behavior saved.".into();
            }
            HitId::TglAutostart => {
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
            HitId::ScanRun => {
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
                let (_ok, msg) = scanner::block_selected_with_backup(&self.scan_items);
                self.append_log(format!("[Block] {msg}"));
                self.toast = msg;
            }
            HitId::ScanRollback => {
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
        }
        unsafe {
            InvalidateRect(self.hwnd, null(), 0);
        }
    }

    fn resize_for_log(&self) {
        let base_h = if self.log_open { 565 } else { 475 };
        let w = self.s(540);
        let h = self.s(base_h);
        unsafe {
            SetWindowPos(
                self.hwnd,
                null_mut(),
                0,
                0,
                w,
                h,
                SWP_NOZORDER | SWP_NOACTIVATE | 0x0002, // SWP_NOMOVE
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

            let pad = self.s(18);
            let mut y = self.s(14);

            // Header
            let prof_name = self.settings.active_profile().name.clone();
            let title = format!("PowerOpt  ·  {prof_name}");
            draw_text(mem_dc, self.font_title, COL_TEXT, pad, y, w - pad * 2 - self.s(40), self.s(22), &title, DT_LEFT);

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
            draw_text(
                mem_dc,
                self.font_small,
                COL_MUTED,
                pad,
                y + self.s(22),
                w - pad * 2 - self.s(44),
                self.s(18),
                &meta_parts.join("  ·  "),
                DT_LEFT,
            );

            // Gear / Back button
            let gear_rc = RECT {
                left: w - pad - self.s(if self.settings_open { 64 } else { 32 }),
                top: y + self.s(4),
                right: w - pad,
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

            if !self.settings_open {
                self.paint_main_view(mem_dc, pad, y, w - pad * 2);
            } else {
                self.paint_settings_view(mem_dc, pad, y, w - pad * 2);
            }

            // Footer
            let log_h = if self.log_open { self.s(86) } else { 0 };
            let footer_y = h - self.s(28) - log_h;
            draw_text(mem_dc, self.font_small, COL_MUTED, pad, footer_y, w - pad * 2 - self.s(70), self.s(20), &self.toast, DT_LEFT);

            let log_btn = RECT {
                left: w - pad - self.s(64),
                top: footer_y,
                right: w - pad,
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
                    left: pad,
                    top: footer_y + self.s(24),
                    right: w - pad,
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
            let row_h = self.s(if mode == PowerModeId::None { 50 } else { 56 });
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

            draw_text(hdc, self.font_bold, COL_TEXT, r.left + self.s(15), r.top + self.s(9), w - self.s(75), self.s(18), title, DT_LEFT);
            draw_text(hdc, self.font_small, COL_MUTED, r.left + self.s(15), r.top + self.s(29), w - self.s(75), self.s(16), &sub, DT_LEFT);

            if active {
                draw_text(hdc, self.font_small, COL_TEXT, r.right - self.s(62), r.top, self.s(48), row_h, "Active", DT_RIGHT);
            }

            self.hits.push(HitRect { rect: r, id: hit_id });
            y += row_h + self.s(8);
        }
    }

    fn paint_settings_view(&mut self, hdc: *mut core::ffi::c_void, x: i32, mut y: i32, w: i32) {
        // Sub-tabs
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

        match self.settings_tab {
            SettingsTab::Profiles => self.paint_profiles_tab(hdc, x, y, w),
            SettingsTab::Behavior => self.paint_behavior_tab(hdc, x, y, w),
            SettingsTab::Scan => self.paint_scan_tab(hdc, x, y, w),
        }
    }

    fn paint_profiles_tab(&mut self, hdc: *mut core::ffi::c_void, x: i32, mut y: i32, w: i32) {
        // Profile picker row
        let picker_rc = RECT { left: x, top: y, right: x + w, bottom: y + self.s(28) };
        let prof_name = self.settings.active_profile().name.clone();
        self.draw_selector_row(hdc, picker_rc, "Active Profile", &prof_name, HitId::PickProfile);
        y += self.s(34);

        // Action buttons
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

        // Mode editor selector pills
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
            y += self.s(28);
        }
    }

    fn paint_behavior_tab(&mut self, hdc: *mut core::ffi::c_void, x: i32, mut y: i32, w: i32) {
        let p = self.settings.active_profile().clone();

        let r1 = RECT { left: x, top: y, right: x + w, bottom: y + self.s(32) };
        self.draw_selector_row(hdc, r1, "On Unplug (Battery / DC)", p.auto_on_unplug.label(), HitId::OptAutoUnplug);
        y += self.s(38);

        let r2 = RECT { left: x, top: y, right: x + w, bottom: y + self.s(32) };
        self.draw_selector_row(hdc, r2, "On Plug-In (AC Power)", p.auto_on_plug.label(), HitId::OptAutoPlug);
        y += self.s(44);

        let toggles = [
            ("Minimize to System Tray", "Hides window from taskbar when minimized", p.minimize_to_tray, HitId::TglMinToTray),
            ("Close (X) to System Tray", "Keep running in tray (use Tray -> Exit to quit)", p.close_to_tray, HitId::TglCloseToTray),
            ("Start with Windows", "Launches silently minimized in tray at login", power::autostart_is_enabled(), HitId::TglAutostart),
        ];

        for (title, sub, on, hid) in toggles {
            let r = RECT { left: x, top: y, right: x + w, bottom: y + self.s(44) };
            let bg = if self.hover == Some(hid) { COL_ROW_HOVER } else { COL_ROW };
            draw_round_box(hdc, r, bg, COL_BORDER, self.s(5));
            draw_text(hdc, self.font_regular, COL_TEXT, r.left + self.s(12), r.top + self.s(6), w - self.s(70), self.s(16), title, DT_LEFT);
            draw_text(hdc, self.font_small, COL_MUTED, r.left + self.s(12), r.top + self.s(23), w - self.s(70), self.s(15), sub, DT_LEFT);

            let tw = self.s(36);
            let th = self.s(18);
            let tr = RECT {
                left: r.right - self.s(12) - tw,
                top: r.top + (self.s(44) - th) / 2,
                right: r.right - self.s(12),
                bottom: r.top + (self.s(44) + th) / 2,
            };
            draw_round_box(hdc, tr, if on { COL_ACCENT } else { COL_TOGGLE_OFF }, if on { COL_ACCENT } else { COL_BORDER_ACT }, th);
            let knob_sz = self.s(12);
            let kx = if on { tr.right - knob_sz - self.s(3) } else { tr.left + self.s(3) };
            let ky = tr.top + (th - knob_sz) / 2;
            let kr = RECT { left: kx, top: ky, right: kx + knob_sz, bottom: ky + knob_sz };
            draw_round_box(hdc, kr, if on { COL_BG } else { COL_MUTED }, if on { COL_BG } else { COL_MUTED }, knob_sz);

            self.hits.push(HitRect { rect: r, id: hid });
            y += self.s(50);
        }
    }

    fn paint_scan_tab(&mut self, hdc: *mut core::ffi::c_void, x: i32, mut y: i32, w: i32) {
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

        let list_rc = RECT { left: x, top: y, right: x + w, bottom: y + self.s(250) };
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
        let hovered = self.hover == Some(id);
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
            windows_sys::Win32::Graphics::Gdi::DT_CENTER,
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
            align | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
        );
        SelectObject(hdc, old_font);
        let _ = GetStockObject(NULL_PEN);
    }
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
        return 0;
    }

    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut AppState;
    if ptr.is_null() {
        return DefWindowProcW(hwnd, msg, wparam, lparam);
    }
    let state = &mut *ptr;

    match msg {
        WM_ERASEBKGND => 1,
        WM_PAINT => {
            state.paint();
            0
        }
        WM_DPICHANGED => {
            state.dpi = ((wparam as u32) & 0xFFFF).max(96);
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
        WM_MOUSEMOVE => {
            let x = (lparam as i32 & 0xFFFF) as i16 as i32;
            let y = ((lparam as i32 >> 16) & 0xFFFF) as i16 as i32;
            let found = state
                .hits
                .iter()
                .find(|h| x >= h.rect.left && x <= h.rect.right && y >= h.rect.top && y <= h.rect.bottom)
                .map(|h| h.id);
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
            let hit = state
                .hits
                .iter()
                .find(|h| x >= h.rect.left && x <= h.rect.right && y >= h.rect.top && y <= h.rect.bottom)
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
            }
            1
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

        // Initial centered size (scaled automatically on WM_CREATE / WM_DPICHANGED)
        let init_w = 540;
        let init_h = 475;
        let sx = GetSystemMetrics(SM_CXSCREEN);
        let sy = GetSystemMetrics(SM_CYSCREEN);
        let px = if sx > init_w { (sx - init_w) / 2 } else { CW_USEDEFAULT };
        let py = if sy > init_h { (sy - init_h) / 2 } else { CW_USEDEFAULT };

        let hwnd = CreateWindowExW(
            0,
            class_name.as_ptr(),
            title.as_ptr(),
            WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX | WS_CLIPCHILDREN,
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

        // Apply exact DPI-scaled window size centered on screen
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
