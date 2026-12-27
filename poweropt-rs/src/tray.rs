use crate::models::PowerModeId;
use crate::power::to_wide;
use std::mem::size_of;
use std::ptr::null_mut;
use windows_sys::Win32::Foundation::{HWND, POINT};
use windows_sys::Win32::UI::Shell::{
    ExtractIconExW, Shell_NotifyIconW, NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE,
    NIM_MODIFY, NOTIFYICONDATAW,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreatePopupMenu, DestroyIcon, DestroyMenu, GetCursorPos, SetForegroundWindow,
    TrackPopupMenuEx, HICON, MF_CHECKED, MF_SEPARATOR, MF_STRING, TPM_RETURNCMD, TPM_RIGHTBUTTON,
    WM_LBUTTONDBLCLK, WM_LBUTTONUP, WM_RBUTTONUP,
};

pub const WM_TRAYICON: u32 = 0x8001;

pub enum TrayAction {
    Mode(PowerModeId),
    Open,
    Exit,
}

const CMD_ECO: usize = 1;
const CMD_ENT: usize = 2;
const CMD_BAL: usize = 3;
const CMD_PERF: usize = 4;
const CMD_OFF: usize = 5;
const CMD_OPEN: usize = 6;
const CMD_EXIT: usize = 7;

pub struct NativeTrayIcon {
    hwnd: HWND,
    hicon: HICON,
    added: bool,
    active_mode: PowerModeId,
}

impl NativeTrayIcon {
    pub fn new(hwnd: HWND, active_mode: PowerModeId) -> Self {
        let mut hicon: HICON = null_mut();
        if let Ok(exe) = std::env::current_exe() {
            let wexe = to_wide(&exe.to_string_lossy());
            let mut small: HICON = null_mut();
            let count = unsafe { ExtractIconExW(wexe.as_ptr(), 0, null_mut(), &mut small, 1) };
            if count > 0 && !small.is_null() {
                hicon = small;
            }
        }
        let mut s = Self {
            hwnd,
            hicon,
            added: false,
            active_mode,
        };
        s.add_or_update(NIM_ADD);
        s
    }

    pub fn update_mode(&mut self, mode: PowerModeId) {
        self.active_mode = mode;
        if self.added {
            self.add_or_update(NIM_MODIFY);
        }
    }

    fn add_or_update(&mut self, msg: u32) {
        let mut data: NOTIFYICONDATAW = unsafe { std::mem::zeroed() };
        data.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
        data.hWnd = self.hwnd;
        data.uID = 1;
        data.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
        data.uCallbackMessage = WM_TRAYICON;
        data.hIcon = self.hicon;

        let tip = match self.active_mode {
            PowerModeId::Eco => "PowerOpt · Eco Mode",
            PowerModeId::Entertainment => "PowerOpt · Entertainment (HDR)",
            PowerModeId::Balanced60 => "PowerOpt · Balanced",
            PowerModeId::Performance => "PowerOpt · Performance",
            PowerModeId::None => "PowerOpt · Windows Default",
        };
        for (dst, src) in data.szTip.iter_mut().zip(tip.encode_utf16()) {
            *dst = src;
        }

        let ok = unsafe { Shell_NotifyIconW(msg, &data) } != 0;
        if ok && msg == NIM_ADD {
            self.added = true;
        }
    }

    pub fn handle_message(&self, lparam: isize) -> Option<TrayAction> {
        let msg = (lparam as u32) & 0xFFFF;
        if msg == WM_LBUTTONUP || msg == WM_LBUTTONDBLCLK {
            return Some(TrayAction::Open);
        }
        if msg == WM_RBUTTONUP {
            return self.show_context_menu();
        }
        None
    }

    fn show_context_menu(&self) -> Option<TrayAction> {
        unsafe {
            let hmenu = CreatePopupMenu();
            if hmenu.is_null() {
                return None;
            }
            let add_item = |id: usize, text: &str, checked: bool| {
                let w = to_wide(text);
                let flags = MF_STRING | if checked { MF_CHECKED } else { 0 };
                AppendMenuW(hmenu, flags, id, w.as_ptr());
            };

            add_item(CMD_ECO, "Eco Mode", self.active_mode == PowerModeId::Eco);
            add_item(
                CMD_ENT,
                "Entertainment (HDR)",
                self.active_mode == PowerModeId::Entertainment,
            );
            add_item(
                CMD_BAL,
                "Balanced",
                self.active_mode == PowerModeId::Balanced60,
            );
            add_item(
                CMD_PERF,
                "Performance",
                self.active_mode == PowerModeId::Performance,
            );
            add_item(
                CMD_OFF,
                "Off (Windows Default)",
                self.active_mode == PowerModeId::None,
            );
            AppendMenuW(hmenu, MF_SEPARATOR, 0, null_mut());
            add_item(CMD_OPEN, "Open", false);
            add_item(CMD_EXIT, "Exit", false);

            let mut pt: POINT = std::mem::zeroed();
            GetCursorPos(&mut pt);
            SetForegroundWindow(self.hwnd);
            let cmd = TrackPopupMenuEx(
                hmenu,
                TPM_RETURNCMD | TPM_RIGHTBUTTON,
                pt.x,
                pt.y,
                self.hwnd,
                null_mut(),
            ) as usize;
            DestroyMenu(hmenu);

            match cmd {
                CMD_ECO => Some(TrayAction::Mode(PowerModeId::Eco)),
                CMD_ENT => Some(TrayAction::Mode(PowerModeId::Entertainment)),
                CMD_BAL => Some(TrayAction::Mode(PowerModeId::Balanced60)),
                CMD_PERF => Some(TrayAction::Mode(PowerModeId::Performance)),
                CMD_OFF => Some(TrayAction::Mode(PowerModeId::None)),
                CMD_OPEN => Some(TrayAction::Open),
                CMD_EXIT => Some(TrayAction::Exit),
                _ => None,
            }
        }
    }
}

impl Drop for NativeTrayIcon {
    fn drop(&mut self) {
        if self.added {
            let mut data: NOTIFYICONDATAW = unsafe { std::mem::zeroed() };
            data.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
            data.hWnd = self.hwnd;
            data.uID = 1;
            unsafe {
                Shell_NotifyIconW(NIM_DELETE, &data);
            }
            self.added = false;
        }
        if !self.hicon.is_null() {
            unsafe {
                DestroyIcon(self.hicon);
            }
            self.hicon = null_mut();
        }
    }
}
