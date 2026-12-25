<script lang="ts">
  import type { MidiMatch } from "../lib/types.ts";
  import { MIDI } from "../lib/words.ts";
  import Pick from "./Pick.svelte";
  import Whole from "./Whole.svelte";

  let { value, change }: { value: MidiMatch; change: (value: MidiMatch) => void } = $props();

  let { message, channel, number } = $derived(value);
  const channels = Array.from({ length: 16 }, (_, i) => ({ value: i + 1, text: `Channel ${i + 1}` }));
</script>

<Pick label="Message" value={message} options={MIDI} change={(m) => m && change({ message: m, channel, number })} />
<div class="more">
  <Pick label="Channel" value={channel} none="Any channel" options={channels} change={(c) => change({ message, channel: c, number })} />
  <Whole label="Number" value={number} min={0} max={127} change={(n) => change({ message, channel, number: n })} />
</div>
