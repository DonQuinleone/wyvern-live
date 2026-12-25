<script lang="ts">
  import type { Snippet } from "svelte";

  let { name, tall = false, children }: { name: string; tall?: boolean; children: Snippet } = $props();
</script>

<div class={["f", { tall }]}><span aria-hidden="true">{name}</span><div>{@render children()}</div></div>
