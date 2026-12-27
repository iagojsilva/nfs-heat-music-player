#[cfg(target_os = "macos")]
mod macos {
    use std::ffi::c_void;
    use std::ptr;
    use tauri::Manager;

    type CGEventTapProxy = *const c_void;
    type CGEventRef = *const c_void;
    type CGEventType = u32;
    type CGEventMask = u64;
    type CFMachPortRef = *const c_void;
    type CFRunLoopSourceRef = *const c_void;
    type CFRunLoopRef = *const c_void;
    type CFAllocatorRef = *const c_void;
    type CFIndex = isize;

    const K_CG_EVENT_KEY_DOWN: CGEventType = 10;
    const K_CG_HEAD_INSERT_EVENT_TAP: u32 = 0;
    const K_CG_SESSION_EVENT_TAP: u32 = 1;
    const K_CG_EVENT_TAP_OPTION_LISTEN_ONLY: u32 = 1;
    const K_CF_ALLOCATOR_DEFAULT: CFAllocatorRef = ptr::null();
    const NUMPAD_2_KEYCODE: i64 = 84;

    type CGEventTapCallBack =
        unsafe extern "C" fn(CGEventTapProxy, CGEventType, CGEventRef, *mut c_void) -> CGEventRef;

    extern "C" {
        fn CGEventTapCreate(
            tap: u32,
            place: u32,
            options: u32,
            events_of_interest: CGEventMask,
            callback: CGEventTapCallBack,
            user_info: *mut c_void,
        ) -> CFMachPortRef;

        fn CFMachPortCreateRunLoopSource(
            allocator: CFAllocatorRef,
            port: CFMachPortRef,
            order: CFIndex,
        ) -> CFRunLoopSourceRef;

        fn CFRunLoopGetCurrent() -> CFRunLoopRef;

        fn CFRunLoopAddSource(rl: CFRunLoopRef, source: CFRunLoopSourceRef, mode: *const c_void);

        fn CGEventTapEnable(tap: CFMachPortRef, enable: bool);

        fn CGEventGetIntegerValueField(event: CGEventRef, field: u32) -> i64;

        fn CFRunLoopRun();
    }

    extern "C" {
        static kCFRunLoopCommonModes: *const c_void;
    }

    static APP_HANDLE: std::sync::OnceLock<tauri::AppHandle> = std::sync::OnceLock::new();

    unsafe extern "C" fn tap_callback(
        _proxy: CGEventTapProxy,
        event_type: CGEventType,
        event: CGEventRef,
        _user_info: *mut c_void,
    ) -> CGEventRef {
        if event_type == K_CG_EVENT_KEY_DOWN {
            let keycode = unsafe { CGEventGetIntegerValueField(event, 9) };
            if keycode == NUMPAD_2_KEYCODE && crate::game::is_running() {
                if let Some(handle) = APP_HANDLE.get() {
                    let player = handle.state::<crate::playback::Player>();
                    let state = player.state();
                    if state.is_playing {
                        if let Some(idx) = state.current_index {
                            player.skip_to(idx + 1);
                        }
                    }
                }
            }
        }
        event
    }

    pub fn start_listener(app: &tauri::AppHandle) {
        APP_HANDLE.set(app.clone()).ok();

        std::thread::spawn(|| unsafe {
            let mask: CGEventMask = 1 << K_CG_EVENT_KEY_DOWN;
            let tap = CGEventTapCreate(
                K_CG_SESSION_EVENT_TAP,
                K_CG_HEAD_INSERT_EVENT_TAP,
                K_CG_EVENT_TAP_OPTION_LISTEN_ONLY,
                mask,
                tap_callback,
                ptr::null_mut(),
            );

            if tap.is_null() {
                return;
            }

            let source = CFMachPortCreateRunLoopSource(K_CF_ALLOCATOR_DEFAULT, tap, 0);
            let run_loop = CFRunLoopGetCurrent();
            CFRunLoopAddSource(run_loop, source, kCFRunLoopCommonModes);
            CGEventTapEnable(tap, true);
            CFRunLoopRun();
        });
    }
}

#[cfg(target_os = "macos")]
pub use macos::start_listener;

#[cfg(not(target_os = "macos"))]
pub fn start_listener(_app: &tauri::AppHandle) {}
