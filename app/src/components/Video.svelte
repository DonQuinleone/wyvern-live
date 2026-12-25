<script lang="ts">
  import { desk } from "../lib/desk.svelte.ts";
  import type { Cue, VideoKind } from "../lib/types.ts";
  import Choice from "./Choice.svelte";
  import Percent from "./Percent.svelte";
  import Row from "./Row.svelte";

  let { cue }: { cue: Cue & VideoKind } = $props();
</script>

<div class="sec">
  <h2>Picture</h2>
  <Row name="Size"><Choice label="Size" value={cue.fit} options={[{ value: "fit", text: "Fit" }, { value: "fill", text: "Fill" }]} change={(fit) => desk.change(cue, { fit })} /></Row>
  <Row name="Opacity"><Percent label="Opacity" value={cue.opacity} change={(opacity) => desk.change(cue, { opacity })} /></Row>
</div>
