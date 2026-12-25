<script lang="ts">
  import Field from "./Field.svelte";

  let { label, value, min, max, unit = "", change }: { label: string; value: number; min: number; max: number; unit?: string; change: (value: number) => void } = $props();

  const within = (n: number) => Math.min(max, Math.max(min, n));
</script>

<Field
  {label}
  {value}
  {change}
  {unit}
  write={String}
  read={(text) => (/^\d+$/.test(text.trim()) ? within(Number(text)) : null)}
  step={(n, by) => within(n + by)}
/>
