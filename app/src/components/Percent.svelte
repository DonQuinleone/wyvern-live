<script lang="ts">
  import Field from "./Field.svelte";

  let { label, value, change }: { label: string; value: number; change: (value: number) => void } = $props();

  const within = (n: number) => Math.min(1, Math.max(0, n));
</script>

<Field
  {label}
  {value}
  {change}
  right
  unit="%"
  write={(n) => String(Math.round(n * 100))}
  read={(text) => (/^\d+(\.\d*)?\s*%?$/.test(text.trim()) ? within(Number.parseFloat(text) / 100) : null)}
  step={(n, by, fine) => within(n + by * (fine ? 0.01 : 0.05))}
/>
