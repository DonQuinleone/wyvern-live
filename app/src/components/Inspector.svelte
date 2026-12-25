<script lang="ts">
  import { desk } from "../lib/desk.svelte.ts";
  import type { StartOn } from "../lib/types.ts";
  import { nameOf } from "../lib/words.ts";
  import Choice from "./Choice.svelte";
  import Details from "./Details.svelte";
  import Fade from "./Fade.svelte";
  import Field from "./Field.svelte";
  import Group from "./Group.svelte";
  import Icon from "./Icon.svelte";
  import Levels from "./Levels.svelte";
  import Row from "./Row.svelte";
  import Seconds from "./Seconds.svelte";
  import Sound from "./Sound.svelte";
  import Starts from "./Starts.svelte";
  import Toggle from "./Toggle.svelte";
  import Video from "./Video.svelte";

  let place = $derived(desk.cue);
  let cues = $derived(desk.selected.flatMap((id) => desk.places.get(id)?.cue ?? []));
  let first = $derived(cues[0]);

  const text = (t: string) => t;
</script>

<aside class="insp" aria-label="Inspector">
  {#if place}
    {const cue = $derived(place.cue)}
    {#key cue.id}
      <header>
        <Icon shape={cue.type} />
        <div class="number" style:width="{Math.max(2, cue.number.length) * 0.72 + 0.9}rem"><Field label="Number" value={cue.number} write={text} read={(t) => t.trim()} change={(number) => desk.change(cue, { number })} /></div>
        <div class="grow"><Field label="Name" value={cue.name || nameOf(cue, desk.places)} write={text} read={(t) => t.trim()} change={(name) => desk.change(cue, { name })} /></div>
        <button class="ib" aria-label="Preview" title="Preview" onclick={() => desk.preview()}><Icon shape="play" /></button>
      </header>
      <Starts {place} />
      {#if cue.type === "audio"}
        <Sound {cue} />
        <Levels {cue} />
      {:else if cue.type === "video"}
        <Sound {cue} />
        <Video {cue} />
        <Levels {cue} />
      {:else if cue.type === "fade"}
        <Fade {cue} />
      {:else if cue.type === "group"}
        <Group {cue} />
      {:else}
        <Details {cue} />
      {/if}
      <div class="sec">
        <h2>Notes</h2>
        <textarea class="note" aria-label="Notes" value={cue.notes ?? ""} oninput={(e) => desk.change(cue, { notes: e.currentTarget.value })}></textarea>
      </div>
    {/key}
  {:else if first}
    <header><b>{cues.length} cues</b></header>
    <div class="sec">
      <h2>Starts</h2>
      <Row name="When">
        <Choice
          label="When"
          value={cues.every((c) => c.start === first.start) ? first.start : ("" as StartOn)}
          options={[{ value: "go", text: "On GO" }, { value: "with", text: "With" }, { value: "after", text: "After" }]}
          change={(start) => desk.changeAll(() => ({ start }))}
        />
      </Row>
      <Row name="Delay"><Seconds label="Delay" value={first.delay} change={(delay) => desk.changeAll(() => ({ delay }))} /></Row>
      <Row name="Armed"><Toggle text="Armed" quiet on={cues.every((c) => c.armed)} change={(armed) => desk.changeAll(() => ({ armed }))} /></Row>
    </div>
  {:else if desk.list}
    {const list = $derived(desk.list)}
    <header><b>Cue list</b></header>
    <div class="sec">
      <Row name="Name"><Field label="List name" value={list.name} write={text} read={(t) => t.trim() || null} change={(name) => void desk.edit({ do: "rename_list", list: list.id, name })} /></Row>
      {#if desk.show!.lists.length > 1}
        <button class="btn" onclick={() => void desk.edit({ do: "delete_list", list: list.id })}>Delete list</button>
      {/if}
    </div>
  {/if}
</aside>
