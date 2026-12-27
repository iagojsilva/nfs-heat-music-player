#[cfg(target_os = "macos")]
use objc::runtime::Object;
#[cfg(target_os = "macos")]
use objc::{class, msg_send, sel, sel_impl};

#[cfg(target_os = "macos")]
pub fn setup(window: &tauri::WebviewWindow) {
    unsafe {
        let ns_window = window.ns_window().unwrap() as *mut Object;

        // Make our app an accessory — activating it won't deactivate fullscreen games
        let ns_app: *mut Object = msg_send![class!(NSApplication), sharedApplication];
        let _: () = msg_send![ns_app, setActivationPolicy: 1_i64]; // NSApplicationActivationPolicyAccessory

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
        let ns_app: *mut Object = msg_send![class!(NSApplication), sharedApplication];
        // Activate our accessory app (won't deactivate the game)
        let _: () = msg_send![ns_app, activateIgnoringOtherApps: true];
        // Show and accept keyboard input
        let _: () = msg_send![ns_window, makeKeyAndOrderFront: 0_usize];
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

        // No other app is active — activate the most recently active one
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
pub fn return_focus() {}
