use std::{ffi::c_void, mem::size_of};
use windows::{
    Win32::{
        System::{
            Power::{ES_CONTINUOUS, ES_DISPLAY_REQUIRED, ES_SYSTEM_REQUIRED, SetThreadExecutionState},
            Registry::{HKEY_CURRENT_USER, RRF_RT_REG_DWORD, RegGetValueW},
            SystemInformation::GetTickCount,
        },
        UI::Input::KeyboardAndMouse::{
            GetLastInputInfo, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBD_EVENT_FLAGS, KEYBDINPUT,
            KEYEVENTF_KEYUP, LASTINPUTINFO, SendInput, VK_F15,
        },
    },
    core::w,
};

/// Seconds since the last keyboard/mouse input, injected input included.
pub fn idle_secs() -> f64 {
    let mut info = LASTINPUTINFO { cbSize: size_of::<LASTINPUTINFO>() as u32, dwTime: 0 };
    if unsafe { GetLastInputInfo(&mut info) }.as_bool() {
        unsafe { GetTickCount() }.wrapping_sub(info.dwTime) as f64 / 1000.0
    } else {
        0.0
    }
}

/// Taps F15, which no physical keyboard has and no app binds, to reset the
/// system idle timer (what Teams and the lock-screen policy watch).
pub fn nudge() {
    let key = |flags: KEYBD_EVENT_FLAGS| INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT { wVk: VK_F15, wScan: 0, dwFlags: flags, time: 0, dwExtraInfo: 0 },
        },
    };
    let inputs = [key(KEYBD_EVENT_FLAGS(0)), key(KEYEVENTF_KEYUP)];
    unsafe { SendInput(&inputs, size_of::<INPUT>() as i32) };
}

/// Whether the taskbar uses the dark theme (Windows "default mode").
pub fn dark_tray() -> bool {
    let mut value: u32 = 0;
    let mut size = size_of::<u32>() as u32;
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            w!("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize"),
            w!("SystemUsesLightTheme"),
            RRF_RT_REG_DWORD,
            None,
            Some(&mut value as *mut u32 as *mut c_void),
            Some(&mut size),
        )
    };
    !(status.is_ok() && value == 1)
}

pub fn accessibility_trusted() -> Option<bool> {
    None
}

pub fn request_accessibility() {}

/// Must live on a single long-running thread: the execution state is per-thread.
#[derive(Default)]
pub struct PowerGuard {
    active: bool,
}

impl PowerGuard {
    pub fn set(&mut self, active: bool) {
        if active == self.active {
            return;
        }
        let flags = if active {
            ES_CONTINUOUS | ES_SYSTEM_REQUIRED | ES_DISPLAY_REQUIRED
        } else {
            ES_CONTINUOUS
        };
        unsafe { SetThreadExecutionState(flags) };
        self.active = active;
    }
}
