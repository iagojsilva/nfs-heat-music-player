use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager};

const DEFAULT_PROCESS_NAME: &str = "NeedForSpeedHeat";
const POLL_INTERVAL: Duration = Duration::from_secs(3);

pub fn process_name() -> String {
    std::env::var("NFS_PROCESS_NAME").unwrap_or_else(|_| DEFAULT_PROCESS_NAME.to_string())
}

fn is_game_running(name: &str) -> bool {
    Command::new("pgrep")
        .arg("-f")
        .arg(name)
        .output()
        .map(|out| out.status.success())
        .unwrap_or(false)
}

pub fn start_watcher(app: &AppHandle) {
    let handle = app.clone();
    let was_running = Arc::new(AtomicBool::new(false));

    std::thread::spawn(move || {
        let name = process_name();
        loop {
            std::thread::sleep(POLL_INTERVAL);

            let running = is_game_running(&name);
            let prev = was_running.swap(running, Ordering::Relaxed);

            if running && !prev {
                handle.emit("game-started", ()).ok();
            } else if !running && prev {
                let player = handle.state::<crate::playback::Player>();
                player.fade_out();
                handle.emit("game-stopped", ()).ok();
            }
        }
    });
}

pub fn is_running() -> bool {
    is_game_running(&process_name())
}
