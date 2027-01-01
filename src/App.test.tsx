import { act, fireEvent, render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, describe, expect, it, vi } from "vitest";
import { App } from "./App";

describe("App", () => {
  it("renders the panel header", () => {
    render(<App />);
    expect(screen.getByText("Music")).toBeInTheDocument();
  });

  it("shows all fake songs in the playlist", () => {
    render(<App />);
    expect(screen.getByText("Neon Overdrive")).toBeInTheDocument();
    expect(screen.getByText("Asphalt Thunder")).toBeInTheDocument();
  });

  it("shows the song count and folder count", () => {
    render(<App />);
    expect(screen.getByText("8 songs from 2 folders")).toBeInTheDocument();
  });

  it("plays a song when its row is clicked", async () => {
    const user = userEvent.setup();
    render(<App />);
    await user.click(screen.getByText("Turbo Drift"));
    const nowPlaying = document.querySelector(".now-playing")!;
    expect(
      within(nowPlaying as HTMLElement).getByText("Bass Circuit"),
    ).toBeInTheDocument();
    expect(screen.getByLabelText("Pause")).toBeInTheDocument();
  });

  it("toggles play/pause", async () => {
    const user = userEvent.setup();
    render(<App />);
    await user.click(screen.getByLabelText("Play"));
    expect(screen.getByLabelText("Pause")).toBeInTheDocument();
    await user.click(screen.getByLabelText("Pause"));
    expect(screen.getByLabelText("Play")).toBeInTheDocument();
  });

  it("moves focus with arrow keys", async () => {
    const user = userEvent.setup();
    render(<App />);

    const rows = screen.getAllByRole("option");
    expect(rows[0]).toHaveClass("focused");

    await user.keyboard("{ArrowDown}");
    expect(rows[1]).toHaveClass("focused");
    expect(rows[0]).not.toHaveClass("focused");

    await user.keyboard("{ArrowUp}");
    expect(rows[0]).toHaveClass("focused");
  });

  it("plays focused song on Enter", async () => {
    const user = userEvent.setup();
    render(<App />);

    await user.keyboard("{ArrowDown}{ArrowDown}{Enter}");
    const nowPlaying = document.querySelector(".now-playing")!;
    expect(
      within(nowPlaying as HTMLElement).getByText("Turbo Drift"),
    ).toBeInTheDocument();
  });

  it("jumps to first and last with Home/End", async () => {
    const user = userEvent.setup();
    render(<App />);
    const rows = screen.getAllByRole("option");

    await user.keyboard("{End}");
    expect(rows[7]).toHaveClass("focused");

    await user.keyboard("{Home}");
    expect(rows[0]).toHaveClass("focused");
  });

  it("switches to folder view and back", async () => {
    const user = userEvent.setup();
    render(<App />);

    await user.click(screen.getByText("8 songs from 2 folders"));
    expect(screen.getByText("Racing Tracks")).toBeInTheDocument();

    await user.click(screen.getByText("Back to playlist"));
    expect(screen.getByText("Playlist")).toBeInTheDocument();
  });

  it("closes folder view with Escape", async () => {
    const user = userEvent.setup();
    render(<App />);

    await user.click(screen.getByText("8 songs from 2 folders"));
    expect(screen.getByText("Back to playlist")).toBeInTheDocument();

    await user.keyboard("{Escape}");
    expect(screen.getByText("Playlist")).toBeInTheDocument();
  });

  it("plays from the top", async () => {
    const user = userEvent.setup();
    render(<App />);

    await user.click(screen.getByText("Play from the top"));
    const nowPlaying = document.querySelector(".now-playing")!;
    expect(
      within(nowPlaying as HTMLElement).getByText("Neon Overdrive"),
    ).toBeInTheDocument();
  });

  it("shows the correct keyboard shortcuts in footer", () => {
    render(<App />);
    expect(screen.getByText("⇧L")).toBeInTheDocument();
    expect(screen.getByText("⇧K")).toBeInTheDocument();
  });

  it("enters moving mode when clicking the reorder handle", async () => {
    const user = userEvent.setup();
    render(<App />);

    const handles = screen.getAllByLabelText("Pick up to reorder");
    await user.click(handles[0]!);

    const rows = screen.getAllByRole("option");
    expect(rows[0]!).toHaveClass("moving");
  });

  it("moves a song with keyboard arrows in moving mode", async () => {
    const user = userEvent.setup();
    render(<App />);

    const handles = screen.getAllByLabelText("Pick up to reorder");
    await user.click(handles[0]!);
    await user.keyboard("{ArrowDown}");

    const rows = screen.getAllByRole("option");
    expect(within(rows[0]!).getByText("Midnight Run")).toBeInTheDocument();
    expect(within(rows[1]!).getByText("Neon Overdrive")).toBeInTheDocument();
  });

  it("drops song on Enter in moving mode", async () => {
    const user = userEvent.setup();
    render(<App />);

    const handles = screen.getAllByLabelText("Pick up to reorder");
    await user.click(handles[0]!);
    await user.keyboard("{ArrowDown}{Enter}");

    const rows = screen.getAllByRole("option");
    expect(rows[1]!).not.toHaveClass("moving");
    expect(within(rows[0]!).getByText("Midnight Run")).toBeInTheDocument();
  });

  describe("shuffle", () => {
    const titles = () =>
      screen
        .getAllByRole("option")
        .map((r) => r.querySelector(".song-title")!.textContent);

    it("puts the current song first, shuffles the rest, and restores the order", async () => {
      const user = userEvent.setup();
      render(<App />);
      const original = titles();
      await user.click(screen.getByText("Turbo Drift"));

      const button = screen.getByRole("button", { name: "Shuffle" });
      vi.spyOn(Math, "random").mockReturnValue(0);
      await user.click(button);
      vi.restoreAllMocks();
      expect(button).toHaveAttribute("aria-pressed", "true");
      expect(titles()[0]).toBe("Turbo Drift");
      expect(titles()).not.toEqual(original);
      expect([...titles()].sort()).toEqual([...original].sort());

      await user.click(button);
      expect(button).toHaveAttribute("aria-pressed", "false");
      expect(titles()).toEqual(original);
      expect(screen.getAllByRole("option")[2]).toHaveClass("current");
    });

    it("does not start playing when no song is selected", async () => {
      const user = userEvent.setup();
      render(<App />);
      await user.click(screen.getByRole("button", { name: "Shuffle" }));
      expect(screen.getByLabelText("Play")).toBeInTheDocument();
    });
  });

  describe("removing a folder", () => {
    const song = (id: string) => ({
      id,
      path: id,
      title: id,
      artist: "",
      duration: 100,
    });
    const folder = (name: string, songCount: number) => ({
      path: `/${name}`,
      name,
      songCount,
    });

    async function removeRockWhilePlaying(title: string) {
      let playing = { currentIndex: null as number | null, isPlaying: false };
      const invoke = vi.fn((cmd: string, args?: Record<string, unknown>) => {
        if (cmd === "scan_library")
          return Promise.resolve({
            songs: [song("rock1"), song("rock2"), song("pop1")],
            folders: [folder("Rock", 2), folder("Pop", 1)],
          });
        if (cmd === "remove_folder")
          return Promise.resolve({ songs: [song("pop1")], folders: [folder("Pop", 1)] });
        if (cmd === "play_index")
          playing = { currentIndex: args!.index as number, isPlaying: true };
        return Promise.resolve({ ...playing, finished: false, position: 0, volume: 0.8 });
      });
      window.__TAURI__ = {
        core: { invoke: invoke as never },
        event: { listen: () => Promise.resolve(() => {}) },
      };
      const user = userEvent.setup();
      render(<App />);
      await user.click(await screen.findByText(title));
      await user.click(screen.getByText("3 songs from 2 folders"));
      await user.click(screen.getByRole("button", { name: "Remove Rock" }));
      expect(invoke).toHaveBeenCalledWith("remove_folder", { path: "/Rock" });
      expect(invoke).toHaveBeenCalledWith("set_playlist", { paths: ["pop1"] });
      expect(screen.queryByText("Rock")).not.toBeInTheDocument();
      expect(screen.getByText("1 song from 1 folder")).toBeInTheDocument();
      await user.click(screen.getByText("Back to playlist"));
    }

    afterEach(() => {
      delete window.__TAURI__;
    });

    it("keeps playing a song from another folder", async () => {
      await removeRockWhilePlaying("pop1");
      expect(screen.getAllByRole("option")[0]).toHaveClass("current");
      expect(screen.getByLabelText("Pause")).toBeInTheDocument();
    });

    it("stops when the current song was in that folder", async () => {
      await removeRockWhilePlaying("rock1");
      expect(screen.getByText("No song playing")).toBeInTheDocument();
      expect(screen.getByLabelText("Play")).toBeInTheDocument();
    });
  });

  describe("polling the player", () => {
    async function pollWith(state: {
      isPlaying: boolean;
      finished: boolean;
      position?: number;
      currentIndex?: number;
      repeat?: boolean;
    }) {
      vi.useFakeTimers();
      const invoke = vi.fn((cmd: string) => {
        if (cmd === "scan_library") return Promise.resolve({ songs: [], folders: [] });
        if (cmd === "play_index")
          return Promise.resolve({
            currentIndex: 0,
            isPlaying: true,
            finished: false,
            position: 0,
            volume: 0.8,
          });
        return Promise.resolve({ currentIndex: 0, position: 0, volume: 0.8, ...state });
      });
      window.__TAURI__ = {
        core: { invoke: invoke as never },
        event: { listen: () => Promise.resolve(() => {}) },
      };
      render(<App />);
      await act(() => vi.advanceTimersByTimeAsync(0));
      fireEvent.click(screen.getByText(/play from the top/i));
      if (state.repeat) fireEvent.click(screen.getByRole("button", { name: "Repeat" }));
      invoke.mockClear();
      await act(() => vi.advanceTimersByTimeAsync(600));
      return invoke;
    }

    afterEach(() => {
      vi.useRealTimers();
      delete window.__TAURI__;
    });

    it("stays on the song when it was paused", async () => {
      const invoke = await pollWith({ isPlaying: false, finished: false });
      expect(invoke).not.toHaveBeenCalledWith("play_index", { index: 1 });
    });

    it("fills the progress bar to the reported position", async () => {
      await pollWith({ isPlaying: true, finished: false, position: 117 });
      expect(document.querySelector(".progress-fill")).toHaveStyle({ width: "50%" });
      expect(screen.getByText("1:57")).toBeInTheDocument();
    });

    it("stops after the last song", async () => {
      const invoke = await pollWith({
        isPlaying: false,
        finished: true,
        currentIndex: 7,
      });
      expect(invoke).not.toHaveBeenCalledWith("play_index", expect.anything());
      expect(screen.getByLabelText("Play")).toBeInTheDocument();
    });

    it("starts over after the last song when repeating", async () => {
      const invoke = await pollWith({
        isPlaying: false,
        finished: true,
        currentIndex: 7,
        repeat: true,
      });
      expect(invoke).toHaveBeenCalledWith("play_index", { index: 0 });
    });

    it("plays the next song when it finished", async () => {
      const invoke = await pollWith({ isPlaying: false, finished: true });
      expect(invoke).toHaveBeenCalledWith("play_index", { index: 1 });
    });
  });
});
