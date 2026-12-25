<script lang="ts">
  import { desk } from "../lib/desk.svelte.ts";
  import { prefs } from "../lib/prefs.svelte.ts";
  import type { Devices, Output } from "../lib/types.ts";
  import { level, LOUDEST, readLevel, SILENCE } from "../lib/words.ts";
  import Field from "./Field.svelte";
  import Icon from "./Icon.svelte";
  import Pick from "./Pick.svelte";

  let { devices }: { devices: Devices["audio"] } = $props();

  let audio = $derived(desk.show!.audio);
  let device = $derived(devices.find((d) => (audio.device === null ? d.default : d.id === audio.device)));
  /** What the device has, and any the show uses that it lacks. */
  let channels = $derived(Math.max(device?.channels ?? 0, ...audio.outputs.flatMap((o) => o.feeds.map((f) => f.channel + 1))));

  const set = (outputs: Output[], merge = "outputs") => desk.settings({ audio: { ...audio, outputs } }, merge);
  const put = (i: number, part: Partial<Output>, merge?: string) => set(audio.outputs.map((o, at) => (at === i ? { ...o, ...part } : o)), merge);

  function feed(i: number, channel: number, db: number): void {
    const others = audio.outputs[i]!.feeds.filter((f) => f.channel !== channel);
    const feeds = db <= SILENCE ? others : [...others, { channel, db }].sort((a, b) => a.channel - b.channel);
    put(i, { feeds }, `feed ${i} ${channel}`);
  }

  function add(): void {
    const used = new Set(audio.outputs.flatMap((o) => o.feeds.map((f) => f.channel)));
    const free = Array.from({ length: channels }, (_, c) => c).find((c) => !used.has(c));
    set([...audio.outputs, { name: `Output ${audio.outputs.length + 1}`, feeds: free === undefined ? [] : [{ channel: free, db: 0 }] }]);
  }
</script>

{#snippet name(output: Output, i: number)}
  <Field label="Output {i + 1} name" value={output.name} write={(t) => t} read={(t) => t.trim() || null} change={(t) => put(i, { name: t })} />
{/snippet}

{#snippet remove(output: Output, i: number)}
  <button class="ib" aria-label="Remove {output.name}" title="Remove" onclick={() => desk.removeOutput(i)}><Icon shape="minus" /></button>
{/snippet}

{#if prefs.routing === "simple"}
  {#each audio.outputs as output, i (i)}
    <div class="rowed">
      {@render name(output, i)}
      {#if output.feeds.length > 1}
        <div class="in"><input readonly aria-label="{output.name} channels" value={output.feeds.map((f) => f.channel + 1).join(", ")} /></div>
      {:else}
        <Pick
          label="{output.name} channel"
          value={output.feeds[0]?.channel ?? null}
          none="None"
          options={Array.from({ length: channels }, (_, c) => ({ value: c, text: `Channel ${c + 1}${c >= (device?.channels ?? 0) ? " (missing)" : ""}` }))}
          change={(channel) => put(i, { feeds: channel === null ? [] : [{ channel, db: 0 }] })}
        />
      {/if}
      {@render remove(output, i)}
    </div>
  {/each}
{:else}
  <div class="patch">
    <table class="mx">
      <thead><tr><td style="background: none; border: 0"></td>{#each { length: channels }, c}<th scope="col">{c + 1}</th>{/each}<td style="background: none; border: 0"></td></tr></thead>
      <tbody>
        {#each audio.outputs as output, i (i)}
          <tr>
            <th scope="row">{@render name(output, i)}</th>
            {#each { length: channels }, c}
              {const db = $derived(output.feeds.find((f) => f.channel === c)?.db ?? SILENCE)}
              <td class={{ v: db > SILENCE }}>
                <Field
                  label="{output.name} to channel {c + 1}"
                  value={db}
                  bare
                  write={(n) => (n <= SILENCE ? "" : level(n).replace(/\.0$/, ""))}
                  read={(t) => (t.trim() === "" ? SILENCE : readLevel(t))}
                  step={(n, by, fine) => Math.min(LOUDEST, Math.max(SILENCE, Number((n + by * (fine ? 0.1 : 1)).toFixed(1))))}
                  change={(n) => feed(i, c, n)}
                />
              </td>
            {/each}
            <td style="background: none; border: 0">{@render remove(output, i)}</td>
          </tr>
        {/each}
      </tbody>
    </table>
  </div>
{/if}
<button class="btn" onclick={add}>Add output</button>
