<script lang="ts">
  import { desk } from "../lib/desk.svelte.ts";
  import { prefs } from "../lib/prefs.svelte.ts";
  import type { StartOn } from "../lib/types.ts";
  import { followsNeighbours, isStepThrough, short, starts, startsOn, type Place } from "../lib/words.ts";
  import Choice from "./Choice.svelte";
  import Pick from "./Pick.svelte";
  import Row from "./Row.svelte";
  import Seconds from "./Seconds.svelte";
  import Toggle from "./Toggle.svelte";
  import Triggers from "./Triggers.svelte";

  let { place }: { place: Place } = $props();

  let { cue, previous, next } = $derived(place);
  let free = $derived(followsNeighbours(place));
  let before = $derived(previous && !isStepThrough(previous) ? short(previous, desk.places) : null);
  let followed = $derived(free && next && !isStepThrough(cue) ? next : null);

  const CONTINUE: { value: StartOn; text: string }[] = [
    { value: "go", text: "Do not continue" },
    { value: "with", text: "Auto-continue" },
    { value: "after", text: "Auto-follow" },
  ];
  const AGAIN = [
    { value: "ignore" as const, text: "Carry on" },
    { value: "restart" as const, text: "Restart" },
    { value: "stop" as const, text: "Stop" },
  ];
</script>

<div class="sec">
  <h2>Starts</h2>
  {#if !free}
    <Row name="When"><span class="static">{starts(place, desk.places).how}</span></Row>
  {:else if prefs.waits === "one"}
    <Row name="When">
      <Choice
        label="When"
        value={startsOn(place)}
        options={[
          { value: "go", text: "On GO" },
          ...(before === null ? [] : [{ value: "with" as const, text: `With ${before}` }, { value: "after" as const, text: `After ${before}` }]),
        ]}
        change={(start: StartOn) => desk.change(cue, { start })}
      />
    </Row>
  {/if}
  {#if prefs.waits === "one" || !free}
    <Row name="Delay"><Seconds label="Delay" value={cue.delay + (startsOn(place) === "go" ? 0 : (cue.gap ?? 0))} change={(delay) => desk.change(cue, { delay, gap: 0 }, "delay")} /></Row>
  {:else}
    <Row name="Pre-wait"><Seconds label="Pre-wait" value={cue.delay} change={(delay) => desk.change(cue, { delay })} /></Row>
    <Row name="Post-wait"><Seconds label="Post-wait" value={followed?.gap ?? 0} disabled={!followed} change={(gap) => followed && desk.change(followed, { gap })} /></Row>
    <Row name="Continue">
      <Pick
        label="Continue"
        value={followed?.start ?? "go"}
        options={CONTINUE.slice(0, followed ? 3 : 1)}
        change={(start) => followed && start && desk.change(followed, { start })}
      />
    </Row>
  {/if}
  <Row name="Also by" tall><Triggers triggers={cue.triggers ?? []} change={(triggers) => desk.change(cue, { triggers })} /></Row>
  <Row name="If running"><Pick label="If running" value={cue.again} options={AGAIN} change={(again) => again && desk.change(cue, { again })} /></Row>
  <Row name="Armed"><Toggle text="Armed" quiet on={cue.armed} change={(armed) => desk.change(cue, { armed })} /></Row>
</div>
