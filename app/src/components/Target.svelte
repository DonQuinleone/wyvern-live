<script lang="ts">
  import { desk } from "../lib/desk.svelte.ts";
  import type { Cue, Id, KindName } from "../lib/types.ts";
  import { nameOf } from "../lib/words.ts";
  import Pick from "./Pick.svelte";
  import Row from "./Row.svelte";

  let { cue, kinds, none = "None" }: { cue: Cue & { target: Id | null }; kinds?: KindName[]; none?: string } = $props();

  let options = $derived(
    [...desk.places.values()]
      .filter((p) => p.cue.id !== cue.id && (!kinds || kinds.includes(p.cue.type)))
      .map((p) => ({ value: p.cue.id, text: `${p.cue.number} ${nameOf(p.cue, desk.places)}`.trim() })),
  );
</script>

<Row name="Target"><Pick label="Target" value={cue.target} {none} {options} change={(target) => desk.change(cue, { target } as Partial<typeof cue>)} /></Row>
