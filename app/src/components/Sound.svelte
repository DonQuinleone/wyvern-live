<script lang="ts">
  import { desk } from "../lib/desk.svelte.ts";
  import { call } from "../lib/link.ts";
  import type { AudioKind, Cue, Loop, VideoKind } from "../lib/types.ts";
  import { fileName, KINDS } from "../lib/words.ts";
  import Clock from "./Clock.svelte";
  import Field from "./Field.svelte";
  import Handle from "./Handle.svelte";
  import Icon from "./Icon.svelte";
  import Row from "./Row.svelte";
  import Seconds from "./Seconds.svelte";

  let { cue }: { cue: Cue & (AudioKind | VideoKind) } = $props();

  let media = $derived(cue.file ? desk.document?.media[cue.file] : undefined);
  let whole = $derived(media?.seconds ?? 0);
  let to = $derived(cue.to ?? whole);
  let peaks = $state.raw<[number, number][]>([]);
  let shape = $derived(
    [...peaks.map(([, high], x) => `${x},${50 - high * 48}`), ...peaks.map(([low], x) => `${x},${50 - low * 48}`).reverse()].join(" "),
  );
  let run = $derived(desk.runs.get(cue.id));
  /** Where the sound is, which is only simple to tell while nothing loops. */
  let at = $derived(run && run.state !== "waiting" && !cue.loops.length ? cue.from + run.elapsed : null);

  $effect(() => {
    const { file } = cue;
    if (!file || !media?.ready || !media.channels) {
      peaks = [];
      return;
    }
    let current = true;
    call<[number, number][]>("wave", { file, buckets: 600 }).then(
      (wave) => current && (peaks = wave),
      () => (peaks = []),
    );
    return () => (current = false);
  });

  const setLoop = (i: number, part: Partial<Loop>) =>
    desk.change(cue, { loops: cue.loops.map((l, n) => (n === i ? { ...l, ...part } : l)) }, `loop ${i}`);

  function addLoop(): void {
    const from = cue.loops.at(-1)?.to ?? cue.from;
    const third = (to - from) / 3;
    if (third > 0) desk.change(cue, { loops: [...cue.loops, { from: from + third, to: from + third * 2, times: null }] }, "");
  }

  const times = (n: number | null) => (n === null ? "∞" : `×${n}`);
  function readTimes(text: string): number | null | undefined {
    const plain = text.trim().replace("×", "");
    if (["∞", "", "inf"].includes(plain)) return null;
    return /^[1-9]\d*$/.test(plain) ? Number(plain) : undefined;
  }
</script>

<div class="sec">
  <h2>{KINDS[cue.type]}</h2>
  {#if whole > 0}
    <div class="wave" role="group" aria-label="Waveform">
      {#if peaks.length}<svg viewBox="0 0 {peaks.length - 1} 100" preserveAspectRatio="none" aria-hidden="true"><polygon points={shape} /></svg>{/if}
      <div class="cut" style:left="0" style:width="{(cue.from / whole) * 100}%"></div>
      <div class="cut" style:left="{(to / whole) * 100}%" style:right="0"></div>
      {#each cue.loops as loop, i (i)}
        <div class="loop" style:left="{(loop.from / whole) * 100}%" style:width="{((loop.to - loop.from) / whole) * 100}%"><span>{loop.times === null ? "Vamp" : "Loop"} {times(loop.times)}</span></div>
        <Handle label="Loop {i + 1} from" value={loop.from} min={cue.loops[i - 1]?.to ?? cue.from} max={loop.to - 0.01} {whole} change={(n) => setLoop(i, { from: n })} />
        <Handle label="Loop {i + 1} to" value={loop.to} min={loop.from + 0.01} max={cue.loops[i + 1]?.from ?? to} {whole} change={(n) => setLoop(i, { to: n })} />
      {/each}
      <Handle label="From" value={cue.from} min={0} max={(cue.loops[0]?.from ?? to) - 0.01} {whole} change={(from) => desk.change(cue, { from })} />
      <Handle label="To" value={to} min={(cue.loops.at(-1)?.to ?? cue.from) + 0.01} max={whole} {whole} change={(n) => desk.change(cue, { to: n >= whole ? null : n })} />
      {#if at !== null}<div class="at" style:left="{(at / whole) * 100}%"></div>{/if}
    </div>
  {/if}
  <Row name="File"><button class="pick" aria-label="File {cue.file ? fileName(cue.file) : 'none'}" title={cue.file} onclick={() => void desk.setFile(cue)}>{cue.file ? fileName(cue.file) : "None"}</button></Row>
  {#if whole > 0}
    <Row name="From, to">
      <div class="pair">
        <Clock label="From" value={cue.from} change={(from) => desk.change(cue, { from: Math.min(from, to) })} />
        <Clock label="To" value={to} change={(n) => desk.change(cue, { to: n >= whole ? null : n })} />
      </div>
    </Row>
  {/if}
  <Row name="Fade in, out">
    <div class="pair">
      <Seconds label="Fade in" value={cue.fade_in} change={(fade_in) => desk.change(cue, { fade_in })} />
      <Seconds label="Fade out" value={cue.fade_out} change={(fade_out) => desk.change(cue, { fade_out })} />
    </div>
  </Row>
  {#if whole > 0}
    {#each cue.loops as loop, i (i)}
      <Row name="Loop {i + 1}">
        <div class="rowed looped">
          <Clock label="Loop {i + 1} from" value={loop.from} change={(n) => setLoop(i, { from: Math.min(n, loop.to) })} />
          <Clock label="Loop {i + 1} to" value={loop.to} change={(n) => setLoop(i, { to: Math.min(Math.max(n, loop.from), whole) })} />
          <Field label="Loop {i + 1} times" value={{ times: loop.times }} write={(v) => times(v.times)} read={(text) => { const n = readTimes(text); return n === undefined ? null : { times: n }; }} change={(v) => setLoop(i, v)} />
          <button class="ib" aria-label="Remove loop {i + 1}" title="Remove" onclick={() => desk.change(cue, { loops: cue.loops.filter((_, n) => n !== i) }, "")}><Icon shape="minus" /></button>
        </div>
      </Row>
    {/each}
    <button class="btn" onclick={addLoop}>Add loop</button>
  {/if}
</div>
