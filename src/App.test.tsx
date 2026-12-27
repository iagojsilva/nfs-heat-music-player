import { render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it } from "vitest";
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
    expect(screen.getByText("L")).toBeInTheDocument();
    expect(screen.getByText("F10")).toBeInTheDocument();
  });
});
