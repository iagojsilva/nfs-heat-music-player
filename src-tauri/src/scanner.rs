use lofty::file::AudioFile;
use lofty::prelude::*;
use serde::Serialize;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

const SUPPORTED_EXTENSIONS: &[&str] = &["mp3", "m4a", "flac", "wav", "ogg"];

#[derive(Debug, Clone, Serialize)]
pub struct ScannedSong {
    pub id: String,
    pub path: String,
    pub title: String,
    pub artist: String,
    pub duration: f64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScannedFolder {
    pub path: String,
    pub name: String,
    pub song_count: usize,
}

fn is_audio_file(path: &Path) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| SUPPORTED_EXTENSIONS.contains(&ext.to_lowercase().as_str()))
}

fn read_metadata(path: &Path) -> ScannedSong {
    let file_name = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("Unknown")
        .to_string();

    let id = path.to_string_lossy().to_string();
    let path_str = path.to_string_lossy().to_string();

    let (title, artist, duration) = match lofty::read_from_path(path) {
        Ok(tagged_file) => {
            let duration_secs = tagged_file.properties().duration().as_secs_f64();
            let tag = tagged_file
                .primary_tag()
                .or_else(|| tagged_file.first_tag());
            let title = tag
                .and_then(|t| t.title().map(|s| s.to_string()))
                .unwrap_or_else(|| file_name.clone());
            let artist = tag
                .and_then(|t| t.artist().map(|s| s.to_string()))
                .unwrap_or_default();
            (title, artist, duration_secs)
        }
        Err(_) => (file_name, String::new(), 0.0),
    };

    ScannedSong {
        id,
        path: path_str,
        title,
        artist,
        duration,
    }
}

pub fn scan_folder(folder: &Path) -> (ScannedFolder, Vec<ScannedSong>) {
    let mut songs = Vec::new();

    for entry in WalkDir::new(folder)
        .follow_links(true)
        .into_iter()
        .filter_map(|e| e.ok())
    {
        let path = entry.path();
        if path.is_file() && is_audio_file(path) {
            songs.push(read_metadata(path));
        }
    }

    songs.sort_by_key(|a| a.title.to_lowercase());

    let name = folder
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("Unknown")
        .to_string();

    let folder_info = ScannedFolder {
        path: folder.to_string_lossy().to_string(),
        name,
        song_count: songs.len(),
    };

    (folder_info, songs)
}

pub fn default_music_dir() -> Option<PathBuf> {
    std::env::var_os("HOME").map(|h| PathBuf::from(h).join("Music").join("NFS Heat Music Player"))
}

pub fn scan_all_folders(folders: &[PathBuf]) -> (Vec<ScannedFolder>, Vec<ScannedSong>) {
    let mut all_folders = Vec::new();
    let mut all_songs = Vec::new();

    for folder in folders {
        if folder.is_dir() {
            let (info, songs) = scan_folder(folder);
            if !songs.is_empty() {
                all_folders.push(info);
                all_songs.extend(songs);
            }
        }
    }

    (all_folders, all_songs)
}
