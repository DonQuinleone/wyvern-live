<script lang="ts">
  import { desk } from "../lib/desk.svelte.ts";
  import { call } from "../lib/link.ts";
  import type { Run } from "../lib/types.ts";
  import { nameOf, SILENCE, time } from "../lib/words.ts";
  import Icon from "./Icon.svelte";

  /** `big` is for show mode, beside the outputs. */
  let { big = false }: { big?: boolean } = $props();

  let runs = $derived((desk.status?.runs ?? []).flatMap((run) => {
    const cue = desk.places.get(run.cue)?.cue;
    return cue ? [{ run, cue, name: nameOf(cue, desk.places) }] : [];
  }));

  const left = (run: Run) => (run.state === "waiting" ? time(-Math.abs(run.elapsed)) : run.left === null ? "∞" : time(-run.left));
  const part = (run: Run) => (run.state === "waiting" ? 0 : run.left === null ? 1 : run.elapsed / (run.elapsed + run.left || 1));
  const decibels = (peak: number) => (peak > 0 ? Math.max(SILENCE, 20 * Math.log10(peak)) : SILENCE);
</script>

{#snippet track(run: Run)}
  <div class="track"><i style:width="{part(run) * 100}%" style:opacity={run.left === null ? 0.45 : 1}></i></div>
{/snippet}

{#snippet acts(run: Run, name: string)}
  {const paused = $derived(run.state === "paused")}
  <span class="acts">
    <button class="ib" aria-label="{paused ? 'Resume' : 'Pause'} {name}" title={paused ? "Resume" : "Pause"} onclick={() => void call(paused ? "resume" : "pause", { cue: run.cue })}><Icon shape={paused ? "play" : "pause"} /></button>
    <button class="ib" aria-label="Stop {name}" title="Stop" onclick={() => void call("stop", { cue: run.cue })}><Icon shape="stop" /></button>
  </span>
{/snippet}

{#if big}
  <aside class="side" aria-label="Running">
    <h2>Running</h2>
    {#each runs as { run, name } (run.run)}
      <div class="big"><b>{name}</b><span class="mono t">{left(run)}</span>{@render acts(run, name)}{@render track(run)}</div>
    {/each}
    <h2>Outputs</h2>
    <div class="outs">
      {#each desk.show?.audio.outputs ?? [] as output, i (i)}
        {const db = $derived(decibels(desk.status?.meters[i] ?? 0))}
        <div>
          <span>{output.name}</span>
          <div class="track"><i style:width="{(1 - db / SILENCE) * 100}%"></i></div>
          <span class="mono">{db <= SILENCE ? "−∞" : db.toFixed(0).replace("-", "−")}</span>
        </div>
      {/each}
    </div>
  </aside>
{:else}
  <section class="running" aria-label="Running">
    <h2>Running</h2>
    {#each runs as { run, cue, name } (run.run)}
      <div class="rc">
        <span class="no">{cue.number}</span><span>{name}</span>{@render track(run)}
        <span class="mono" style="text-align: right">{run.state === "waiting" ? "" : time(run.elapsed)}</span><span class="left-t">{left(run)}</span>{@render acts(run, name)}
      </div>
    {/each}
  </section>
{/if}
