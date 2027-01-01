#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(unexpected_cfgs)]

mod game;
mod library;
mod numpad;
mod panel;
mod panel_keys;
mod playback;
mod scanner;
mod tray;

use tauri::Manager;
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState};

const PANEL_WIDTH: f64 = 390.0;
const PANEL_MAX_HEIGHT: f64 = 812.0;
const PANEL_MARGIN: f64 = 24.0;

const KEY_TOGGLE_PANEL: Code = Code::KeyK;
const KEY_PAUSE_MUSIC: Code = Code::KeyL;

fn toggle_panel(app: &tauri::AppHandle) {
    let Some(window) = app.get_webview_window("main") else {
        return;
    };
    if window.is_visible().unwrap_or(false) {
        window.hide().ok();
        panel::return_focus();
    } else {
        position_panel(&window);
        panel_keys::sync(app);
        panel::show_over_game(&window);
    }
    panel_keys::sync(app);
}

fn position_panel(window: &tauri::WebviewWindow) {
    let monitor = window
        .current_monitor()
        .ok()
        .flatten()
        .or_else(|| window.primary_monitor().ok().flatten());
    let Some(monitor) = monitor else {
        return;
    };
    let screen = monitor.size();
    let scale = monitor.scale_factor();
    let screen_w = screen.width as f64 / scale;
    let screen_h = screen.height as f64 / scale;

    let h = PANEL_MAX_HEIGHT.min(screen_h - PANEL_MARGIN * 2.0);
    let x = screen_w - PANEL_WIDTH - PANEL_MARGIN;
    let y = PANEL_MARGIN;

    window
        .set_size(tauri::LogicalSize::new(PANEL_WIDTH, h))
        .ok();
    window.set_position(tauri::LogicalPosition::new(x, y)).ok();
}

#[tauri::command]
fn close_panel(app: tauri::AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        window.hide().ok();
        panel::return_focus();
        panel_keys::sync(&app);
    }
}

#[tauri::command]
fn is_game_running() -> bool {
    game::is_running()
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .manage(library::Library::new())
        .manage(playback::Player::new())
        .setup(|app| {
            let window = app.get_webview_window("main").unwrap();

            panel::setup(&window);

            position_panel(&window);

            tray::setup(app)?;

            let handle = app.handle().clone();
            app.global_shortcut().on_shortcut(
                Shortcut::new(Some(Modifiers::SHIFT), KEY_TOGGLE_PANEL),
                move |_app, _shortcut, event| {
                    if event.state == ShortcutState::Pressed {
                        toggle_panel(&handle);
                    }
                },
            )?;

            let handle2 = app.handle().clone();
            app.global_shortcut().on_shortcut(
                Shortcut::new(Some(Modifiers::SHIFT), KEY_PAUSE_MUSIC),
                move |_app, _shortcut, event| {
                    if event.state == ShortcutState::Pressed && game::is_running() {
                        let player = handle2.state::<playback::Player>();
                        let state = player.state();
                        if state.is_playing {
                            player.fade_out();
                        } else if state.current_index.is_some() {
                            player.fade_in();
                        }
                    }
                },
            )?;

            game::start_watcher(app.handle());
            numpad::start_listener(app.handle());

            panel_keys::sync(app.handle());
            panel::show_over_game(&window);
            panel_keys::start_watcher(app.handle());

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            close_panel,
            is_game_running,
            library::scan_library,
            library::add_folder,
            library::remove_folder,
            library::get_folders,
            playback::set_playlist,
            playback::play_index,
            playback::play_pause,
            playback::next_track,
            playback::prev_track,
            playback::set_volume,
            playback::set_repeat,
            playback::get_playback_state,
        ])
        .run(tauri::generate_context!())
        .expect("failed to start the music player");
}
