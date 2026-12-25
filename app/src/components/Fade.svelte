<script lang="ts">
  import { desk } from "../lib/desk.svelte.ts";
  import { progress, type Curve } from "../lib/playing.ts";
  import type { Cue, FadeKind, Route } from "../lib/types.ts";
  import { channelNames, level, nameOf, SILENCE } from "../lib/words.ts";
  import Choice from "./Choice.svelte";
  import Icon from "./Icon.svelte";
  import Level from "./Level.svelte";
  import Percent from "./Percent.svelte";
  import Pick from "./Pick.svelte";
  import Row from "./Row.svelte";
  import Seconds from "./Seconds.svelte";
  import Target from "./Target.svelte";
  import Toggle from "./Toggle.svelte";

  let { cue }: { cue: Cue & FadeKind } = $props();

  let target = $derived(cue.target === null ? undefined : desk.places.get(cue.target)?.cue);
  let loud = $derived(target?.type === "audio" || target?.type === "video" ? target : undefined);
  let outputs = $derived(desk.show?.audio.outputs ?? []);
  let inputs = $derived(channelNames((loud?.file && desk.document?.media[loud.file]?.channels) || 0));

  const same = (a: Route, b: Route) => a.input === b.input && a.output === b.output;
  /** Every route the target has, and any the fade opens. */
  let routes = $derived.by(() => {
    if (!loud) return [];
    const opened = cue.routes.filter((r) => !loud.routes.some((l) => same(l, r)));
    return [...loud.routes, ...opened].sort((a, b) => a.output - b.output || a.input - b.input);
  });
  let others = $derived(
    inputs.flatMap((_, input) => outputs.map((_, output) => ({ input, output, db: SILENCE }))).filter((r) => loud && !routes.some((l) => same(l, r))),
  );

  const naming = (r: Route) => `${inputs[r.input] ?? r.input + 1} to ${outputs[r.output]?.name ?? r.output + 1}`;
  const given = (r: Route) => cue.routes.find((c) => same(c, r));
  const from = (r: Route) => loud?.routes.find((l) => same(l, r))?.db ?? SILENCE;

  function put(route: Route, db: number | null): void {
    const rest = cue.routes.filter((r) => !same(r, route));
    desk.change(cue, { routes: db === null ? rest : [...rest, { ...route, db }] }, `route ${route.input} ${route.output}`);
  }

  const CURVES: { value: Curve; text: string }[] = [
    { value: "s", text: "S-curve" },
    { value: "linear", text: "Linear" },
    { value: "slow_start", text: "Slow start" },
    { value: "fast_start", text: "Fast start" },
    { value: "equal_power", text: "Equal power" },
  ];
  let line = $derived(
    Array.from({ length: 41 }, (_, i) => {
      const t = i / 40;
      const y = cue.curve === "equal_power" ? Math.sqrt(1 - t) : 1 - progress(cue.curve, t);
      return `${i ? "L" : "M"}${(8 + t * 364).toFixed(1)} ${(78 - y * 66).toFixed(1)}`;
    }).join(""),
  );
</script>

{#snippet setting(name: string, was: string, on: number | null, start: number, change: (db: number | null) => void)}
  <div class={["ft", { off: on === null }]}>
    <input type="checkbox" class="chk" aria-label="Fade {name}" checked={on !== null} onchange={(e) => change(e.currentTarget.checked ? start : null)} />
    <span>{name}</span><span class="mono muted">{was}</span>
    {#if on !== null}<Icon shape="arrow" /><Level label="{name} level" value={on} relative={cue.relative} {change} />{/if}
  </div>
{/snippet}

<div class="sec">
  <h2>Fade</h2>
  <Target {cue} kinds={["audio", "video", "group"]} />
  <Row name="Over"><Seconds label="Over" value={cue.over} change={(over) => desk.change(cue, { over })} /></Row>
  {#if target}
    <Row name="Levels">
      <Choice label="Levels" value={cue.relative} options={[{ value: false, text: "Go to" }, { value: true, text: "Change by" }]} change={(relative) => desk.change(cue, { relative })} />
    </Row>
    {@render setting("Main", loud ? level(loud.main) : "", cue.main, cue.relative ? 0 : (loud?.main ?? 0), (main) => desk.change(cue, { main }))}
    {#each routes as route (`${route.input} ${route.output}`)}
      {@render setting(naming(route), level(from(route)), given(route)?.db ?? null, cue.relative ? 0 : from(route), (db) => put(route, db))}
    {/each}
    {#if others.length}
      <Row name="Also"><Pick label="Also fade" value={null as Route | null} none="Another level" options={others.map((value) => ({ value, text: naming(value) }))} change={(route) => route && put(route, cue.relative ? 0 : -10)} /></Row>
    {/if}
    {#if target.type === "video"}
      <div class={["ft", { off: cue.opacity === null }]}>
        <input type="checkbox" class="chk" aria-label="Fade opacity" checked={cue.opacity !== null} onchange={(e) => desk.change(cue, { opacity: e.currentTarget.checked ? 0 : null })} />
        <span>Opacity</span><span class="mono muted">{Math.round(target.opacity * 100)}%</span>
        {#if cue.opacity !== null}<Icon shape="arrow" /><Percent label="Opacity" value={cue.opacity} change={(opacity) => desk.change(cue, { opacity })} />{/if}
      </div>
    {/if}
    <Row name="Then"><Toggle text="Stop {nameOf(target, desk.places)}" on={cue.stop} change={(stop) => desk.change(cue, { stop })} /></Row>
  {/if}
</div>
<div class="sec">
  <h2>Curve</h2>
  <Row name="Shape"><Pick label="Shape" value={cue.curve} options={CURVES} change={(curve) => curve && desk.change(cue, { curve })} /></Row>
  <div class="curve"><svg viewBox="0 0 380 90" preserveAspectRatio="none" aria-hidden="true"><path vector-effect="non-scaling-stroke" d={line} /></svg></div>
</div>
