<script lang="ts">
  import { desk } from "../lib/desk.svelte.ts";
  import type { Cue, GroupKind, GroupMode } from "../lib/types.ts";
  import { MODES, nameOf } from "../lib/words.ts";
  import Pick from "./Pick.svelte";
  import Row from "./Row.svelte";
  import Seconds from "./Seconds.svelte";
  import Toggle from "./Toggle.svelte";

  let { cue }: { cue: Cue & GroupKind } = $props();

  const lasts = (inside: Cue) => {
    const length = desk.document?.lengths[inside.id];
    return typeof length === "object" ? length.seconds : null;
  };
  let whole = $derived(Math.max(1, ...cue.cues.map((c) => c.delay + (lasts(c) ?? 0))) * 1.02);

  let held: { cue: Cue; x: number; delay: number; moved: boolean } | null = null;

  function hold(event: PointerEvent & { currentTarget: HTMLElement }, inside: Cue): void {
    held = { cue: inside, x: event.clientX, delay: inside.delay, moved: false };
    event.currentTarget.setPointerCapture(event.pointerId);
  }

  function drag(event: PointerEvent & { currentTarget: HTMLElement }): void {
    if (!held || desk.locked) return;
    const by = event.clientX - held.x;
    held.moved ||= Math.abs(by) > 3;
    if (!held.moved) return;
    const delay = held.delay + (by / event.currentTarget.parentElement!.clientWidth) * whole;
    desk.change(held.cue, { delay: Math.max(0, Number(delay.toFixed(1))) });
  }

  function key(event: KeyboardEvent, inside: Cue): void {
    const by = { ArrowLeft: -1, ArrowRight: 1 }[event.key];
    if (!by) return;
    event.preventDefault();
    event.stopPropagation();
    desk.change(inside, { delay: Math.max(0, Number((inside.delay + by * (event.altKey ? 0.01 : 0.1)).toFixed(2))) });
  }
</script>

<div class="sec">
  <h2>Cues inside</h2>
  <Row name="Play">
    <Pick label="Play" value={cue.mode} options={Object.entries(MODES).map(([value, text]) => ({ value: value as GroupMode, text }))} change={(mode) => mode && desk.change(cue, { mode })} />
  </Row>
  {#if cue.mode === "playlist"}
    <Row name="Order">
      <div class="pair">
        <Toggle text="Repeat" on={cue.repeat} change={(repeat) => desk.change(cue, { repeat })} />
        <Toggle text="Shuffle" on={cue.shuffle} change={(shuffle) => desk.change(cue, { shuffle })} />
      </div>
    </Row>
    <Row name="Crossfade"><Seconds label="Crossfade" value={cue.crossfade} change={(crossfade) => desk.change(cue, { crossfade })} /></Row>
  {:else if cue.mode === "timeline" && cue.cues.length}
    <div class="tl" role="group" aria-label="Timeline">
      {#each cue.cues as inside (inside.id)}
        <div class="r">
          <button
            style:left="{(inside.delay / whole) * 100}%"
            style:width="{((lasts(inside) ?? whole - inside.delay) / whole) * 100}%"
            title={nameOf(inside, desk.places)}
            aria-label="{nameOf(inside, desk.places)}, {inside.delay} s"
            onpointerdown={(e) => hold(e, inside)}
            onpointermove={drag}
            onpointercancel={() => (held = null)}
            onclick={() => { if (!held?.moved) desk.reveal(inside.id); held = null; }}
            onkeydown={(e) => key(e, inside)}>{inside.number} {nameOf(inside, desk.places)}</button>
        </div>
      {/each}
    </div>
  {/if}
</div>
