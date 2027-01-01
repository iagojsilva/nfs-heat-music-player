import { useCallback, useEffect, useRef, useState } from "react";
import type { Song, Folder } from "./types";
import "./App.css";

declare global {
  interface Window {
    __TAURI__?: {
      core: {
        invoke: <T = void>(cmd: string, args?: Record<string, unknown>) => Promise<T>;
      };
      event: {
        listen: (
          event: string,
          handler: (event: { payload: unknown }) => void,
        ) => Promise<() => void>;
      };
    };
  }
}

interface ScanResult {
  folders: Folder[];
  songs: Song[];
}

interface PlaybackState {
  currentIndex: number | null;
  isPlaying: boolean;
  finished: boolean;
  position: number;
  volume: number;
}

function invoke<T = void>(
  cmd: string,
  args?: Record<string, unknown>,
): Promise<T> | undefined {
  return window.__TAURI__?.core.invoke<T>(cmd, args);
}

const FAKE_SONGS: Song[] = [
  {
    id: "1",
    path: "",
    title: "Neon Overdrive",
    artist: "Synthwave Kings",
    duration: 234,
  },
  { id: "2", path: "", title: "Midnight Run", artist: "The Night Riders", duration: 198 },
  { id: "3", path: "", title: "Turbo Drift", artist: "Bass Circuit", duration: 267 },
  { id: "4", path: "", title: "Chrome Highway", artist: "Electric Pulse", duration: 312 },
  { id: "5", path: "", title: "Heat Wave", artist: "Velocity", duration: 189 },
  { id: "6", path: "", title: "Nitro Nights", artist: "Drift Club", duration: 245 },
  { id: "7", path: "", title: "Redline", artist: "Rev Theory", duration: 203 },
  { id: "8", path: "", title: "Asphalt Thunder", artist: "The Racers", duration: 276 },
];

const FAKE_FOLDERS: Folder[] = [
  { path: "~/Music/NFS Heat Music Player", name: "NFS Heat Music Player", songCount: 5 },
  { path: "~/Music/Racing Tracks", name: "Racing Tracks", songCount: 3 },
];

function formatTime(seconds: number): string {
  const m = Math.floor(seconds / 60);
  const s = Math.floor(seconds % 60);
  return `${m}:${s.toString().padStart(2, "0")}`;
}

function countOf(n: number, noun: string): string {
  return `${n} ${noun}${n === 1 ? "" : "s"}`;
}

function shuffle<T>(items: T[]): T[] {
  const result = [...items];
  for (let i = result.length - 1; i > 0; i--) {
    const j = Math.floor(Math.random() * (i + 1));
    [result[i], result[j]] = [result[j]!, result[i]!];
  }
  return result;
}

// Folders can overlap, so a song may be listed twice until one of them is removed
function keepListed(list: Song[], listed: Song[]): Song[] {
  const left = new Set(listed.map((s) => s.id));
  return list.filter((s) => left.delete(s.id));
}

export function App() {
  const [songs, setSongs] = useState(FAKE_SONGS);
  const [folders, setFolders] = useState(FAKE_FOLDERS);
  const [normalOrder, setNormalOrder] = useState<Song[] | null>(null);
  const isShuffled = normalOrder !== null;
  const [isRepeating, setIsRepeating] = useState(false);
  const [currentIndex, setCurrentIndex] = useState<number | null>(null);
  const [isPlaying, setIsPlaying] = useState(false);
  const [volume, setVolume] = useState(0.8);
  const [progress, setProgress] = useState(0);
  const [focusedIndex, setFocusedIndex] = useState(0);
  const [movingIndex, setMovingIndex] = useState<number | null>(null);
  const [view, setView] = useState<"player" | "folders">("player");

  const listRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    invoke<ScanResult>("scan_library")?.then((result) => {
      const loadedSongs = result.songs.length > 0 ? result.songs : FAKE_SONGS;
      setSongs(loadedSongs);
      setFolders(result.folders.length > 0 ? result.folders : FAKE_FOLDERS);
      invoke("set_playlist", { paths: loadedSongs.map((s) => s.path) });
    });
  }, []);

  const addFolder = useCallback(async () => {
    try {
      const { open } = await import("@tauri-apps/plugin-dialog");
      const selected = await open({ directory: true, multiple: false });
      if (selected) {
        const result = await invoke<ScanResult>("add_folder", { path: selected });
        if (result) {
          let next = result.songs;
          if (isShuffled) {
            const known = new Set(songs.map((s) => s.id));
            next = [...songs, ...shuffle(next.filter((s) => !known.has(s.id)))];
            setNormalOrder(result.songs);
          }
          setSongs(next);
          setFolders(result.folders);
          invoke("set_playlist", { paths: next.map((s) => s.path) });
        }
      }
    } catch {
      // Dialog not available (tests or non-Tauri environment)
    }
  }, [isShuffled, songs]);

  const totalSongs = songs.length;
  const totalFolders = folders.length;
  const currentSong = currentIndex !== null ? songs[currentIndex] : null;

  const removeFolder = useCallback(
    async (path: string) => {
      const result = await invoke<ScanResult>("remove_folder", { path });
      if (!result) return;
      const next = keepListed(songs, result.songs);
      const index = next.findIndex((s) => s.id === currentSong?.id);
      if (normalOrder) setNormalOrder(keepListed(normalOrder, result.songs));
      setSongs(next);
      setFolders(result.folders);
      setMovingIndex(null);
      setFocusedIndex(Math.max(index, 0));
      setCurrentIndex(index === -1 ? null : index);
      if (index === -1) setIsPlaying(false);
      invoke("set_playlist", { paths: next.map((s) => s.path) });
    },
    [currentSong, normalOrder, songs],
  );

  const applyState = useCallback((state: PlaybackState) => {
    setCurrentIndex(state.currentIndex);
    setIsPlaying(state.isPlaying);
    setProgress(state.position);
    setVolume(state.volume);
  }, []);

  const playSong = useCallback(
    (index: number) => {
      if (index >= 0 && index < songs.length) {
        setCurrentIndex(index);
        setIsPlaying(true);
        setProgress(0);
        invoke<PlaybackState>("play_index", { index })?.then(applyState);
      }
    },
    [songs.length, applyState],
  );

  const playFromTop = useCallback(() => {
    if (songs.length > 0) {
      playSong(0);
    }
  }, [songs.length, playSong]);

  const toggleShuffle = useCallback(() => {
    setMovingIndex(null);
    if (normalOrder) {
      const index = normalOrder.findIndex((s) => s.id === currentSong?.id);
      setSongs(normalOrder);
      setNormalOrder(null);
      setCurrentIndex(index === -1 ? null : index);
      setFocusedIndex(Math.max(index, 0));
      invoke("set_playlist", { paths: normalOrder.map((s) => s.path) });
      return;
    }

    const next = currentSong
      ? [currentSong, ...shuffle(songs.filter((s) => s.id !== currentSong.id))]
      : shuffle(songs);
    setNormalOrder(songs);
    setSongs(next);
    setFocusedIndex(0);
    const sent = invoke("set_playlist", { paths: next.map((s) => s.path) });
    if (currentSong) {
      setCurrentIndex(0);
      (sent ?? Promise.resolve()).then(() => playSong(0));
    }
  }, [currentSong, normalOrder, playSong, songs]);

  const playPause = useCallback(() => {
    const promise = invoke<PlaybackState>("play_pause");
    if (promise) {
      promise.then(applyState);
    } else {
      if (currentIndex === null && songs.length > 0) {
        setCurrentIndex(0);
        setIsPlaying(true);
      } else {
        setIsPlaying((p) => !p);
      }
    }
  }, [applyState, currentIndex, songs.length]);

  const prevSong = useCallback(() => {
    const promise = invoke<PlaybackState>("prev_track");
    if (promise) {
      promise.then(applyState);
    } else if (currentIndex !== null && currentIndex > 0) {
      setCurrentIndex(currentIndex - 1);
    }
  }, [applyState, currentIndex]);

  const nextSong = useCallback(() => {
    const promise = invoke<PlaybackState>("next_track");
    if (promise) {
      promise.then(applyState);
    } else if (currentIndex !== null && currentIndex < songs.length - 1) {
      setCurrentIndex(currentIndex + 1);
    } else if (currentIndex !== null && isRepeating) {
      setCurrentIndex(0);
    }
  }, [applyState, currentIndex, isRepeating, songs.length]);

  const toggleRepeat = useCallback(() => {
    setIsRepeating(!isRepeating);
    invoke("set_repeat", { on: !isRepeating });
  }, [isRepeating]);

  const scrollToIndex = useCallback((index: number) => {
    const list = listRef.current;
    if (!list) return;
    const rows = list.querySelectorAll("[data-song-row]");
    const row = rows[index] as HTMLElement | undefined;
    row?.scrollIntoView?.({ block: "nearest" });
  }, []);

  const moveSong = useCallback(
    (from: number, to: number) => {
      setSongs((prev) => {
        const next = [...prev];
        const removed = next.splice(from, 1)[0];
        if (!removed) return prev;
        next.splice(to, 0, removed);
        invoke("set_playlist", { paths: next.map((s) => s.path) });
        return next;
      });
      if (currentIndex !== null) {
        if (currentIndex === from) {
          setCurrentIndex(to);
        } else if (from < currentIndex && to >= currentIndex) {
          setCurrentIndex(currentIndex - 1);
        } else if (from > currentIndex && to <= currentIndex) {
          setCurrentIndex(currentIndex + 1);
        }
      }
    },
    [currentIndex],
  );

  const startMove = useCallback((index: number) => {
    setMovingIndex(index);
    setFocusedIndex(index);
  }, []);

  const dropAt = useCallback(
    (target: number) => {
      if (movingIndex === null) return;
      if (movingIndex !== target) {
        moveSong(movingIndex, target);
      }
      setMovingIndex(null);
      setFocusedIndex(target);
    },
    [movingIndex, moveSong],
  );

  // Keeps running while paused so a resume from the shortcut shows up too
  useEffect(() => {
    const interval = setInterval(() => {
      invoke<PlaybackState>("get_playback_state")?.then((state) => {
        if (state.currentIndex === null) return;
        const isLast = state.currentIndex + 1 >= songs.length;
        const next = isLast ? 0 : state.currentIndex + 1;
        if (state.finished && isPlaying && (!isLast || isRepeating)) {
          invoke<PlaybackState>("play_index", { index: next })?.then(applyState);
        } else {
          setCurrentIndex(state.currentIndex);
          setIsPlaying(state.isPlaying);
          setProgress(state.position);
        }
      });
    }, 500);
    return () => clearInterval(interval);
  }, [isPlaying, isRepeating, songs.length, applyState]);

  useEffect(() => {
    const tauri = window.__TAURI__;
    if (!tauri) return;

    // listen() resolves late, so an unmount can happen before there is anything to clean up
    let unmounted = false;
    const cleanups: (() => void)[] = [];
    const keep = (unlisten: () => void) => {
      if (unmounted) unlisten();
      else cleanups.push(unlisten);
    };

    tauri.event
      .listen("game-started", () => {
        invoke<PlaybackState>("get_playback_state")?.then((state) => {
          if (!state.isPlaying) {
            invoke<PlaybackState>("play_pause")?.then(applyState);
          }
        });
      })
      .then(keep);

    tauri.event
      .listen("game-stopped", () => {
        setIsPlaying(false);
        setCurrentIndex(null);
      })
      .then(keep);

    // Over the game the panel has no keyboard focus, so its keys arrive as events
    tauri.event
      .listen("panel-key", (event) => {
        window.dispatchEvent(
          new KeyboardEvent("keydown", { key: String(event.payload) }),
        );
      })
      .then(keep);

    return () => {
      unmounted = true;
      cleanups.forEach((fn) => fn());
    };
  }, [applyState]);

  useEffect(() => {
    function handleKeyDown(e: KeyboardEvent) {
      if (e.key === "Escape") {
        if (view === "folders") {
          setView("player");
        } else {
          invoke("close_panel");
        }
        e.preventDefault();
        return;
      }

      if (view !== "player") return;

      if (movingIndex !== null) {
        switch (e.key) {
          case "ArrowDown":
            e.preventDefault();
            if (movingIndex < songs.length - 1) {
              const to = movingIndex + 1;
              moveSong(movingIndex, to);
              setMovingIndex(to);
              setFocusedIndex(to);
              scrollToIndex(to);
            }
            break;
          case "ArrowUp":
            e.preventDefault();
            if (movingIndex > 0) {
              const to = movingIndex - 1;
              moveSong(movingIndex, to);
              setMovingIndex(to);
              setFocusedIndex(to);
              scrollToIndex(to);
            }
            break;
          case "Enter":
            e.preventDefault();
            setMovingIndex(null);
            break;
          case "Escape":
            e.preventDefault();
            setMovingIndex(null);
            break;
        }
        return;
      }

      switch (e.key) {
        case "ArrowDown":
          e.preventDefault();
          setFocusedIndex((i) => {
            const next = Math.min(i + 1, songs.length - 1);
            scrollToIndex(next);
            return next;
          });
          break;
        case "ArrowUp":
          e.preventDefault();
          setFocusedIndex((i) => {
            const next = Math.max(i - 1, 0);
            scrollToIndex(next);
            return next;
          });
          break;
        case "Home":
          e.preventDefault();
          setFocusedIndex(0);
          scrollToIndex(0);
          break;
        case "End":
          e.preventDefault();
          setFocusedIndex(songs.length - 1);
          scrollToIndex(songs.length - 1);
          break;
        case "Enter":
          e.preventDefault();
          playSong(focusedIndex);
          break;
      }
    }

    window.addEventListener("keydown", handleKeyDown);
    return () => window.removeEventListener("keydown", handleKeyDown);
  }, [view, songs.length, focusedIndex, movingIndex, playSong, moveSong, scrollToIndex]);

  return (
    <div className="panel-border">
      <div className="panel">
        {/* Header */}
        <div className="header">
          <div className="header-title">Music</div>
          <div className="header-info">
            <button
              className="header-stats"
              onClick={() => setView(view === "folders" ? "player" : "folders")}
            >
              {countOf(totalSongs, "song")} from {countOf(totalFolders, "folder")}
            </button>
            <button className="add-folder-btn" onClick={addFolder}>
              Add folder
            </button>
          </div>
        </div>

        {view === "folders" ? (
          <>
            <div className="folder-list">
              {folders.map((folder) => (
                <div key={folder.path} className="folder-row">
                  <div className="folder-info">
                    <div className="folder-name">{folder.name}</div>
                    <div className="folder-path">{folder.path}</div>
                  </div>
                  <button
                    className="folder-remove-btn"
                    onClick={() => removeFolder(folder.path)}
                    aria-label={`Remove ${folder.name}`}
                  >
                    Remove
                  </button>
                </div>
              ))}
            </div>
            <button className="folder-back-btn" onClick={() => setView("player")}>
              Back to playlist
            </button>
          </>
        ) : (
          <>
            {/* Now Playing */}
            <div className="now-playing">
              {currentSong ? (
                <>
                  <div className="now-playing-title">{currentSong.title}</div>
                  <div className="now-playing-artist">{currentSong.artist}</div>
                  <div className="progress-container">
                    <div className="progress-bar">
                      <div
                        className="progress-fill"
                        style={{
                          width: `${currentSong.duration > 0 ? Math.min((progress / currentSong.duration) * 100, 100) : 0}%`,
                        }}
                      />
                    </div>
                    <div className="progress-times">
                      <span>{formatTime(progress)}</span>
                      <span>{formatTime(currentSong.duration)}</span>
                    </div>
                  </div>
                </>
              ) : (
                <div className="now-playing-empty">No song playing</div>
              )}

              <div className="controls">
                <button className="control-btn" onClick={prevSong} aria-label="Previous">
                  <svg width="20" height="20" viewBox="0 0 20 20" fill="currentColor">
                    <rect x="2" y="4" width="2.5" height="12" />
                    <polygon points="18,4 18,16 6,10" />
                  </svg>
                </button>
                <button
                  className="play-btn"
                  onClick={playPause}
                  aria-label={isPlaying ? "Pause" : "Play"}
                >
                  {isPlaying ? (
                    <svg width="20" height="20" viewBox="0 0 20 20" fill="currentColor">
                      <rect x="4" y="3" width="4" height="14" rx="1" />
                      <rect x="12" y="3" width="4" height="14" rx="1" />
                    </svg>
                  ) : (
                    <svg width="20" height="20" viewBox="0 0 20 20" fill="currentColor">
                      <polygon points="5,3 17,10 5,17" />
                    </svg>
                  )}
                </button>
                <button className="control-btn" onClick={nextSong} aria-label="Next">
                  <svg width="20" height="20" viewBox="0 0 20 20" fill="currentColor">
                    <polygon points="2,4 14,10 2,16" />
                    <rect x="15.5" y="4" width="2.5" height="12" />
                  </svg>
                </button>
              </div>

              <div className="volume-row">
                <svg
                  className="volume-icon"
                  width="16"
                  height="16"
                  viewBox="0 0 16 16"
                  fill="currentColor"
                >
                  <polygon points="1,6 4,6 8,2 8,14 4,10 1,10" />
                  <path
                    d="M10,4.5 Q13,8 10,11.5"
                    fill="none"
                    stroke="currentColor"
                    strokeWidth="1.5"
                  />
                </svg>
                <input
                  type="range"
                  className="volume-slider"
                  min="0"
                  max="1"
                  step="0.01"
                  value={volume}
                  onChange={(e) => {
                    const level = parseFloat(e.target.value);
                    setVolume(level);
                    invoke("set_volume", { level });
                  }}
                  aria-label="Volume"
                />
              </div>
            </div>

            {/* Playlist */}
            <div className="playlist-section">
              <div className="playlist-header">
                <span className="playlist-title">Playlist</span>
                <div className="playlist-actions">
                  <button
                    className={`toggle-btn ${isShuffled ? "on" : ""}`}
                    onClick={toggleShuffle}
                    aria-pressed={isShuffled}
                  >
                    Shuffle
                  </button>
                  <button
                    className={`toggle-btn ${isRepeating ? "on" : ""}`}
                    onClick={toggleRepeat}
                    aria-pressed={isRepeating}
                  >
                    Repeat
                  </button>
                  <button className="play-from-top" onClick={playFromTop}>
                    Play from the top
                  </button>
                </div>
              </div>

              <div
                className="song-list"
                ref={listRef}
                role="listbox"
                aria-label="Playlist"
              >
                {songs.map((song, index) => (
                  <div
                    key={song.id}
                    data-song-row
                    className={[
                      "song-row",
                      index === focusedIndex ? "focused" : "",
                      index === currentIndex ? "current" : "",
                      index === movingIndex ? "moving" : "",
                    ]
                      .filter(Boolean)
                      .join(" ")}
                    role="option"
                    aria-selected={index === currentIndex}
                    onClick={() => {
                      if (movingIndex !== null) {
                        dropAt(index);
                      } else {
                        setFocusedIndex(index);
                        playSong(index);
                      }
                    }}
                  >
                    <span className="song-number">{index + 1}</span>
                    <div className="song-info">
                      <div className="song-title">{song.title}</div>
                      <div className="song-artist">{song.artist}</div>
                    </div>
                    <span className="song-duration">{formatTime(song.duration)}</span>
                    <button
                      className="song-handle"
                      aria-label={
                        movingIndex === index ? "Drop song here" : "Pick up to reorder"
                      }
                      onClick={(e) => {
                        e.stopPropagation();
                        if (movingIndex !== null) {
                          dropAt(index);
                        } else {
                          startMove(index);
                        }
                      }}
                    >
                      &#8801;
                    </button>
                  </div>
                ))}
              </div>
            </div>

            {/* Footer */}
            <div className="footer">
              <div className="footer-shortcuts">
                <span>
                  <span className="footer-key">⇧L</span>Pause music
                </span>
                <span>
                  <span className="footer-key">⇧K</span>Close
                </span>
              </div>
              <div className="footer-hint">
                ⇧L pauses while racing &middot; Esc also closes
              </div>
            </div>
          </>
        )}
      </div>
    </div>
  );
}
