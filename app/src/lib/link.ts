import { invoke } from "@tauri-apps/api/core";
import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";
import { open, save } from "@tauri-apps/plugin-dialog";
import type { Document, Status } from "./types.ts";

export type Message = { event: "document"; document: Document } | { event: "status"; status: Status } | { event: "notice"; text: string };

/** False only during development, when a browser talks to the bridge example. */
export const inApp = "__TAURI_INTERNALS__" in window;

export async function call<T = null>(ask: string, rest: object = {}): Promise<T> {
  const body = { ask, ...rest };
  if (inApp) return invoke<T>("call", { call: body });
  const answer = await fetch("/api/call", { method: "POST", body: JSON.stringify(body) });
  if (!answer.ok) throw await answer.text();
  return answer.json() as Promise<T>;
}

/** Settles once nothing more will be missed. */
export async function hear(heard: (message: Message) => void): Promise<void> {
  if (inApp) {
    await getCurrentWebviewWindow().listen<Message>("show", ({ payload }) => heard(payload));
    return;
  }
  const events = new EventSource("/api/events");
  events.onmessage = ({ data }) => heard(JSON.parse(data as string) as Message);
  await new Promise((open) => (events.onopen = open));
}

export function onMenu(chosen: (item: string) => void): void {
  if (inApp) void getCurrentWebviewWindow().listen<string>("menu", ({ payload }) => chosen(payload));
}

export function onDrop(moved: (files: string[] | null, y: number, dropped: boolean) => void): void {
  if (!inApp) return;
  let files: string[] = [];
  void getCurrentWebviewWindow().onDragDropEvent(({ payload }) => {
    if (payload.type === "leave") return moved(null, 0, false);
    if (payload.type !== "over") files = payload.paths;
    moved(files, payload.position.y / devicePixelRatio, payload.type === "drop");
  });
}

const SHOWS = [{ name: "Wyvern Live show", extensions: ["wyvernlive"] }];
const MEDIA = {
  audio: ["wav", "aif", "aiff", "flac", "mp3", "m4a", "aac", "ogg"],
  video: ["mp4", "mov", "m4v", "webm", "png", "jpg", "jpeg", "webp", "svg"],
};

export const askForShow = () => (inApp ? open({ filters: SHOWS }) : Promise.resolve(prompt("Show")));

export const askForMedia = async (kind: "audio" | "video") => {
  if (!inApp) return prompt("Files")?.split(",") ?? [];
  return (await open({ multiple: true, filters: [{ name: kind, extensions: MEDIA[kind] }] })) ?? [];
};

export const askWhereToSave = (name: string) =>
  inApp ? save({ filters: SHOWS, defaultPath: `${name}.wyvernlive` }) : Promise.resolve(prompt("Save as"));

export const displays = () => (inApp ? invoke<string[]>("displays") : Promise.resolve(["Built-in", "Projector"]));
export const namedShow = () => (inApp ? invoke<string | null>("named_show") : Promise.resolve(null));
export const leave = () => (inApp ? invoke("leave") : Promise.resolve());

export function setTitle(title: string): void {
  if (inApp) void getCurrentWebviewWindow().setTitle(title);
  else document.title = title;
}
