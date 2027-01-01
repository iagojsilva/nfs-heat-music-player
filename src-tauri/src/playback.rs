use serde::Serialize;
use std::path::{Path, PathBuf};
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
    SetRepeat(bool),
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
    pub finished: bool,
    pub position: f64,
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

type SongDecoder = rodio::Decoder<std::io::BufReader<std::fs::File>>;

fn open_song(path: &Path) -> Result<SongDecoder, String> {
    let file = std::fs::File::open(path).map_err(|e| e.to_string())?;
    // rodio panics on some malformed files; a panic here would silence the player for good
    std::panic::catch_unwind(|| rodio::Decoder::try_from(file))
        .map_err(|_| "decoder panicked".to_string())?
        .map_err(|e| e.to_string())
}

fn next_index(current: Option<usize>, len: usize, repeat: bool) -> Option<usize> {
    let next = current.map_or(0, |i| i + 1);
    if next < len {
        Some(next)
    } else if repeat && len > 0 {
        Some(0)
    } else {
        None
    }
}

fn audio_thread(rx: mpsc::Receiver<Cmd>) {
    use rodio::{mixer::Mixer, OutputStreamBuilder, Sink};

    let Ok(stream) = OutputStreamBuilder::open_default_stream() else {
        eprintln!("[playback] FAILED to open audio output stream");
        for cmd in rx {
            if let Cmd::GetState(reply) = cmd {
                reply
                    .send(PlaybackState {
                        current_index: None,
                        is_playing: false,
                        finished: false,
                        position: 0.0,
                        volume: 0.8,
                    })
                    .ok();
            }
        }
        return;
    };

    let mixer = stream.mixer();
    let mut sink = Sink::connect_new(mixer);
    sink.pause();
    let mut playlist: Vec<PathBuf> = Vec::new();
    let mut current_index: Option<usize> = None;
    let mut volume: f32 = 0.8;
    let mut repeat = false;

    let load = |sink: &mut Sink, mixer: &Mixer, path: &Path, vol: f32| -> bool {
        let source = match open_song(path) {
            Ok(source) => source,
            Err(e) => {
                eprintln!("[playback] skipping {path:?}: {e}");
                return false;
            }
        };
        *sink = Sink::connect_new(mixer);
        sink.set_volume(vol);
        sink.append(source);
        true
    };

    let skip_to_playable = |sink: &mut Sink,
                            mixer: &Mixer,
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
            if load(sink, mixer, &playlist[i], vol) {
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
                // A song that is still in the list keeps playing from its new place
                current_index =
                    current_index.and_then(|i| paths.iter().position(|p| *p == playlist[i]));
                if current_index.is_none() {
                    sink.stop();
                }
                playlist = paths;
            }
            Cmd::PlayIndex(index) => {
                current_index = skip_to_playable(&mut sink, mixer, &playlist, index, true, volume);
            }
            Cmd::PlayPause => {
                if current_index.is_none() {
                    current_index = skip_to_playable(&mut sink, mixer, &playlist, 0, true, volume);
                } else if sink.is_paused() {
                    sink.play();
                } else {
                    sink.pause();
                }
            }
            Cmd::Next => {
                if let Some(next) = next_index(current_index, playlist.len(), repeat) {
                    current_index =
                        skip_to_playable(&mut sink, mixer, &playlist, next, true, volume);
                }
            }
            Cmd::Prev => {
                let prev = current_index.and_then(|i| i.checked_sub(1)).unwrap_or(0);
                current_index = skip_to_playable(&mut sink, mixer, &playlist, prev, false, volume);
            }
            Cmd::SetVolume(v) => {
                volume = v;
                sink.set_volume(volume);
            }
            Cmd::SetRepeat(on) => repeat = on,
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
                let finished = current_index.is_some() && sink.empty();
                let is_playing = current_index.is_some() && !sink.is_paused() && !sink.empty();
                reply
                    .send(PlaybackState {
                        current_index,
                        is_playing,
                        finished,
                        position: sink.get_pos().as_secs_f64(),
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
    pub fn skip(&self) {
        self.tx.lock().unwrap().send(Cmd::Next).ok();
    }

    pub fn state(&self) -> PlaybackState {
        let (tx, rx) = mpsc::channel();
        self.tx.lock().unwrap().send(Cmd::GetState(tx)).ok();
        rx.recv().unwrap_or(PlaybackState {
            current_index: None,
            is_playing: false,
            finished: false,
            position: 0.0,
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
        finished: false,
        position: 0.0,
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
        finished: false,
        position: 0.0,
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
        finished: false,
        position: 0.0,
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
        finished: false,
        position: 0.0,
        volume: 0.8,
    })
}

#[tauri::command]
pub fn set_volume(level: f64, player: State<'_, Player>) {
    send(&player, Cmd::SetVolume(level as f32));
}

#[tauri::command]
pub fn set_repeat(on: bool, player: State<'_, Player>) {
    send(&player, Cmd::SetRepeat(on));
}

#[tauri::command]
pub fn get_playback_state(player: State<'_, Player>) -> PlaybackState {
    let (tx, rx) = mpsc::channel();
    send(&player, Cmd::GetState(tx));
    rx.recv().unwrap_or(PlaybackState {
        current_index: None,
        is_playing: false,
        finished: false,
        position: 0.0,
        volume: 0.8,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn next_song_wraps_to_the_top_only_when_repeating() {
        assert_eq!(next_index(None, 3, false), Some(0));
        assert_eq!(next_index(Some(0), 3, false), Some(1));
        assert_eq!(next_index(Some(2), 3, false), None);
        assert_eq!(next_index(Some(2), 3, true), Some(0));
        assert_eq!(next_index(None, 0, true), None);
    }

    #[test]
    fn opens_m4a_with_index_at_end_of_file() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/index-at-end.m4a");
        assert!(open_song(&path).unwrap().count() > 0);
    }
}
