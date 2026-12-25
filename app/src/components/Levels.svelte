<script lang="ts">
  import { desk } from "../lib/desk.svelte.ts";
  import type { AudioKind, Cue, VideoKind } from "../lib/types.ts";
  import { channelNames, level, LOUDEST, readLevel, SILENCE } from "../lib/words.ts";
  import Field from "./Field.svelte";
  import Level from "./Level.svelte";

  let { cue }: { cue: Cue & (AudioKind | VideoKind) } = $props();

  let outputs = $derived(desk.show?.audio.outputs ?? []);
  let inputs = $derived(channelNames((cue.file && desk.document?.media[cue.file]?.channels) || Math.max(0, ...cue.routes.map((r) => r.input + 1))));

  const at = (input: number, output: number) => cue.routes.find((r) => r.input === input && r.output === output)?.db ?? SILENCE;

  function route(input: number, output: number, db: number): void {
    const others = cue.routes.filter((r) => r.input !== input || r.output !== output);
    desk.change(cue, { routes: db <= SILENCE ? others : [...others, { input, output, db }] }, `route ${input} ${output}`);
  }
</script>

{#if inputs.length}
  <div class="sec">
    <h2>Levels</h2>
    <div class="fader">
      <span class="muted" aria-hidden="true">Main</span>
      <input type="range" aria-label="Main level" aria-valuetext="{level(cue.main)} dB" min={SILENCE} max={LOUDEST} step="0.5" value={cue.main} oninput={(e) => desk.change(cue, { main: Number(e.currentTarget.value) })} />
      <Level label="Main level in decibels" value={cue.main} change={(main) => desk.change(cue, { main })} />
    </div>
    <div class="mxw">
      <table class="mx">
        <thead><tr><td style="width: 5.4rem; background: none; border: 0"></td>{#each outputs as output, o (o)}<th scope="col">{output.name}</th>{/each}</tr></thead>
        <tbody>
          {#each inputs as input, i (i)}
            <tr>
              <th scope="row">{input}</th>
              {#each outputs as output, o (o)}
                <td class={{ v: at(i, o) > SILENCE }}>
                  <Field
                    label="{input} to {output.name}"
                    value={at(i, o)}
                    bare
                    write={(db) => (db <= SILENCE ? "" : level(db).replace(/\.0$/, ""))}
                    read={(text) => (text.trim() === "" ? SILENCE : readLevel(text))}
                    step={(db, by, fine) => Math.min(LOUDEST, Math.max(SILENCE, Number((db + by * (fine ? 0.1 : 1)).toFixed(1))))}
                    change={(db) => route(i, o, db)}
                  />
                </td>
              {/each}
            </tr>
          {/each}
        </tbody>
      </table>
    </div>
  </div>
{/if}
