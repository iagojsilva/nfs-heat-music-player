#[cfg(target_os = "macos")]
use objc::declare::ClassDecl;
#[cfg(target_os = "macos")]
use objc::runtime::{Class, Object, Sel, BOOL, NO, YES};
#[cfg(target_os = "macos")]
use objc::{class, msg_send, sel, sel_impl};
#[cfg(target_os = "macos")]
use std::sync::atomic::{AtomicBool, Ordering};

// CrossOver minimizes the game as soon as any other window takes keyboard focus
#[cfg(target_os = "macos")]
static CAN_TAKE_FOCUS: AtomicBool = AtomicBool::new(false);

#[cfg(target_os = "macos")]
extern "C" {
    fn object_setClass(obj: *mut Object, cls: *const Class) -> *const Class;
}

#[cfg(target_os = "macos")]
extern "C" fn can_become_key(_this: &Object, _cmd: Sel) -> BOOL {
    if CAN_TAKE_FOCUS.load(Ordering::Relaxed) {
        YES
    } else {
        NO
    }
}

// A borderless NSPanel refuses keyboard focus unless canBecomeKeyWindow is overridden.
// Must not add ivars: the class is swapped onto an already allocated window.
#[cfg(target_os = "macos")]
fn key_panel_class() -> &'static Class {
    let mut decl = ClassDecl::new("NfsKeyPanel", class!(NSPanel)).unwrap();
    unsafe {
        decl.add_method(
            sel!(canBecomeKeyWindow),
            can_become_key as extern "C" fn(&Object, Sel) -> BOOL,
        );
    }
    decl.register()
}

#[cfg(target_os = "macos")]
pub fn setup(window: &tauri::WebviewWindow) {
    unsafe {
        let ns_window = window.ns_window().unwrap() as *mut Object;

        // Convert to NSPanel so it can receive focus without activating our app
        object_setClass(ns_window, key_panel_class());

        // Nonactivating panel: clicks and keyboard don't activate the app
        let style: u64 = msg_send![ns_window, styleMask];
        let _: () = msg_send![ns_window, setStyleMask: style | (1u64 << 7)]; // NSNonactivatingPanelMask
        let _: () = msg_send![ns_window, setBecomesKeyOnlyIfNeeded: false];

        // AppKit ignores the nonactivating flag for clicks when it is set after creation
        let prevents_activation = sel!(_setPreventsActivation:);
        let responds: BOOL = msg_send![ns_window, respondsToSelector: prevents_activation];
        if responds == YES {
            let _: () = msg_send![ns_window, _setPreventsActivation: YES];
        }

        // Float above game windows (CrossOver games use levels above NSFloatingWindowLevel)
        let _: () = msg_send![ns_window, setLevel: 500_i64]; // kCGOverlayWindowLevel

        // Appear in fullscreen spaces alongside the game
        let behavior: u64 = (1 << 0) // canJoinAllSpaces
            | (1 << 8); // fullScreenAuxiliary
        let _: () = msg_send![ns_window, setCollectionBehavior: behavior];

        // Don't hide when our app deactivates (the game takes focus)
        let _: () = msg_send![ns_window, setHidesOnDeactivate: false];

        // Transparent background so the clipped panel shape shows
        let clear: *mut Object = msg_send![class!(NSColor), clearColor];
        let _: () = msg_send![ns_window, setBackgroundColor: clear];

        // Allow the webview background to be transparent
        let content_view: *mut Object = msg_send![ns_window, contentView];
        let _: () = msg_send![content_view, setWantsLayer: true];

        // Make the WKWebView transparent (only on subviews that support it)
        let subviews: *mut Object = msg_send![content_view, subviews];
        let count: usize = msg_send![subviews, count];
        let sel = sel!(setDrawsBackground:);
        for i in 0..count {
            let subview: *mut Object = msg_send![subviews, objectAtIndex: i];
            let responds: bool = msg_send![subview, respondsToSelector: sel];
            if responds {
                let _: () = msg_send![subview, setDrawsBackground: false];
            }
        }
    }
}

#[cfg(target_os = "macos")]
pub fn show_over_game(window: &tauri::WebviewWindow) {
    unsafe {
        let ns_window = window.ns_window().unwrap() as *mut Object;
        let _: () = msg_send![ns_window, orderFrontRegardless];
        if CAN_TAKE_FOCUS.load(Ordering::Relaxed) {
            let _: () = msg_send![ns_window, makeKeyWindow];
        }
    }
    // Key events must reach the webview, not just the window
    window
        .with_webview(|webview| unsafe {
            let view = webview.inner() as *mut Object;
            let ns_window: *mut Object = msg_send![view, window];
            let _: BOOL = msg_send![ns_window, makeFirstResponder: view];
        })
        .ok();
}

#[cfg(target_os = "macos")]
pub fn allow_keyboard_focus(allow: bool) {
    CAN_TAKE_FOCUS.store(allow, Ordering::Relaxed);
}

#[cfg(target_os = "macos")]
pub fn is_game_in_front() -> bool {
    unsafe {
        let workspace: *mut Object = msg_send![class!(NSWorkspace), sharedWorkspace];
        let front: *mut Object = msg_send![workspace, frontmostApplication];
        if front.is_null() {
            return false;
        }
        let name: *mut Object = msg_send![front, localizedName];
        if name.is_null() {
            return false;
        }
        let utf8: *const std::ffi::c_char = msg_send![name, UTF8String];
        std::ffi::CStr::from_ptr(utf8)
            .to_string_lossy()
            .contains(&crate::game::process_name())
    }
}

#[cfg(target_os = "macos")]
pub fn return_focus() {
    unsafe {
        let workspace: *mut Object = msg_send![class!(NSWorkspace), sharedWorkspace];
        let apps: *mut Object = msg_send![workspace, runningApplications];
        let count: usize = msg_send![apps, count];

        let own_pid: i32 = std::process::id() as i32;

        for i in 0..count {
            let running_app: *mut Object = msg_send![apps, objectAtIndex: i];
            let pid: i32 = msg_send![running_app, processIdentifier];
            if pid == own_pid {
                continue;
            }
            let active: bool = msg_send![running_app, isActive];
            if active {
                return;
            }
        }

        let front: *mut Object = msg_send![workspace, frontmostApplication];
        if !front.is_null() {
            let front_pid: i32 = msg_send![front, processIdentifier];
            if front_pid != own_pid {
                let _: bool = msg_send![front, activateWithOptions: 0_u64];
            }
        }
    }
}

#[cfg(not(target_os = "macos"))]
pub fn setup(_window: &tauri::WebviewWindow) {}

#[cfg(not(target_os = "macos"))]
pub fn show_over_game(_window: &tauri::WebviewWindow) {}

#[cfg(not(target_os = "macos"))]
pub fn allow_keyboard_focus(_allow: bool) {}

#[cfg(not(target_os = "macos"))]
pub fn is_game_in_front() -> bool {
    false
}

#[cfg(not(target_os = "macos"))]
pub fn return_focus() {}
