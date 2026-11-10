//! OS integration. Each platform exposes the same free functions plus a
//! `PowerGuard` that holds the "don't sleep" assertion while active.

#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "macos")]
pub use macos::*;

#[cfg(windows)]
mod windows;
#[cfg(windows)]
pub use self::windows::*;

#[cfg(not(any(windows, target_os = "macos")))]
mod fallback {
    pub fn idle_secs() -> f64 {
        0.0
    }
    pub fn nudge() {}
    pub fn dark_tray() -> bool {
        true
    }
    pub fn accessibility_trusted() -> Option<bool> {
        None
    }
    pub fn request_accessibility() {}
    #[derive(Default)]
    pub struct PowerGuard;
    impl PowerGuard {
        pub fn set(&mut self, _active: bool) {}
    }
}
#[cfg(not(any(windows, target_os = "macos")))]
pub use fallback::*;

#[cfg(test)]
mod tests {
    /// Touches the real input system; run with `cargo test -- --ignored` and hands off the keyboard.
    #[test]
    #[ignore]
    fn nudge_resets_system_idle() {
        std::thread::sleep(std::time::Duration::from_secs(3));
        let before = super::idle_secs();
        super::nudge();
        std::thread::sleep(std::time::Duration::from_millis(200));
        let after = super::idle_secs();
        println!("idle before={before:.2}s after={after:.2}s");
        assert!(before >= 2.5, "touch nothing while the test runs");
        assert!(after < 1.0);
    }
}
