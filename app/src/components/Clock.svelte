<script lang="ts">
  import { readTime, time } from "../lib/words.ts";
  import Field from "./Field.svelte";

  let { label, value, change }: { label: string; value: number; change: (value: number) => void } = $props();
</script>

<Field
  {label}
  {value}
  {change}
  write={(n) => time(n, 2)}
  read={readTime}
  step={(n, by, fine) => Math.max(0, Number((n + by * (fine ? 0.01 : 0.1)).toFixed(3)))}
/>
