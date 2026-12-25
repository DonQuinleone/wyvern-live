import type { Cue, GroupMode, Id, KindName, Length, MidiKind, Show, StartOn } from "./types.ts";

export const SILENCE = -60;
export const LOUDEST = 12;

export const KINDS: Record<KindName, string> = {
  audio: "Audio",
  video: "Video",
  fade: "Fade",
  group: "Group",
  start: "Start",
  stop: "Stop",
  pause: "Pause",
  leave: "Leave loop",
  goto: "Go to",
  arm: "Arm",
  disarm: "Disarm",
  wait: "Wait",
  osc: "OSC",
  midi: "MIDI",
  memo: "Memo",
};

export const MIDI: { value: MidiKind; text: string }[] = [
  { value: "note", text: "Note" },
  { value: "control", text: "Control" },
  { value: "program", text: "Program" },
];

export const MODES: Record<GroupMode, string> = {
  timeline: "Timeline",
  playlist: "Playlist",
  step_through: "Step through",
  sequence: "Sequence",
  random: "Random",
};

/** 1:24.0, with a true minus sign. */
export function time(seconds: number, places = 1): string {
  const unit = 10 ** places;
  const units = Math.round(Math.abs(seconds) * unit);
  const minutes = Math.floor(units / unit / 60);
  const rest = (units / unit - minutes * 60).toFixed(places).padStart(places + (places ? 3 : 2), "0");
  return `${seconds < 0 && units > 0 ? "−" : ""}${minutes}:${rest}`;
}

/** Seconds from 83.5, 1:23.5 or 1:00:23.5. Nothing when it is none of these. */
export function readTime(text: string): number | null {
  const parts = text.trim().replace("−", "-").replace(",", ".").split(":");
  if (parts.length > 3 || !parts.every((p, i) => /^\d+(\.\d*)?$/.test(p) && (i === parts.length - 1 || !p.includes(".")))) return null;
  return parts.reduce((total, part) => total * 60 + Number(part), 0);
}

export function level(db: number): string {
  if (db <= SILENCE) return "−∞";
  const text = Math.abs(db).toFixed(1);
  return text === "0.0" ? "0.0" : `${db < 0 ? "−" : ""}${text}`;
}

export function readLevel(text: string): number | null {
  const plain = text.trim().toLowerCase().replace("−", "-").replace(",", ".").replace(/ ?db$/, "");
  if (["-∞", "-inf", "inf", "off"].includes(plain)) return SILENCE;
  if (!/^[-+]?\d+(\.\d*)?$/.test(plain)) return null;
  return Math.min(LOUDEST, Math.max(SILENCE, Number(plain)));
}

export function length(of: Length | undefined): string {
  if (of === undefined || of === "unknown") return "";
  if (of === "endless") return "∞";
  return of.seconds > 0 ? time(of.seconds) : "";
}

export const fileName = (path: string) => path.split("/").at(-1)!;

const secs = (n: number) => `${Number(n.toFixed(2))} s`;

export interface Place {
  cue: Cue;
  group: Cue | null;
  previous: Cue | null;
  next: Cue | null;
  depth: number;
}

/** Every cue in the list by its id, with its neighbours. */
export function places(show: Show): Map<Id, Place> {
  const all = new Map<Id, Place>();
  const visit = (cues: Cue[], group: Cue | null, depth: number) =>
    cues.forEach((cue, i) => {
      all.set(cue.id, { cue, group, previous: cues[i - 1] ?? null, next: cues[i + 1] ?? null, depth });
      if (cue.type === "group") visit(cue.cues, cue, depth + 1);
    });
  show.lists.forEach((l) => visit(l.cues, null, 0));
  return all;
}

export const isStepThrough = (cue: Cue | null) => cue?.type === "group" && cue.mode === "step_through";

/** Whether the cue waits for GO or its neighbour, rather than for its group. */
export const followsNeighbours = (place: Place) =>
  place.group?.type !== "group" || place.group.mode === "step_through" || place.group.mode === "sequence";

export function startsOn(place: Place): StartOn {
  return place.previous && !isStepThrough(place.previous) ? place.cue.start : "go";
}

export function nameOf(cue: Cue, all: Map<Id, Place>): string {
  if (cue.name) return cue.name;
  if ((cue.type === "audio" || cue.type === "video") && cue.file) return fileName(cue.file).replace(/\.[^.]+$/, "");
  const target = "target" in cue && cue.target !== null ? all.get(cue.target)?.cue : undefined;
  return target && target.id !== cue.id ? `${KINDS[cue.type]} ${short(target, all)}` : KINDS[cue.type];
}

/** Enough to tell which cue is meant. */
export function short(cue: Cue, all: Map<Id, Place>): string {
  return cue.number || nameOf(cue, all);
}

export function starts(place: Place, all: Map<Id, Place>): { how: string; wait: number } {
  const { cue, group, previous } = place;
  if (group?.type === "group" && !followsNeighbours(place)) {
    if (group.mode === "timeline") return { how: `With ${short(group, all)}`, wait: cue.delay };
    return { how: group.mode === "random" ? "By chance" : "In turn", wait: cue.delay };
  }
  const on = startsOn(place);
  const wait = cue.delay + (on === "go" ? 0 : (cue.gap ?? 0));
  if (on === "go") return { how: "GO", wait };
  return { how: `${on === "with" ? "With" : "After"} ${short(previous!, all)}`, wait };
}

export function does(cue: Cue, all: Map<Id, Place>): string {
  const target = "target" in cue && cue.target !== null ? all.get(cue.target)?.cue : undefined;
  const it = target ? nameOf(target, all) : "";
  switch (cue.type) {
    case "audio":
    case "video":
      return cue.file ? fileName(cue.file) : "";
    case "fade": {
      const to = cue.relative ? "by" : "to";
      const count = cue.routes.length + (cue.main === null ? 0 : 1);
      let what = "";
      if (cue.main !== null && count === 1) what = ` ${to} ${cue.relative && cue.main > 0 ? "+" : ""}${level(cue.main)}${cue.main > SILENCE ? " dB" : ""}`;
      else if (count > 0) what = `, ${count} level${count > 1 ? "s" : ""}`;
      else if (cue.opacity !== null) what = ` ${to} ${Math.round(cue.opacity * 100)}%`;
      return `${it}${what} over ${secs(cue.over)}${cue.stop ? ", then stop" : ""}`;
    }
    case "group":
      return `${cue.cues.length} cue${cue.cues.length === 1 ? "" : "s"}${cue.mode === "playlist" && cue.repeat ? ", repeating" : ""}`;
    case "stop":
      return `${cue.target === null ? "Everything" : it}${cue.over > 0 ? ` over ${secs(cue.over)}` : ""}`;
    case "leave":
      return `${it}${cue.stop ? ", then stop" : ", then play on"}`;
    case "osc":
      return [cue.address, ...cue.args, `to ${cue.to}`].join(" ");
    case "midi": {
      const what = { note: "Note", control: "Control", program: "Program" }[cue.message];
      return `${what} ${cue.message_number} to ${cue.port ?? "the first port"}`;
    }
    case "wait":
    case "memo":
      return "";
    default:
      return it;
  }
}

/** Where a cue comes in the run that one GO starts: its first, last, between, or alone. */
export function bracket(place: Place): "" | "first" | "middle" | "last" {
  if (!followsNeighbours(place)) return "";
  const joined = startsOn(place) !== "go";
  const next = place.next && !isStepThrough(place.cue) && place.next.start !== "go";
  if (joined) return next ? "middle" : "last";
  return next ? "first" : "";
}

export function channelNames(channels: number): string[] {
  if (channels === 1) return ["Mono"];
  if (channels === 2) return ["Left", "Right"];
  return Array.from({ length: channels }, (_, i) => `${i + 1}`);
}

/** 1 0.5 "two words" */
export const writeArgs = (args: (number | string)[]) =>
  args.map((a) => (typeof a === "number" ? String(a) : /^[^\s"\d.+-][^\s"]*$/.test(a) ? a : `"${a}"`)).join(" ");

export function readArgs(text: string): (number | string)[] | null {
  const parts = text.match(/"[^"]*"|[^\s"]+/g) ?? [];
  if ((text.match(/"/g)?.length ?? 0) % 2) return null;
  return parts.map((p) => (p.startsWith('"') ? p.slice(1, -1) : /^[-+]?\d+(\.\d+)?$/.test(p) ? Number(p) : p));
}
