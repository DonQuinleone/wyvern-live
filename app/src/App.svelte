<script lang="ts">
  import CueList from "./components/CueList.svelte";
  import Inspector from "./components/Inspector.svelte";
  import Questions from "./components/Questions.svelte";
  import Runs from "./components/Runs.svelte";
  import Stage from "./components/Stage.svelte";
  import Tabs from "./components/Tabs.svelte";
  import TopBar from "./components/TopBar.svelte";
  import { desk } from "./lib/desk.svelte.ts";
  import { cuesOn, keyOf } from "./lib/keys.ts";
  import { inApp, onMenu, setTitle } from "./lib/link.ts";
  import { followPrefs, prefs, resize } from "./lib/prefs.svelte.ts";

  let width = $state(innerWidth);
  let narrow = $derived(width / ((14 * prefs.size) / 100) < 78);

  void desk.begin();
  followPrefs();
  $effect(() => setTitle(desk.name));

  const mac = navigator.userAgent.includes("Mac");
  const inField = (at: EventTarget | null) => at instanceof HTMLElement && at.matches("input:not([type=checkbox], [type=radio], [type=range]), textarea");

  function select(by: number, extend: boolean): void {
    const ids = desk.rows.map((p) => p.cue.id);
    const now = ids.indexOf(desk.selected.at(-1) ?? desk.standingBy ?? -1);
    const next = ids[Math.min(ids.length - 1, Math.max(0, now + (now < 0 && by > 0 ? 1 : by)))];
    if (next !== undefined) desk.select(next, extend ? "range" : "only");
  }

  const commands: Record<string, () => unknown> = {
    new: desk.newShow,
    open: () => desk.openShow(),
    save: () => desk.save(),
    save_as: () => desk.save(true),
    quit: desk.quit,
    undo: desk.undo,
    redo: desk.redo,
    duplicate: () => desk.selected.length && desk.duplicate(),
    group: () => desk.group(),
    ungroup: () => desk.ungroup(),
    renumber: () => desk.selected.length && (desk.asking = "renumber"),
    find: () => (desk.search ??= ""),
    lock: () => desk.lock(!desk.locked),
    larger: () => resize(1),
    smaller: () => resize(-1),
    usual_size: () => resize(0),
    settings: () => (desk.asking = "settings"),
  };
  const editing = ["duplicate", "group", "ungroup", "renumber"];

  onMenu((item) => {
    const at = document.activeElement;
    if ((item === "undo" || item === "redo") && inField(at)) return document.execCommand(item);
    if ((desk.asking && item !== "quit") || (desk.locked && editing.includes(item))) return;
    commands[item]?.();
  });

  function key(event: KeyboardEvent): void {
    if (desk.asking) return;
    const typing = inField(event.target);
    if (event.key === "Escape") return desk.control("stop_all");
    if (typing || event.metaKey || event.ctrlKey) return;
    const choosing = event.target instanceof HTMLElement && event.target.matches("select, input, .handle, .tl button");
    const act = (work: () => unknown) => {
      event.preventDefault();
      work();
    };
    if (event.key === " ") return act(() => event.repeat || desk.control("go"));
    if (event.altKey) {
      if (event.key === "ArrowUp") act(() => desk.nudge(-1));
      if (event.key === "ArrowDown") act(() => desk.nudge(1));
      return;
    }
    if (choosing && event.key.startsWith("Arrow")) return;
    const last = desk.selected.at(-1);
    const place = last === undefined ? undefined : desk.places.get(last);
    const onList = event.target === document.body || (event.target as HTMLElement).closest("#cues") !== null;
    switch (event.key) {
      case "ArrowUp":
        return act(() => select(-1, event.shiftKey));
      case "ArrowDown":
        return act(() => select(1, event.shiftKey));
      case "Home":
        return act(() => select(-Infinity, event.shiftKey));
      case "End":
        return act(() => select(Infinity, event.shiftKey));
      case "ArrowRight":
        if (place?.cue.type === "group" && !desk.open.has(place.cue.id)) act(() => desk.toggle(place.cue.id));
        return;
      case "ArrowLeft":
        if (place?.cue.type === "group" && desk.open.has(place.cue.id)) act(() => desk.toggle(place.cue.id));
        else if (place?.group) act(() => desk.select(place.group!.id));
        return;
      case "Enter":
        // Elsewhere it presses the button that has the focus.
        if (event.target instanceof HTMLInputElement) return act(() => (event.target as HTMLInputElement).click());
        if (onList && last !== undefined) act(() => desk.standBy(last));
        return;
      case "Delete":
      case "Backspace":
        if (onList) act(() => desk.delete());
        return;
      case "p":
        return act(() => desk.control(desk.status?.runs.some((r) => r.state === "playing") ? "pause_all" : "resume_all"));
      case "v":
        return act(() => desk.preview());
    }
    const pressed = keyOf(event);
    const cues = pressed && !event.repeat && desk.show ? cuesOn(desk.show, pressed) : [];
    if (cues.length) act(() => cues.forEach((c) => desk.start(c.id)));
  }
</script>

<svelte:window bind:innerWidth={width} onkeydown={key} onkeyup={(e) => e.key === " " && !inField(e.target) && !desk.asking && e.preventDefault()} />

{#if desk.show}
  <div class={["app", { mac: mac && inApp, narrow, show: desk.locked, three: prefs.waits === "three" && !desk.locked && !narrow, inspecting: desk.inspecting && !desk.locked }]}>
    <TopBar {narrow} />
    <Stage />
    <main class="body">
      <div class="left">
        <Tabs />
        <CueList {narrow} />
        {#if !desk.locked}<Runs />{/if}
      </div>
      {#if desk.locked}<Runs big />{:else}<Inspector />{/if}
    </main>
  </div>
  <Questions />
{/if}
<div role="status">{#if desk.notice}<div class="toast">{desk.notice}</div>{/if}</div>
