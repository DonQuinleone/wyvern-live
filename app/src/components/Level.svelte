<script lang="ts">
  import { level, LOUDEST, readLevel, SILENCE } from "../lib/words.ts";
  import Field from "./Field.svelte";

  let { label, value, change, relative = false }: { label: string; value: number; change: (value: number) => void; relative?: boolean } = $props();
</script>

<Field
  {label}
  {value}
  {change}
  right
  write={(n) => (relative && n > 0 ? "+" : "") + level(n)}
  read={readLevel}
  step={(n, by, fine) => Math.min(LOUDEST, Math.max(SILENCE, Number((n + by * (fine ? 0.1 : 1)).toFixed(1))))}
/>
