<script lang="ts">
  import { readTime } from "../lib/words.ts";
  import Field from "./Field.svelte";

  let { label, value, change, unit = "s", disabled = false }: { label: string; value: number; change: (value: number) => void; unit?: string; disabled?: boolean } = $props();
</script>

<Field
  {label}
  {value}
  {change}
  {unit}
  {disabled}
  write={(n) => n.toFixed(3).replace(/0{1,2}$/, "")}
  read={readTime}
  step={(n, by, fine) => Math.max(0, Number((n + by * (fine ? 0.01 : 0.1)).toFixed(3)))}
/>
