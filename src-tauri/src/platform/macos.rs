use std::ffi::{CString, c_char, c_void};

type CFTypeRef = *const c_void;
type CFStringRef = *const c_void;
type IOPMAssertionID = u32;

#[repr(C)]
struct Opaque {
    _private: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
struct CGPoint {
    x: f64,
    y: f64,
}

const UTF8: u32 = 0x0800_0100;
const ASSERTION_LEVEL_ON: u32 = 255;
const USER_ACTIVE_LOCAL: u32 = 0;
const EVENT_SOURCE_HID_SYSTEM: i32 = 1;
const ANY_INPUT_EVENT: u32 = !0;
const EVENT_MOUSE_MOVED: u32 = 5;
const HID_EVENT_TAP: u32 = 0;

#[link(name = "CoreFoundation", kind = "framework")]
unsafe extern "C" {
    fn CFStringCreateWithCString(alloc: CFTypeRef, s: *const c_char, encoding: u32) -> CFStringRef;
    fn CFRelease(cf: CFTypeRef);
    fn CFEqual(a: CFTypeRef, b: CFTypeRef) -> u8;
    fn CFPreferencesCopyAppValue(key: CFStringRef, app: CFStringRef) -> CFTypeRef;
    fn CFDictionaryCreate(
        alloc: CFTypeRef,
        keys: *const CFTypeRef,
        values: *const CFTypeRef,
        count: isize,
        key_callbacks: *const Opaque,
        value_callbacks: *const Opaque,
    ) -> CFTypeRef;
    static kCFTypeDictionaryKeyCallBacks: Opaque;
    static kCFTypeDictionaryValueCallBacks: Opaque;
    static kCFBooleanTrue: CFTypeRef;
    static kCFPreferencesAnyApplication: CFStringRef;
}

#[link(name = "IOKit", kind = "framework")]
unsafe extern "C" {
    fn IOPMAssertionCreateWithName(
        kind: CFStringRef,
        level: u32,
        name: CFStringRef,
        id: *mut IOPMAssertionID,
    ) -> i32;
    fn IOPMAssertionDeclareUserActivity(name: CFStringRef, user_type: u32, id: *mut IOPMAssertionID) -> i32;
    fn IOPMAssertionRelease(id: IOPMAssertionID) -> i32;
}

#[link(name = "CoreGraphics", kind = "framework")]
unsafe extern "C" {
    fn CGEventSourceSecondsSinceLastEventType(source: i32, event_type: u32) -> f64;
    fn CGEventCreate(source: CFTypeRef) -> CFTypeRef;
    fn CGEventGetLocation(event: CFTypeRef) -> CGPoint;
    fn CGEventCreateMouseEvent(source: CFTypeRef, kind: u32, at: CGPoint, button: u32) -> CFTypeRef;
    fn CGEventPost(tap: u32, event: CFTypeRef);
}

#[link(name = "ApplicationServices", kind = "framework")]
unsafe extern "C" {
    fn AXIsProcessTrusted() -> u8;
    fn AXIsProcessTrustedWithOptions(options: CFTypeRef) -> u8;
    static kAXTrustedCheckOptionPrompt: CFStringRef;
}

/// Owned CFString released on drop.
struct CfString(CFStringRef);

impl CfString {
    fn new(s: &str) -> Self {
        let c = CString::new(s).unwrap();
        Self(unsafe { CFStringCreateWithCString(std::ptr::null(), c.as_ptr(), UTF8) })
    }
}

impl Drop for CfString {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe { CFRelease(self.0) };
        }
    }
}

const ASSERTION_NAME: &str = "Awake is keeping this Mac awake";

pub fn idle_secs() -> f64 {
    unsafe { CGEventSourceSecondsSinceLastEventType(EVENT_SOURCE_HID_SYSTEM, ANY_INPUT_EVENT) }
}

/// Declares user activity (resets the idle timer without any permission) and,
/// when Accessibility is granted, also posts a zero-distance mouse move so apps
/// that read the HID event stream see fresh input.
pub fn nudge() {
    let name = CfString::new(ASSERTION_NAME);
    let mut id: IOPMAssertionID = 0;
    unsafe {
        if IOPMAssertionDeclareUserActivity(name.0, USER_ACTIVE_LOCAL, &mut id) == 0 {
            IOPMAssertionRelease(id);
        }
    }
    if unsafe { AXIsProcessTrusted() } != 0 {
        unsafe {
            let probe = CGEventCreate(std::ptr::null());
            if probe.is_null() {
                return;
            }
            let at = CGEventGetLocation(probe);
            CFRelease(probe);
            let event = CGEventCreateMouseEvent(std::ptr::null(), EVENT_MOUSE_MOVED, at, 0);
            if !event.is_null() {
                CGEventPost(HID_EVENT_TAP, event);
                CFRelease(event);
            }
        }
    }
}

pub fn dark_tray() -> bool {
    let key = CfString::new("AppleInterfaceStyle");
    let dark = CfString::new("Dark");
    unsafe {
        let value = CFPreferencesCopyAppValue(key.0, kCFPreferencesAnyApplication);
        if value.is_null() {
            return false;
        }
        let is_dark = CFEqual(value, dark.0) != 0;
        CFRelease(value);
        is_dark
    }
}

pub fn accessibility_trusted() -> Option<bool> {
    Some(unsafe { AXIsProcessTrusted() } != 0)
}

/// Shows the system prompt that adds Awake to the Accessibility list.
pub fn request_accessibility() {
    unsafe {
        let keys = [kAXTrustedCheckOptionPrompt];
        let values = [kCFBooleanTrue];
        let options = CFDictionaryCreate(
            std::ptr::null(),
            keys.as_ptr(),
            values.as_ptr(),
            1,
            &raw const kCFTypeDictionaryKeyCallBacks,
            &raw const kCFTypeDictionaryValueCallBacks,
        );
        AXIsProcessTrustedWithOptions(options);
        if !options.is_null() {
            CFRelease(options);
        }
    }
}

#[derive(Default)]
pub struct PowerGuard {
    id: Option<IOPMAssertionID>,
}

impl PowerGuard {
    pub fn set(&mut self, active: bool) {
        match (active, self.id) {
            (true, None) => {
                let kind = CfString::new("PreventUserIdleDisplaySleep");
                let name = CfString::new(ASSERTION_NAME);
                let mut id: IOPMAssertionID = 0;
                if unsafe { IOPMAssertionCreateWithName(kind.0, ASSERTION_LEVEL_ON, name.0, &mut id) } == 0 {
                    self.id = Some(id);
                }
            }
            (false, Some(id)) => {
                unsafe { IOPMAssertionRelease(id) };
                self.id = None;
            }
            _ => {}
        }
    }
}

impl Drop for PowerGuard {
    fn drop(&mut self) {
        self.set(false);
    }
}
