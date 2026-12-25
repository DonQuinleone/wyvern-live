<script lang="ts">
  import { desk } from "../lib/desk.svelte.ts";
  import { call, displays } from "../lib/link.ts";
  import { prefs, SIZES } from "../lib/prefs.svelte.ts";
  import type { Control, Devices, Settings } from "../lib/types.ts";
  import Choice from "./Choice.svelte";
  import Dialog from "./Dialog.svelte";
  import Icon from "./Icon.svelte";
  import MidiFields from "./MidiFields.svelte";
  import Outputs from "./Outputs.svelte";
  import Pick from "./Pick.svelte";
  import Row from "./Row.svelte";
  import Seconds from "./Seconds.svelte";
  import Toggle from "./Toggle.svelte";
  import Whole from "./Whole.svelte";

  let { close }: { close: () => void } = $props();

  let show = $derived(desk.show!);
  let devices = $state.raw<Devices>({ audio: [], midi: [] });
  let screens = $state.raw<string[]>([]);

  void call<Devices>("devices").then((found) => (devices = found));
  void displays().then((found) => (screens = found));

  let sounds = $derived(devices.audio.map((d) => ({ value: d.id, text: d.name })));
  let lost = $derived(show.audio.device !== null && !sounds.some((s) => s.value === show.audio.device) ? [{ value: show.audio.device, text: "Not connected" }] : []);
  let seen = $derived(show.video.display !== null && !screens.includes(show.video.display) ? [...screens, show.video.display] : screens);

  const DOES: { value: Control; text: string }[] = [
    { value: "go", text: "GO" },
    { value: "stop_all", text: "Stop all" },
    { value: "pause_all", text: "Pause all" },
    { value: "resume_all", text: "Resume all" },
    { value: "next", text: "Next cue" },
    { value: "previous", text: "Previous cue" },
  ];
  type MidiControl = Settings["midi"][number];
  const midi = (i: number, control: MidiControl) => desk.settings({ midi: show.midi.map((m, at) => (at === i ? control : m)) });
</script>

<Dialog title="Settings" {close}>
  <fieldset disabled={desk.locked}>
    <legend class="sr">This show</legend>
    <section class="sec">
      <h2>Sound</h2>
      <Row name="Device"><Pick label="Device" value={show.audio.device} none="System default" options={[...sounds, ...lost]} change={(device) => desk.settings({ audio: { ...show.audio, device } })} /></Row>
      <Row name="Buffer"><Pick label="Buffer" value={show.audio.buffer} options={[64, 128, 256, 512, 1024].map((n) => ({ value: n, text: `${n} samples` }))} change={(buffer) => buffer && desk.settings({ audio: { ...show.audio, buffer } })} /></Row>
    </section>
    <section class="sec">
      <h2>Outputs <span class="grow"></span><Choice label="Routing" value={prefs.routing} options={[{ value: "simple", text: "Simple" }, { value: "patch", text: "Patch grid" }]} change={(routing) => (prefs.routing = routing)} /></h2>
      <Outputs devices={devices.audio} />
    </section>
    <section class="sec">
      <h2>Picture</h2>
      <Row name="Display"><Pick label="Display" value={show.video.display} none="Window" options={seen.map((value) => ({ value, text: value }))} change={(display) => desk.settings({ video: { display } })} /></Row>
    </section>
    <section class="sec">
      <h2>Running</h2>
      <Row name="Stop all over"><Seconds label="Stop all over" value={show.stop_time} change={(stop_time) => desk.settings({ stop_time })} /></Row>
      <Row name="Ignore GO for"><Seconds label="Ignore a second GO for" value={show.go_guard} change={(go_guard) => desk.settings({ go_guard })} /></Row>
    </section>
    <section class="sec">
      <h2>OSC</h2>
      <Row name="Listen"><Toggle text="Listen" quiet on={show.osc.on} change={(on) => desk.settings({ osc: { ...show.osc, on } })} /></Row>
      <Row name="Port"><Whole label="OSC port" value={show.osc.port} min={1024} max={65535} change={(port) => desk.settings({ osc: { ...show.osc, port } })} /></Row>
      <Row name="From"><Choice label="Listen to" value={show.osc.network} options={[{ value: false, text: "This computer" }, { value: true, text: "The network" }]} change={(network) => desk.settings({ osc: { ...show.osc, network } })} /></Row>
    </section>
    <section class="sec">
      <h2>MIDI controls</h2>
      {#each show.midi as control, i (i)}
        <div class="trigger">
          <Pick label="Control {i + 1}" value={control.does} options={DOES} change={(does) => does && midi(i, { ...control, does })} />
          <MidiFields value={control.on} change={(on) => midi(i, { ...control, on })} />
          <button class="ib" aria-label="Remove control {i + 1}" title="Remove" onclick={() => desk.settings({ midi: show.midi.filter((_, at) => at !== i) })}><Icon shape="minus" /></button>
        </div>
      {/each}
      <button class="btn" onclick={() => desk.settings({ midi: [...show.midi, { does: "go", on: { message: "note", channel: null, number: 60 } }] })}>Add control</button>
    </section>
  </fieldset>
  <section class="sec">
    <h2>This computer</h2>
    <Row name="Theme"><Choice label="Theme" value={prefs.theme} options={[{ value: "system", text: "System" }, { value: "dark", text: "Dark" }, { value: "light", text: "Light" }]} change={(theme) => (prefs.theme = theme)} /></Row>
    <Row name="Text size"><Pick label="Text size" value={prefs.size} options={SIZES.map((n) => ({ value: n, text: `${n}%` }))} change={(size) => size && (prefs.size = size)} /></Row>
    <Row name="Cue timing"><Choice label="Cue timing" value={prefs.waits} options={[{ value: "one", text: "Delay" }, { value: "three", text: "Pre-wait, post-wait, continue" }]} change={(waits) => (prefs.waits = waits)} /></Row>
  </section>
</Dialog>
