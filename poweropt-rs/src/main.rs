#![windows_subsystem = "windows"]

mod battery;
mod charge;
mod display;
mod hdr;
mod models;
mod power;
mod scanner;
mod tray;
mod ui;

use windows_sys::Win32::UI::HiDpi::{
    SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
};

fn main() {
    unsafe {
        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    }

    let start_minimized = std::env::args().any(|a| a.eq_ignore_ascii_case("--minimized"));
    ui::run(start_minimized);
}
