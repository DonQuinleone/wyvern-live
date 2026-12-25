import { convertFileSrc, invoke } from "@tauri-apps/api/core";

let films: Promise<string | null> | undefined;

/** Where a page can play a film from. */
export async function filmAt(file: string): Promise<string> {
  const root = await (films ??= invoke<string | null>("films"));
  return root ? root + file.split("/").map(encodeURIComponent).join("/") : convertFileSrc(file);
}

/** How long a film lasts, or nothing when it cannot be shown. */
export function measure(file: string): Promise<number | null> {
  return new Promise((resolve) => {
    const film = document.createElement("video");
    const done = (seconds: number | null) => {
      clearTimeout(slow);
      film.removeAttribute("src");
      film.load();
      resolve(seconds);
    };
    const slow = setTimeout(done, 15_000, null);
    film.preload = "metadata";
    film.onloadedmetadata = () => done(film.videoWidth > 0 && Number.isFinite(film.duration) ? film.duration : null);
    film.onerror = () => done(null);
    void filmAt(file).then((url) => (film.src = url));
  });
}
