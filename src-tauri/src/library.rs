use crate::scanner::{self, ScannedFolder, ScannedSong};
use std::path::PathBuf;
use std::sync::Mutex;
use tauri::State;

pub struct Library {
    folders: Mutex<Vec<PathBuf>>,
}

impl Library {
    pub fn new() -> Self {
        let mut folders = Vec::new();
        if let Some(default_dir) = scanner::default_music_dir() {
            folders.push(default_dir);
        }
        Self {
            folders: Mutex::new(folders),
        }
    }
}

#[derive(serde::Serialize)]
pub struct ScanResult {
    pub folders: Vec<ScannedFolder>,
    pub songs: Vec<ScannedSong>,
}

#[tauri::command]
pub fn scan_library(library: State<'_, Library>) -> ScanResult {
    let folders = library.folders.lock().unwrap();
    let (scanned_folders, songs) = scanner::scan_all_folders(&folders);
    ScanResult {
        folders: scanned_folders,
        songs,
    }
}

#[tauri::command]
pub fn add_folder(path: String, library: State<'_, Library>) -> ScanResult {
    let path_buf = PathBuf::from(&path);
    {
        let mut folders = library.folders.lock().unwrap();
        if !folders.contains(&path_buf) {
            folders.push(path_buf);
        }
    }
    scan_library(library)
}

/// Takes the folder out of the library. Nothing on disk is touched.
#[tauri::command]
pub fn remove_folder(path: String, library: State<'_, Library>) -> ScanResult {
    library
        .folders
        .lock()
        .unwrap()
        .retain(|f| f.to_string_lossy() != path);
    scan_library(library)
}

#[tauri::command]
pub fn get_folders(library: State<'_, Library>) -> Vec<String> {
    library
        .folders
        .lock()
        .unwrap()
        .iter()
        .map(|p| p.to_string_lossy().to_string())
        .collect()
}
