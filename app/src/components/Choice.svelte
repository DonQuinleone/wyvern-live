<script lang="ts" generics="T extends string | boolean">
  let {
    label,
    value,
    options,
    change,
  }: { label: string; value: T; options: { value: T; text: string; off?: boolean }[]; change: (value: T) => void } = $props();

  const name = $props.id();
</script>

<div class="seg" role="radiogroup" aria-label={label}>
  {#each options as option (option.value)}
    <label>
      <input type="radio" {name} checked={option.value === value} disabled={option.off} onchange={() => change(option.value)} />{option.text}
    </label>
  {/each}
</div>
