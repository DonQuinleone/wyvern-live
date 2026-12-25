import type { Curve } from "./playing.ts";

export type Id = number;
export type StartOn = "go" | "with" | "after";
export type GroupMode = "timeline" | "playlist" | "step_through" | "sequence" | "random";
export type MidiKind = "note" | "control" | "program";
export type Control = "go" | "stop_all" | "pause_all" | "resume_all" | "next" | "previous";

export interface MidiMatch {
  message: MidiKind;
  channel: number | null;
  number: number;
}

export type Trigger = { by: "key"; key: string } | ({ by: "midi" } & MidiMatch);

export interface Route {
  input: number;
  output: number;
  db: number;
}

export interface Loop {
  from: number;
  to: number;
  times: number | null;
}

interface Region {
  from: number;
  to: number | null;
  loops: Loop[];
  fade_in: number;
  fade_out: number;
}

interface Levels {
  main: number;
  routes: Route[];
}

export type AudioKind = { type: "audio"; file: string | null } & Region & Levels;
export type VideoKind = { type: "video"; file: string | null; opacity: number; fit: "fit" | "fill" } & Region & Levels;
export interface FadeKind {
  type: "fade";
  target: Id | null;
  over: number;
  curve: Curve;
  relative: boolean;
  main: number | null;
  routes: Route[];
  opacity: number | null;
  stop: boolean;
}
export interface GroupKind {
  type: "group";
  mode: GroupMode;
  cues: Cue[];
  repeat: boolean;
  shuffle: boolean;
  crossfade: number;
}
export interface OscKind {
  type: "osc";
  to: string;
  address: string;
  args: (number | string)[];
}
export interface MidiCueKind {
  type: "midi";
  port: string | null;
  message: MidiKind;
  channel: number;
  message_number: number;
  value: number;
}

export type Kind =
  | AudioKind
  | VideoKind
  | FadeKind
  | GroupKind
  | OscKind
  | MidiCueKind
  | { type: "start" | "pause" | "goto" | "arm" | "disarm"; target: Id | null }
  | { type: "stop"; target: Id | null; over: number }
  | { type: "leave"; target: Id | null; stop: boolean }
  | { type: "wait"; seconds: number }
  | { type: "memo" };

export type KindName = Kind["type"];

export type Cue = {
  id: Id;
  number: string;
  name: string;
  notes?: string;
  start: StartOn;
  delay: number;
  gap?: number;
  armed: boolean;
  again: "ignore" | "restart" | "stop";
  triggers?: Trigger[];
} & Kind;

export interface Output {
  name: string;
  feeds: { channel: number; db: number }[];
}

export interface Settings {
  audio: { device: string | null; buffer: number; outputs: Output[] };
  video: { display: string | null };
  stop_time: number;
  go_guard: number;
  osc: { on: boolean; port: number; network: boolean };
  midi: { does: Control; on: MidiMatch }[];
}

export interface CueList {
  id: Id;
  name: string;
  cues: Cue[];
}

export type Show = Settings & { version: number; next_id: number; lists: CueList[] };

export type Length = "unknown" | "endless" | { seconds: number };

export interface Document {
  show: Show;
  path: string | null;
  unsaved: boolean;
  locked: boolean;
  can_undo: boolean;
  can_redo: boolean;
  problems: { cue: Id; text: string }[];
  lengths: Record<Id, Length>;
  media: Record<string, { ready: boolean; channels: number; seconds: number }>;
  to_measure: string[];
}

export interface Run {
  run: number;
  cue: Id;
  state: "waiting" | "playing" | "paused" | "stopping";
  elapsed: number;
  left: number | null;
  inside: number | null;
}

export interface Status {
  list: Id;
  playheads: Record<Id, Id | null>;
  runs: Run[];
  next: { cue: Id; at: number | null }[];
  arming: Record<Id, boolean>;
  meters: number[];
  device: string | null;
  problem: string | null;
  dropouts: number;
}

export interface Spot {
  list: Id;
  group: Id | null;
  before: Id | null;
}

export interface Devices {
  audio: { id: string; name: string; channels: number; default: boolean }[];
  midi: string[];
}
