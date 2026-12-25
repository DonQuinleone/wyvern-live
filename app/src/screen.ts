import { convertFileSrc } from "@tauri-apps/api/core";
import { emit } from "@tauri-apps/api/event";
import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";
import { filmAt } from "./lib/measure.ts";
import { lengthOf, progress, splice, where, type Curve, type Segment } from "./lib/playing.ts";

interface Clock {
  frame: number;
  at: number;
  rate: number;
}

type Picture =
  | { do: "start"; at: number; file: string; plan: Segment[]; opacity: number; fit: "fit" | "fill"; fade_in: number; fade_out: number }
  | { do: "fade"; at: number; frames: number; curve: Curve; to: number; relative: boolean }
  | { do: "splice"; after: number; plan: Segment[] }
  | { do: "pause" | "resume"; at: number }
  | { do: "stop"; at: number; fade: number };

type Message =
  | { event: "picture"; voice: number; picture: Picture; clock: Clock }
  | { event: "clock"; clock: Clock }
  | { event: "status"; status: { next: { cue: number }[]; list: number; playheads: Record<number, number | null> } };

/** A paused voice plays this much on before it rests, as its sound does. */
const DECLICK = 240;
const STILL = /\.(png|jpe?g|webp|svg)$/i;

let clock: Clock = { frame: 0, at: 0, rate: 48000 };
const frameNow = () => clock.frame + ((performance.timeOrigin + performance.now() - clock.at) / 1000) * clock.rate;

/** Films that must not run on by themselves. */
const waiting = new WeakSet<HTMLVideoElement>();

function load(file: string, from: number): HTMLVideoElement | HTMLImageElement {
  if (STILL.test(file)) {
    const image = new Image();
    image.src = convertFileSrc(file);
    document.body.append(image);
    return image;
  }
  const video = document.createElement("video");
  video.muted = true;
  video.playsInline = true;
  video.preload = "auto";
  // A film that has already played for a moment starts far sooner when it is wanted.
  video.oncanplay = () => {
    video.oncanplay = null;
    if (!waiting.has(video)) return;
    void video.play().then(() => {
      if (!waiting.has(video)) return;
      video.pause();
      video.currentTime = from;
    });
  };
  waiting.add(video);
  void filmAt(file).then((url) => {
    if (!video.isConnected) return;
    video.src = url;
    video.currentTime = from;
  });
  document.body.append(video);
  return video;
}

function discard(element: HTMLElement): void {
  if (element instanceof HTMLVideoElement) {
    element.pause();
    element.removeAttribute("src");
    element.load();
  }
  element.remove();
}

/** Films loaded and waiting at their first frame, by file and place. */
const ready = new Map<string, HTMLVideoElement | HTMLImageElement>();
const keyOf = (file: string, from: number) => `${from.toFixed(3)} ${file}`;

function take(file: string, from: number): HTMLVideoElement | HTMLImageElement {
  const key = keyOf(file, from);
  const element = ready.get(key);
  ready.delete(key);
  return element ?? load(file, from);
}

let top = 1;
const lateness: number[] = [];

class Layer {
  private showing: HTMLVideoElement | HTMLImageElement;
  /** Waiting at the place the film will jump to next. */
  private spare: { element: HTMLVideoElement; to: number } | null = null;
  private plan: Segment[];
  private opacity: { from: number; to: number; at: number; frames: number; curve: Curve };
  private stopped: { at: number; fade: number } | null = null;
  private rests: number | null = null;
  private shift = 0;
  private after = 0;
  readonly start: Extract<Picture, { do: "start" }>;

  constructor(start: Extract<Picture, { do: "start" }>) {
    this.start = start;
    this.plan = start.plan;
    this.opacity = { from: start.opacity, to: start.opacity, at: 0, frames: 0, curve: "linear" };
    this.showing = take(start.file, (start.plan[0]?.from ?? 0) / clock.rate);
    this.dress(this.showing);
  }

  private dress(element: HTMLElement): void {
    element.classList.toggle("fill", this.start.fit === "fill");
    element.style.zIndex = String(top++);
  }

  /** The layer's own time, which stands still while it is paused. */
  private own(now: number): number {
    return Math.min(now, this.rests ?? Infinity) - this.shift;
  }

  private level(own: number): number {
    const { from, to, at, frames, curve } = this.opacity;
    const t = frames > 0 ? Math.min(1, Math.max(0, (own - at) / frames)) : 1;
    return from + (to - from) * progress(curve, t);
  }

  change(picture: Picture): void {
    switch (picture.do) {
      case "fade": {
        const at = this.own(picture.at);
        const from = this.level(at);
        const to = Math.min(1, Math.max(0, picture.relative ? from + picture.to : picture.to));
        this.opacity = { from, to, at, frames: picture.frames, curve: picture.curve };
        break;
      }
      case "splice":
        this.plan = splice(this.plan, picture.after, picture.plan);
        break;
      case "pause":
        this.rests ??= picture.at + DECLICK;
        break;
      case "resume":
        if (this.rests !== null) this.shift += Math.max(0, picture.at - this.rests);
        this.rests = null;
        break;
      case "stop":
        this.stopped = { at: this.own(picture.at), fade: picture.fade };
        break;
    }
  }

  /** False once it is over. */
  draw(now: number): boolean {
    const own = this.own(now);
    const played = own - this.start.at;
    const { stopped } = this;
    if (stopped && (own >= stopped.at + stopped.fade || stopped.at < this.start.at)) return false;
    if (played < 0) return true;
    const place = where(this.plan, played);
    if (!place) return false;

    const left = lengthOf(this.plan) - played;
    const { fade_in, fade_out } = this.start;
    let level = this.level(own);
    if (fade_in > 0) level *= Math.min(1, played / fade_in);
    if (fade_out > 0) level *= Math.min(1, left / fade_out);
    if (stopped && stopped.fade > 0) level *= 1 - (own - stopped.at) / stopped.fade;

    if (this.showing instanceof HTMLVideoElement) this.follow(place, played, this.rests !== null && now >= this.rests);
    this.showing.style.opacity = level.toFixed(4);
    return true;
  }

  private follow(place: NonNullable<ReturnType<typeof where>>, played: number, resting: boolean): void {
    const wanted = place.frame / clock.rate;
    if (this.after > 0 && played >= this.after && this.spare) {
      const old = this.showing as HTMLVideoElement;
      this.showing = this.spare.element;
      this.dress(this.showing);
      old.style.opacity = "0";
      old.pause();
      this.spare = { element: old, to: -1 };
    }
    this.after = place.jump?.after ?? 0;
    if (place.jump) {
      const to = place.jump.to / clock.rate;
      this.spare ??= { element: load(this.start.file, to) as HTMLVideoElement, to };
      if (this.spare.to !== to) {
        this.spare.element.currentTime = to;
        this.spare.to = to;
      }
    } else if (this.spare) {
      discard(this.spare.element);
      this.spare = null;
    }

    const film = this.showing as HTMLVideoElement;
    if (resting) {
      if (!film.paused) film.pause();
      return;
    }
    waiting.delete(film);
    if (film.paused) void film.play().catch(() => undefined);
    if (film.seeking || film.readyState < 2) return;
    const late = wanted - film.currentTime;
    lateness.push(late);
    if (Math.abs(late) > 0.25) {
      film.currentTime = wanted;
      return;
    }
    // A change of speed itself costs about 70 ms, so a small error is better left alone.
    if (film.playbackRate !== 1) {
      const caughtUp = film.playbackRate > 1 ? late <= 0.005 : late >= -0.005;
      if (caughtUp) film.playbackRate = 1;
    } else if (Math.abs(late) > 0.1) {
      film.playbackRate = late > 0 ? 1.1 : 0.9;
    }
  }

  end(): void {
    discard(this.showing);
    if (this.spare) discard(this.spare.element);
  }
}

const layers = new Map<number, Layer>();

let drawn = 0;

function draw(): void {
  drawn = performance.now();
  const now = frameNow();
  for (const [voice, layer] of layers) {
    if (layer.draw(now)) continue;
    layer.end();
    layers.delete(voice);
  }
}

function everyFrame(): void {
  draw();
  requestAnimationFrame(everyFrame);
}
everyFrame();
// The system stops the frames of a window it thinks nobody can see, and a film must not stop too.
setInterval(() => performance.now() - drawn > 50 && draw(), 20);

interface Cue {
  id: number;
  type: string;
  file?: string | null;
  from?: number;
  cues?: Cue[];
}

const films = new Map<number, { file: string; from: number }>();
let coming = "";

/** Loads what GO will show next, and lets go of what it will not. */
function prepare(cues: number[]): void {
  if (coming === cues.join()) return;
  coming = cues.join();
  const wanted = new Set<string>();
  for (const cue of cues) {
    const film = films.get(cue);
    if (!film) continue;
    const key = keyOf(film.file, film.from);
    wanted.add(key);
    if (!ready.has(key)) ready.set(key, load(film.file, film.from));
  }
  for (const [key, element] of ready) {
    if (wanted.has(key)) continue;
    discard(element);
    ready.delete(key);
  }
}

// The plain `listen` would also hear what is meant for the other window.
const here = getCurrentWebviewWindow();

void here.listen<{ show: { lists: { cues: Cue[] }[] } }>("document", ({ payload }) => {
  films.clear();
  const visit = (cue: Cue) => {
    if (cue.type === "video" && cue.file) films.set(cue.id, { file: cue.file, from: cue.from ?? 0 });
    cue.cues?.forEach(visit);
  };
  payload.show.lists.forEach((l) => l.cues.forEach(visit));
  coming = "";
});

void here.listen<Message>("show", ({ payload }) => {
  if (payload.event === "status") {
    const { list, playheads, next } = payload.status;
    const standingBy = playheads[list];
    prepare([...(standingBy ? [standingBy] : []), ...next.map((n) => n.cue)]);
    return;
  }
  clock = payload.clock;
  if (payload.event === "clock") {
    void emit("sync", { hidden: document.hidden, late: lateness.splice(0) });
    return;
  }
  const { voice, picture } = payload;
  if (picture.do === "start") layers.set(voice, new Layer(picture));
  else layers.get(voice)?.change(picture);
});

void emit("screen_ready");
