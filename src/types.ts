export interface Song {
  id: string;
  title: string;
  artist: string;
  duration: number;
}

export interface Folder {
  path: string;
  name: string;
  songCount: number;
}
