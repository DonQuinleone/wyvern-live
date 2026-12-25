<script lang="ts" generics="T">
  let {
    label,
    value,
    options,
    change,
    none,
  }: { label: string; value: T | null; options: { value: T; text: string }[]; change: (value: T | null) => void; none?: string } = $props();

  let at = $derived(options.findIndex((o) => o.value === value));
</script>

<select class="pick" aria-label={label} value={String(at)} onchange={(e) => change(options[Number(e.currentTarget.value)]?.value ?? null)}>
  {#if none !== undefined || at < 0}<option value="-1">{none ?? ""}</option>{/if}
  {#each options as option, i (i)}<option value={String(i)}>{option.text}</option>{/each}
</select>
