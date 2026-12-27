use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Shortcut, ShortcutState};

const POLL_INTERVAL: Duration = Duration::from_millis(200);

const PANEL_KEYS: [(Code, &str); 6] = [
    (Code::ArrowUp, "ArrowUp"),
    (Code::ArrowDown, "ArrowDown"),
    (Code::Enter, "Enter"),
    (Code::Escape, "Escape"),
    (Code::Home, "Home"),
    (Code::End, "End"),
];

static CAPTURED: AtomicBool = AtomicBool::new(false);

/// Routes the panel's keys to it only while it is open over the game. Main thread only.
pub fn sync(app: &AppHandle) {
    let visible = app
        .get_webview_window("main")
        .is_some_and(|w| w.is_visible().unwrap_or(false));
    let over_game = crate::panel::is_game_in_front();
    crate::panel::allow_keyboard_focus(!over_game);

    let capture = visible && over_game;
    if CAPTURED.swap(capture, Ordering::Relaxed) == capture {
        return;
    }
    for (code, key) in PANEL_KEYS {
        let shortcut = Shortcut::new(None, code);
        let result = if capture {
            app.global_shortcut()
                .on_shortcut(shortcut, move |app, _, event| {
                    if event.state == ShortcutState::Pressed {
                        app.emit("panel-key", key).ok();
                    }
                })
        } else {
            app.global_shortcut().unregister(shortcut)
        };
        if let Err(e) = result {
            eprintln!("[panel] could not update the {key} key: {e}");
        }
    }
}

/// Gives the keys back when the user switches to another app with the panel still open.
pub fn start_watcher(app: &AppHandle) {
    let app = app.clone();
    std::thread::spawn(move || loop {
        std::thread::sleep(POLL_INTERVAL);
        let handle = app.clone();
        app.run_on_main_thread(move || sync(&handle)).ok();
    });
}
