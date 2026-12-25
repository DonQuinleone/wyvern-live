import { askForMedia, askForShow, askWhereToSave, call, hear, leave, namedShow } from "./link.ts";
import { measure } from "./measure.ts";
import type { Control, Cue, Document, Id, Kind, KindName, Run, Settings, Show, Spot, Status } from "./types.ts";
import { fileName, places, type Place } from "./words.ts";

function replace(show: Show, cue: Cue): Show {
  const visit = (cues: Cue[]): Cue[] =>
    cues.map((c) => (c.id === cue.id ? cue : c.type === "group" ? { ...c, cues: visit(c.cues) } : c));
  return { ...show, lists: show.lists.map((l) => ({ ...l, cues: visit(l.cues) })) };
}

class Desk {
  document = $state.raw<Document | null>(null);
  status = $state.raw<Status | null>(null);
  notice = $state("");
  selected = $state.raw<Id[]>([]);
  open = $state.raw<ReadonlySet<Id>>(new Set());
  search = $state<string | null>(null);
  /** The inspector, where there is no room for it beside the list. */
  inspecting = $state(false);
  asking = $state.raw<"settings" | "renumber" | "recover" | { why: "running" | "unsaved"; then: () => void } | null>(null);

  show = $derived(this.document?.show ?? null);
  locked = $derived(this.document?.locked ?? false);
  places = $derived(this.show ? places(this.show) : new Map<Id, Place>());
  list = $derived(this.show?.lists.find((l) => l.id === this.status?.list) ?? this.show?.lists[0] ?? null);
  standingBy = $derived(this.list ? (this.status?.playheads[this.list.id] ?? null) : null);
  problems = $derived(new Map(this.document?.problems.map((p) => [p.cue, p.text])));
  runs = $derived.by(() => {
    const runs = new Map<Id, Run>();
    // The latest playing of a cue is the one to show on its row.
    for (const run of this.status?.runs ?? []) runs.set(run.cue, run);
    return runs;
  });
  /** The one cue the inspector is about. */
  cue = $derived(this.selected.length === 1 ? (this.places.get(this.selected[0]!) ?? null) : null);
  name = $derived(this.document?.path ? fileName(this.document.path).replace(/\.wyvernlive$/, "") : "Untitled");

  /** The cues on screen, in order. */
  rows = $derived.by(() => {
    const rows: Place[] = [];
    const wanted = this.search?.toLowerCase();
    const visit = (cues: Cue[]) => {
      for (const cue of cues) {
        const place = this.places.get(cue.id)!;
        const text = `${cue.number} ${cue.name} ${"file" in cue && cue.file ? fileName(cue.file) : ""} ${cue.notes ?? ""}`;
        if (!wanted || text.toLowerCase().includes(wanted)) rows.push(place);
        if (cue.type === "group" && (wanted || this.open.has(cue.id))) visit(cue.cues);
      }
    };
    visit(this.list?.cues ?? []);
    return rows;
  });

  private measured = new Set<string>();
  private editing = 0;
  private skipped = false;
  private noticeTimer = 0;

  async begin(): Promise<void> {
    await hear((message) => {
      if (message.event === "status") this.follow(message.status);
      else if (message.event === "document") this.take(message.document);
      else this.say(message.text);
    });
    const named = await namedShow();
    if (named) await this.try(call("open", { path: named }));
    else if (await call<boolean>("can_recover")) this.asking = "recover";
    this.take(await call<Document>("document"));
  }

  say(text: string): void {
    this.notice = text;
    clearTimeout(this.noticeTimer);
    this.noticeTimer = window.setTimeout(() => (this.notice = ""), 8000);
  }

  private async try<T>(work: Promise<T>): Promise<T | undefined> {
    try {
      return await work;
    } catch (why) {
      this.say(String(why));
      return undefined;
    }
  }

  private follow(status: Status): void {
    const before = this.standingBy;
    this.status = status;
    const { standingBy } = this;
    if (standingBy === null || standingBy === before) return;
    // A group opens when GO steps into it.
    for (let group = this.places.get(standingBy)?.group; group; group = this.places.get(group.id)?.group) {
      if (!this.open.has(group.id)) this.open = new Set([...this.open, group.id]);
    }
  }

  private take(document: Document): void {
    // An answer to an earlier edit would undo what has been typed since.
    if (this.editing > 1 && this.document) {
      this.skipped = true;
      this.document = { ...document, show: this.document.show };
    } else {
      this.document = document;
    }
    const known = this.places;
    if (this.selected.some((id) => !known.has(id))) this.selected = this.selected.filter((id) => known.has(id));
    for (const file of document.to_measure) {
      if (this.measured.has(file)) continue;
      this.measured.add(file);
      void measure(file).then((seconds) => call("measured", { file, seconds }));
    }
  }

  async edit(edit: { do: string } & Record<string, unknown>, merge: string | null = null): Promise<Id[]> {
    this.editing += 1;
    const chosen = await this.try(call<Id[]>("edit", { edit, merge }));
    this.editing -= 1;
    if (this.editing === 0 && (this.skipped || chosen === undefined)) {
      this.skipped = false;
      this.take(await call<Document>("document"));
    }
    return chosen ?? [];
  }

  /** Changes part of a cue. Changes that share a `merge` in quick succession are undone as one. */
  change<K extends Cue>(cue: K, part: Partial<K>, merge = Object.keys(part).join()): void {
    if (!this.document || this.locked) return;
    const now = this.places.get(cue.id)?.cue ?? cue;
    const changed = { ...now, ...part } as Cue;
    this.document = { ...this.document, show: replace(this.document.show, changed) };
    void this.edit({ do: "cues", cues: [changed] }, `${cue.id} ${merge}`);
  }

  changeAll(part: (cue: Cue) => Partial<Cue>): void {
    const cues = this.selected.map((id) => this.places.get(id)!.cue);
    void this.edit({ do: "cues", cues: cues.map((c) => ({ ...c, ...part(c) })) });
  }

  settings(part: Partial<Settings>, merge = Object.keys(part).join()): void {
    if (!this.document || this.locked) return;
    const show = { ...this.document.show, ...part };
    this.document = { ...this.document, show };
    const { audio, video, stop_time, go_guard, osc, midi } = show;
    void this.edit({ do: "settings", audio, video, stop_time, go_guard, osc, midi }, `settings ${merge}`);
  }

  control(control: Control): void {
    void call("control", { control });
  }

  standBy(cue: Id | null): void {
    void call("stand_by", { cue });
  }

  /** Just after the last selected cue, or at the end. */
  private spot(): Spot {
    const list = this.list!.id;
    const last = this.rows.findLast((p) => this.selected.includes(p.cue.id));
    if (!last) return { list, group: null, before: null };
    if (last.cue.type === "group" && this.open.has(last.cue.id)) {
      return { list, group: last.cue.id, before: last.cue.cues[0]?.id ?? null };
    }
    return { list, group: last.group?.id ?? null, before: last.next?.id ?? null };
  }

  private async added(cues: Promise<Id[] | undefined>): Promise<void> {
    const chosen = await cues;
    if (chosen?.length) this.selected = chosen;
  }

  async add(kind: KindName): Promise<void> {
    if (this.locked) return;
    const spot = this.spot();
    if (kind === "audio" || kind === "video") {
      const files = await askForMedia(kind);
      if (files.length) await this.addFiles(files, spot);
      return;
    }
    const chosen = this.cue?.cue;
    const loud = chosen && ["audio", "video", "group"].includes(chosen.type);
    const target = loud ? chosen.id : null;
    const fresh: Record<Exclude<KindName, "audio" | "video">, Kind> = {
      fade: { type: "fade", target, over: 5, curve: "s", relative: false, main: -60, routes: [], opacity: null, stop: true },
      group: { type: "group", mode: "timeline", cues: [], repeat: false, shuffle: false, crossfade: 0 },
      start: { type: "start", target },
      stop: { type: "stop", target, over: 0 },
      pause: { type: "pause", target },
      leave: { type: "leave", target, stop: false },
      goto: { type: "goto", target: chosen?.id ?? null },
      arm: { type: "arm", target: chosen?.id ?? null },
      disarm: { type: "disarm", target: chosen?.id ?? null },
      wait: { type: "wait", seconds: 1 },
      memo: { type: "memo" },
      osc: { type: "osc", to: "127.0.0.1:53000", address: "/", args: [] },
      midi: { type: "midi", port: null, message: "program", channel: 1, message_number: 0, value: 127 },
    };
    await this.added(this.edit({ do: "add", cues: [fresh[kind]], to: spot }));
  }

  addFiles(files: string[], to: Spot): Promise<void> {
    return this.added(this.try(call<Id[]>("add_files", { files, to })));
  }

  async setFile(cue: Cue): Promise<void> {
    const [file] = await askForMedia(cue.type as "audio" | "video");
    if (file) await this.try(call("set_file", { cue: cue.id, file }));
  }

  async delete(): Promise<void> {
    if (!this.selected.length || this.locked) return;
    const next = this.rows.findLast((p) => this.selected.includes(p.cue.id))?.next;
    const cues = this.selected;
    await this.edit({ do: "delete", cues });
    this.selected = next && this.places.has(next.id) ? [next.id] : [];
  }

  duplicate(): Promise<void> {
    return this.added(this.edit({ do: "duplicate", cues: this.selected }));
  }

  async group(): Promise<void> {
    if (!this.selected.length) return this.add("group");
    await this.added(this.edit({ do: "group", cues: this.selected, mode: "timeline" }));
    this.open = new Set([...this.open, ...this.selected]);
  }

  ungroup(): Promise<void> {
    if (this.cue?.cue.type !== "group") return Promise.resolve();
    return this.added(this.edit({ do: "ungroup", cue: this.cue.cue.id }));
  }

  move(to: Spot): void {
    if (to.group !== null) this.open = new Set([...this.open, to.group]);
    void this.edit({ do: "move", cues: this.selected, to });
  }

  /** Moves the selected cues past the one above or below them. */
  nudge(by: -1 | 1): void {
    const mine = this.rows.filter((p) => this.selected.includes(p.cue.id));
    const edge = by < 0 ? mine[0] : mine.at(-1);
    if (!edge) return;
    const past = by < 0 ? edge.previous : edge.next;
    const group = edge.group;
    const list = this.list!.id;
    if (past) {
      const before = by < 0 ? past.id : (this.places.get(past.id)!.next?.id ?? null);
      this.move({ list, group: group?.id ?? null, before });
    } else if (group) {
      const outside = this.places.get(group.id)!;
      this.move({ list, group: outside.group?.id ?? null, before: by < 0 ? group.id : (outside.next?.id ?? null) });
    }
  }

  select(id: Id, how: "only" | "toggle" | "range" = "only"): void {
    const last = this.selected.at(-1);
    if (how === "toggle") {
      this.selected = this.selected.includes(id) ? this.selected.filter((s) => s !== id) : [...this.selected, id];
    } else if (how === "range" && this.selected.length) {
      const ids = this.rows.map((p) => p.cue.id);
      const anchor = this.selected[0]!;
      const [a, b] = [ids.indexOf(anchor), ids.indexOf(id)];
      const range = ids.slice(Math.min(a, b), Math.max(a, b) + 1);
      // The first stays the fixed end, and the last is the one that moves.
      this.selected = a <= b ? range : range.reverse();
    } else if (last !== id || this.selected.length > 1) {
      this.selected = [id];
    }
  }

  toggle(group: Id): void {
    const open = new Set(this.open);
    if (!open.delete(group)) open.add(group);
    this.open = open;
  }

  undo = () => this.try(call("undo"));
  redo = () => this.try(call("redo"));
  lock = (locked: boolean) => this.try(call("lock", { locked }));

  /** False when it was not saved after all. */
  async save(as = false): Promise<boolean> {
    let path: string | null = null;
    if (as || !this.document?.path) {
      path = await askWhereToSave(this.name);
      if (!path) return false;
    }
    return (await this.try(call("save", { path }))) !== undefined;
  }

  /** Asks about an unsaved show first. */
  /** Asks before cutting off a running show, and then before losing changes. */
  private leaving(then: () => void): void {
    const save = () => {
      if (this.document?.unsaved) this.asking = { why: "unsaved", then };
      else then();
    };
    if (this.status?.runs.length) this.asking = { why: "running", then: save };
    else save();
  }

  openShow(): void {
    this.leaving(async () => {
      const path = await askForShow();
      if (path) await this.try(call("open", { path }));
    });
  }

  newShow = () => this.leaving(() => void this.try(call("new")));
  quit = () => this.leaving(() => void leave());
  recover = () => this.try(call("recover"));
  forgetRecovery = () => this.try(call("forget_recovery"));

  removeOutput(output: number): void {
    void this.edit({ do: "remove_output", output });
  }

  start(cue: Id): void {
    void call("start", { cue });
  }

  preview(): void {
    if (this.cue) void call("preview", { cue: this.cue.cue.id });
  }

  /** Shows a cue wherever it is. */
  reveal(cue: Id): void {
    const list = this.show?.lists.find((l) => this.contains(l.cues, cue));
    if (list && list.id !== this.list?.id) void call("choose_list", { list: list.id });
    const open = new Set(this.open);
    for (let group = this.places.get(cue)?.group; group; group = this.places.get(group.id)?.group) open.add(group.id);
    this.open = open;
    this.selected = [cue];
  }

  private contains = (cues: Cue[], id: Id): boolean =>
    cues.some((c) => c.id === id || (c.type === "group" && this.contains(c.cues, id)));

  async addList(): Promise<void> {
    const [list] = await this.edit({ do: "add_list", name: `List ${this.show!.lists.length + 1}` });
    if (list !== undefined) this.chooseList(list);
    this.selected = [];
  }

  chooseList(list: Id): void {
    this.selected = [];
    void call("choose_list", { list });
  }
}

export const desk = new Desk();
