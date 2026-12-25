<script lang="ts">
  import { desk } from "../lib/desk.svelte.ts";
  import { call } from "../lib/link.ts";
  import type { Cue, Devices } from "../lib/types.ts";
  import { KINDS, MIDI, readArgs, writeArgs } from "../lib/words.ts";
  import Field from "./Field.svelte";
  import Pick from "./Pick.svelte";
  import Row from "./Row.svelte";
  import Seconds from "./Seconds.svelte";
  import Target from "./Target.svelte";
  import Toggle from "./Toggle.svelte";
  import Whole from "./Whole.svelte";

  let { cue }: { cue: Cue } = $props();

  let ports = $state.raw<string[]>([]);
  let known = $derived(cue.type === "midi" && cue.port !== null && !ports.includes(cue.port) ? [cue.port, ...ports] : ports);

  $effect(() => {
    if (cue.type === "midi") void call<Devices>("devices").then((devices) => (ports = devices.midi));
  });

  const text = (n: string) => n;
</script>

{#if cue.type !== "memo"}
  <div class="sec">
    <h2>{KINDS[cue.type]}</h2>
    {#if cue.type === "stop"}
      <Target {cue} none="Everything" />
      <Row name="Over"><Seconds label="Over" value={cue.over} change={(over) => desk.change(cue, { over })} /></Row>
    {:else if cue.type === "leave"}
      <Target {cue} kinds={["audio", "video"]} />
      <Row name="Then"><Toggle text="Stop" on={cue.stop} change={(stop) => desk.change(cue, { stop })} /></Row>
    {:else if cue.type === "wait"}
      <Row name="For"><Seconds label="For" value={cue.seconds} change={(seconds) => desk.change(cue, { seconds })} /></Row>
    {:else if cue.type === "osc"}
      <Row name="To"><Field label="To" value={cue.to} write={text} read={(t) => (/^[^\s:]+:\d{1,5}$/.test(t.trim()) ? t.trim() : null)} change={(to) => desk.change(cue, { to })} /></Row>
      <Row name="Address"><Field label="Address" value={cue.address} write={text} read={(t) => (/^\/\S*$/.test(t.trim()) ? t.trim() : null)} change={(address) => desk.change(cue, { address })} /></Row>
      <Row name="Values"><Field label="Values" value={cue.args} write={writeArgs} read={readArgs} change={(args) => desk.change(cue, { args })} /></Row>
    {:else if cue.type === "midi"}
      <Row name="Port"><Pick label="Port" value={cue.port} none="First port" options={known.map((value) => ({ value, text: value }))} change={(port) => desk.change(cue, { port })} /></Row>
      <Row name="Message"><Pick label="Message" value={cue.message} options={MIDI} change={(message) => message && desk.change(cue, { message })} /></Row>
      <Row name="Channel"><Whole label="Channel" value={cue.channel} min={1} max={16} change={(channel) => desk.change(cue, { channel })} /></Row>
      <Row name="Number"><Whole label="Number" value={cue.message_number} min={0} max={127} change={(message_number) => desk.change(cue, { message_number })} /></Row>
      {#if cue.message !== "program"}
        <Row name="Value"><Whole label="Value" value={cue.value} min={0} max={127} change={(value) => desk.change(cue, { value })} /></Row>
      {/if}
    {:else if "target" in cue}
      <Target {cue} />
    {/if}
  </div>
{/if}
