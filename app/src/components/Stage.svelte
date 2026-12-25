<script lang="ts">
  import { desk } from "../lib/desk.svelte.ts";
  import { nameOf, time } from "../lib/words.ts";

  let cue = $derived(desk.standingBy === null ? null : (desk.places.get(desk.standingBy)?.cue ?? null));
  let runs = $derived(desk.status?.runs ?? []);
  let held = $derived(runs.some((r) => r.state === "paused") && !runs.some((r) => r.state === "playing"));

  const offset = (at: number | null) => (at === null ? "Then" : `+${at < 60 ? at.toFixed(1) : time(at)}`);
</script>

<section class="stage" aria-label="Next">
  <button class="go" disabled={!cue} onclick={() => desk.control("go")}>GO</button>
  <div class="next" aria-live="polite">
    {#if cue}
      <h1>{#if cue.number}<span class="mono">{cue.number}</span>{/if}{nameOf(cue, desk.places)}</h1>
      {#if desk.locked && cue.notes}<p>{cue.notes}</p>{/if}
    {/if}
    <ul class="starts">
      {#each desk.status?.next ?? [] as next (next.cue)}
        {const place = $derived(desk.places.get(next.cue))}
        {#if place}<li><span class="mono">{offset(next.at)}</span>{nameOf(place.cue, desk.places)}</li>{/if}
      {/each}
    </ul>
  </div>
  <div class="trans">
    <button class="btn" disabled={!runs.length} onclick={() => desk.control(held ? "resume_all" : "pause_all")}>{held ? "Resume all" : "Pause all"}</button>
    <button class="btn stop" onclick={() => desk.control("stop_all")}>Stop all</button>
  </div>
</section>
