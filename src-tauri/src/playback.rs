use serde::Serialize;
use std::path::PathBuf;
use std::sync::mpsc;
use std::sync::Mutex;
use tauri::State;

enum Cmd {
    SetPlaylist(Vec<PathBuf>),
    PlayIndex(usize),
    PlayPause,
    Next,
    Prev,
    SetVolume(f32),
    FadeOut,
    FadeIn,
    GetState(mpsc::Sender<PlaybackState>),
}

pub struct Player {
    tx: Mutex<mpsc::Sender<Cmd>>,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlaybackState {
    pub current_index: Option<usize>,
    pub is_playing: bool,
    pub volume: f64,
}

impl Player {
    pub fn new() -> Self {
        let (tx, rx) = mpsc::channel::<Cmd>();

        std::thread::spawn(move || {
            audio_thread(rx);
        });

        Self { tx: Mutex::new(tx) }
    }
}

fn audio_thread(rx: mpsc::Receiver<Cmd>) {
    use rodio::{Decoder, OutputStream, Sink};
    use std::fs::File;
    use std::io::BufReader;

    let Ok((_stream, handle)) = OutputStream::try_default() else {
        eprintln!("[playback] FAILED to open audio output stream");
        for cmd in rx {
            if let Cmd::GetState(reply) = cmd {
                reply
                    .send(PlaybackState {
                        current_index: None,
                        is_playing: false,
                        volume: 0.8,
                    })
                    .ok();
            }
        }
        return;
    };

    eprintln!("[playback] audio output stream opened OK");
    let mut sink = Sink::try_new(&handle).expect("failed to create audio sink");
    sink.pause();
    let mut playlist: Vec<PathBuf> = Vec::new();
    let mut current_index: Option<usize> = None;
    let mut volume: f32 = 0.8;

    let load =
        |sink: &mut Sink, handle: &rodio::OutputStreamHandle, path: &PathBuf, vol: f32| -> bool {
            let file = match File::open(path) {
                Ok(f) => f,
                Err(e) => {
                    eprintln!("[playback] failed to open {:?}: {}", path, e);
                    return false;
                }
            };
            let reader = BufReader::new(file);
            let source = match Decoder::new(reader) {
                Ok(s) => s,
                Err(e) => {
                    eprintln!("[playback] failed to decode {:?}: {}", path, e);
                    return false;
                }
            };
            *sink = Sink::try_new(handle).expect("failed to create audio sink");
            sink.set_volume(vol);
            sink.append(source);
            true
        };

    let skip_to_playable = |sink: &mut Sink,
                            handle: &rodio::OutputStreamHandle,
                            playlist: &[PathBuf],
                            start: usize,
                            forward: bool,
                            vol: f32|
     -> Option<usize> {
        let len = playlist.len();
        if len == 0 {
            return None;
        }
        let mut i = start.min(len - 1);
        let mut tried = 0;
        while tried < len {
            if load(sink, handle, &playlist[i], vol) {
                return Some(i);
            }
            tried += 1;
            if forward {
                i = (i + 1) % len;
            } else if i == 0 {
                i = len - 1;
            } else {
                i -= 1;
            }
        }
        None
    };

    for cmd in rx {
        match cmd {
            Cmd::SetPlaylist(paths) => {
                eprintln!("[playback] set_playlist with {} paths", paths.len());
                for p in &paths {
                    eprintln!("[playback]   {:?}", p);
                }
                sink.stop();
                playlist = paths;
                current_index = None;
            }
            Cmd::PlayIndex(index) => {
                eprintln!("[playback] play_index {} (playlist len={})", index, playlist.len());
                current_index =
                    skip_to_playable(&mut sink, &handle, &playlist, index, true, volume);
                eprintln!("[playback] play_index result: current_index={:?}", current_index);
            }
            Cmd::PlayPause => {
                if current_index.is_none() {
                    current_index =
                        skip_to_playable(&mut sink, &handle, &playlist, 0, true, volume);
                } else if sink.is_paused() {
                    sink.play();
                } else {
                    sink.pause();
                }
            }
            Cmd::Next => {
                let next = current_index.map(|i| i + 1).unwrap_or(0);
                if next < playlist.len() {
                    current_index =
                        skip_to_playable(&mut sink, &handle, &playlist, next, true, volume);
                }
            }
            Cmd::Prev => {
                let prev = current_index.and_then(|i| i.checked_sub(1)).unwrap_or(0);
                current_index =
                    skip_to_playable(&mut sink, &handle, &playlist, prev, false, volume);
            }
            Cmd::SetVolume(v) => {
                volume = v;
                sink.set_volume(volume);
            }
            Cmd::FadeOut => {
                let steps = 20;
                let step_ms = 50;
                let current_vol = volume;
                for i in 1..=steps {
                    let v = current_vol * (1.0 - i as f32 / steps as f32);
                    sink.set_volume(v);
                    std::thread::sleep(std::time::Duration::from_millis(step_ms));
                }
                sink.pause();
                sink.set_volume(volume);
            }
            Cmd::FadeIn => {
                let steps = 20;
                let step_ms = 50;
                sink.set_volume(0.0);
                if sink.is_paused() {
                    sink.play();
                }
                for i in 1..=steps {
                    let v = volume * (i as f32 / steps as f32);
                    sink.set_volume(v);
                    std::thread::sleep(std::time::Duration::from_millis(step_ms));
                }
            }
            Cmd::GetState(reply) => {
                let is_playing = current_index.is_some() && !sink.is_paused() && !sink.empty();
                reply
                    .send(PlaybackState {
                        current_index,
                        is_playing,
                        volume: volume as f64,
                    })
                    .ok();
            }
        }
    }
}

impl Player {
    pub fn fade_out(&self) {
        self.tx.lock().unwrap().send(Cmd::FadeOut).ok();
    }

    pub fn fade_in(&self) {
        self.tx.lock().unwrap().send(Cmd::FadeIn).ok();
    }

    #[cfg(target_os = "macos")]
    pub fn skip_to(&self, index: usize) {
        self.tx.lock().unwrap().send(Cmd::PlayIndex(index)).ok();
    }

    pub fn state(&self) -> PlaybackState {
        let (tx, rx) = mpsc::channel();
        self.tx.lock().unwrap().send(Cmd::GetState(tx)).ok();
        rx.recv().unwrap_or(PlaybackState {
            current_index: None,
            is_playing: false,
            volume: 0.8,
        })
    }
}

fn send(player: &State<'_, Player>, cmd: Cmd) {
    player.tx.lock().unwrap().send(cmd).ok();
}

#[tauri::command]
pub fn set_playlist(paths: Vec<String>, player: State<'_, Player>) {
    send(
        &player,
        Cmd::SetPlaylist(paths.into_iter().map(PathBuf::from).collect()),
    );
}

#[tauri::command]
pub fn play_index(index: usize, player: State<'_, Player>) -> PlaybackState {
    send(&player, Cmd::PlayIndex(index));
    let (tx, rx) = mpsc::channel();
    send(&player, Cmd::GetState(tx));
    rx.recv().unwrap_or(PlaybackState {
        current_index: None,
        is_playing: false,
        volume: 0.8,
    })
}

#[tauri::command]
pub fn play_pause(player: State<'_, Player>) -> PlaybackState {
    send(&player, Cmd::PlayPause);
    let (tx, rx) = mpsc::channel();
    send(&player, Cmd::GetState(tx));
    rx.recv().unwrap_or(PlaybackState {
        current_index: None,
        is_playing: false,
        volume: 0.8,
    })
}

#[tauri::command]
pub fn next_track(player: State<'_, Player>) -> PlaybackState {
    send(&player, Cmd::Next);
    let (tx, rx) = mpsc::channel();
    send(&player, Cmd::GetState(tx));
    rx.recv().unwrap_or(PlaybackState {
        current_index: None,
        is_playing: false,
        volume: 0.8,
    })
}

#[tauri::command]
pub fn prev_track(player: State<'_, Player>) -> PlaybackState {
    send(&player, Cmd::Prev);
    let (tx, rx) = mpsc::channel();
    send(&player, Cmd::GetState(tx));
    rx.recv().unwrap_or(PlaybackState {
        current_index: None,
        is_playing: false,
        volume: 0.8,
    })
}

#[tauri::command]
pub fn set_volume(level: f64, player: State<'_, Player>) {
    send(&player, Cmd::SetVolume(level as f32));
}

#[tauri::command]
pub fn get_playback_state(player: State<'_, Player>) -> PlaybackState {
    let (tx, rx) = mpsc::channel();
    send(&player, Cmd::GetState(tx));
    rx.recv().unwrap_or(PlaybackState {
        current_index: None,
        is_playing: false,
        volume: 0.8,
    })
}
