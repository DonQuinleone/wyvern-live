<script lang="ts">
  import { desk } from "../lib/desk.svelte.ts";
  import { onDrop } from "../lib/link.ts";
  import { prefs } from "../lib/prefs.svelte.ts";
  import type { Cue, Run, Spot } from "../lib/types.ts";
  import { bracket, does, isStepThrough, length, MODES, nameOf, starts, time, type Place } from "../lib/words.ts";
  import Icon from "./Icon.svelte";

  let { narrow }: { narrow: boolean } = $props();

  type Aim = { to: Spot; row: number; into: boolean };

  let box: HTMLElement;
  let aim = $state.raw<Aim | null>(null);
  let drag: { x: number; y: number; moving: boolean } | null = null;

  const BRACKET = { "": "", first: "a", middle: "m", last: "z" };
  let three = $derived(prefs.waits === "three" && !desk.locked && !narrow);
  let active = $derived(desk.selected.at(-1));

  $effect(() => {
    if (active !== undefined) document.getElementById(`cue-${active}`)?.scrollIntoView({ block: "nearest" });
  });
  $effect(() => {
    if (desk.standingBy !== null) document.getElementById(`cue-${desk.standingBy}`)?.scrollIntoView({ block: "nearest" });
  });

  const part = (run: Run) => (run.left === null ? 1 : run.elapsed / (run.elapsed + run.left || 1));

  function remaining(run: Run): string {
    if (run.state === "waiting") return time(-Math.abs(run.elapsed));
    return run.left === null ? "∞" : time(-run.left);
  }

  const wait = (seconds: number) => (seconds > 0 ? time(seconds) : "");

  function follows(place: Place): "continue" | "follow" | null {
    if (!place.next || isStepThrough(place.cue) || place.next.start === "go") return null;
    return place.next.start === "with" ? "continue" : "follow";
  }

  /** Where something let go at this height would land. */
  function aimAt(y: number): Aim | null {
    const list = desk.list?.id;
    if (list === undefined) return null;
    const rows = [...box.querySelectorAll<HTMLElement>("[data-row]")];
    const row = rows.findIndex((r) => y < r.getBoundingClientRect().bottom);
    if (row < 0) return { to: { list, group: null, before: null }, row: rows.length, into: false };
    const { top, height } = rows[row]!.getBoundingClientRect();
    const at = (y - top) / height;
    const { cue, group, next } = desk.rows[row]!;
    if (cue.type === "group" && at > 0.25) {
      if (!desk.open.has(cue.id) && at < 0.75) return { to: { list, group: cue.id, before: null }, row, into: true };
      if (desk.open.has(cue.id)) return { to: { list, group: cue.id, before: cue.cues[0]?.id ?? null }, row: row + 1, into: false };
    }
    if (at < 0.5) return { to: { list, group: group?.id ?? null, before: cue.id }, row, into: false };
    return { to: { list, group: group?.id ?? null, before: next?.id ?? null }, row: row + 1, into: false };
  }

  onDrop((files, y, dropped) => {
    aim = files && !desk.locked ? aimAt(y) : null;
    if (!dropped || !files || !aim) return;
    void desk.addFiles(files, aim.to);
    aim = null;
  });

  function press(event: PointerEvent, cue: Cue): void {
    if (event.button !== 0 || (event.target as Element).closest("button")) return;
    const how = event.shiftKey ? "range" : event.metaKey || event.ctrlKey ? "toggle" : "only";
    // One of several stays with them, in case they are about to be dragged.
    if (how !== "only" || !desk.selected.includes(cue.id)) desk.select(cue.id, how);
    if (!desk.locked && how === "only") drag = { x: event.clientX, y: event.clientY, moving: false };
  }

  function moved(event: PointerEvent): void {
    if (!drag) return;
    drag.moving ||= Math.hypot(event.clientX - drag.x, event.clientY - drag.y) > 5;
    if (drag.moving) aim = aimAt(event.clientY);
  }

  function released(cue?: Cue): void {
    if (drag?.moving && aim) desk.move(aim.to);
    else if (drag && cue) desk.select(cue.id);
    drag = aim = null;
  }
</script>

<svelte:window onpointermove={moved} onpointerup={() => released()} onpointercancel={() => (drag = aim = null)} />

<div class="list" role="treegrid" tabindex="0" id="cues" aria-label={desk.list?.name} aria-multiselectable="true" aria-activedescendant={active === undefined ? undefined : `cue-${active}`} bind:this={box}>
  <div class="cols" role="row">
    <span role="columnheader"><span class="sr">Standing by</span></span>
    <span role="columnheader" style="text-align: right">No.</span>
    <span role="columnheader"><span class="sr">Kind</span></span>
    <span role="columnheader">Name</span>
    {#if !desk.locked}<span role="columnheader">Does</span>{/if}
    {#if three}
      <span role="columnheader" style="text-align: right">Pre-wait</span>
      <span role="columnheader" style="text-align: right">Length</span>
      <span role="columnheader" style="text-align: right">Post-wait</span>
      <span role="columnheader"><span class="sr">Continue</span></span>
    {:else}
      <span role="columnheader">Starts</span>
      <span role="columnheader" style="text-align: right">Length</span>
    {/if}
  </div>
  {#each desk.rows as place, i (place.cue.id)}
    {const { cue } = $derived(place)}
    {const run = $derived(desk.runs.get(cue.id))}
    {const next = $derived(desk.standingBy === cue.id)}
    {const problem = $derived(desk.problems.get(cue.id))}
    {const start = $derived(starts(place, desk.places))}
    {const off = $derived(!(desk.status?.arming[cue.id] ?? cue.armed))}
    {const running = $derived(run ? remaining(run) : length(desk.document?.lengths[cue.id]))}
    <!-- The keys are the window's, wherever the focus is. -->
    <!-- svelte-ignore a11y_click_events_have_key_events -->
    <div
      class={["cue", { run, paused: run?.state === "paused", next, off, sel: desk.selected.includes(cue.id), drop: aim?.row === i && !aim.into, into: aim?.row === i && aim.into }]}
      style:--depth={place.depth}
      role="row"
      tabindex="-1"
      id="cue-{cue.id}"
      data-row
      aria-level={place.depth + 1}
      aria-selected={desk.selected.includes(cue.id)}
      aria-expanded={cue.type === "group" ? desk.open.has(cue.id) : undefined}
      onpointerdown={(e) => press(e, cue)}
      onmousedown={(e) => (e.preventDefault(), box.focus())}
      onpointerup={() => released(cue)}
      ondblclick={() => desk.standBy(cue.id)}
    >
      <div class="br {BRACKET[bracket(place)]}" role="gridcell">
        {#if next}<svg class="ph" viewBox="0 0 24 24" role="img" aria-label="Standing by"><path d="M5 3v18l16-9z" /></svg>{/if}
        <button class="ready" tabindex="-1" aria-label="Stand by" onclick={() => desk.standBy(cue.id)}></button>
      </div>
      <div class="no" role="gridcell">{cue.number}</div>
      <div class="icon" role="gridcell" title={off ? "Disarmed" : undefined}><Icon shape={cue.type} /></div>
      <div class="nm" role="gridcell">
        {#if cue.type === "group"}
          <button class="tw" tabindex="-1" aria-label={desk.open.has(cue.id) ? "Close" : "Open"} onclick={() => desk.toggle(cue.id)}><Icon shape={desk.open.has(cue.id) ? "down" : "right"} /></button>
        {/if}{nameOf(cue, desk.places)}{#if cue.type === "group"}<span class="mode">{MODES[cue.mode]}</span>{/if}{#if off}<span class="sr">Disarmed</span>{/if}
      </div>
      {#if !desk.locked}<div class={["does", { bad: problem }]} role="gridcell">{problem ?? does(cue, desk.places)}</div>{/if}
      {#if three}
        <div class="n" role="gridcell">{wait(cue.delay)}</div>
        <div class="len" role="gridcell">{running}</div>
        <div class="n" role="gridcell">{wait(place.next?.gap ?? 0)}</div>
        <div class="ct" role="gridcell">
          {#if follows(place)}<Icon shape={follows(place)!} /><span class="sr">{follows(place) === "continue" ? "Auto-continue" : "Auto-follow"}</span>{/if}
        </div>
      {:else}
        <div class="st" role="gridcell">{start.how}{#if start.wait > 0}{" "}<span class="mono">+{start.wait < 60 ? start.wait.toFixed(1) : time(start.wait)}</span>{/if}</div>
        <div class="len" role="gridcell">{running}</div>
      {/if}
      {#if run && run.state !== "waiting"}<div class="bar" style:width="{part(run) * 100}%"></div>{/if}
    </div>
  {/each}
  <div class={["end", { drop: aim?.row === desk.rows.length }]}></div>
</div>
