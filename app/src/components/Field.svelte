<script lang="ts" generics="T">
  /** A typed value: it takes effect on Enter or on leaving, and Escape puts it back. */
  let {
    label,
    value,
    write,
    read,
    change,
    step,
    unit = "",
    right = false,
    disabled = false,
    bare = false,
  }: {
    label: string;
    value: T;
    write: (value: T) => string;
    /** Nothing when the text makes no sense. */
    read: (text: string) => T | null;
    change: (value: T) => void;
    /** What the up and down keys do; `fine` is with Alt. */
    step?: (value: T, by: 1 | -1, fine: boolean) => T;
    unit?: string;
    right?: boolean;
    disabled?: boolean;
    /** In a table cell, which draws the box. */
    bare?: boolean;
  } = $props();

  let typed = $state<string | null>(null);
  let bad = $derived(typed !== null && read(typed) === null);

  function finish(): void {
    if (typed === null) return;
    const next = read(typed);
    typed = null;
    if (next !== null && write(next) !== write(value)) change(next);
  }

  function key(event: KeyboardEvent & { currentTarget: HTMLInputElement }): void {
    const { currentTarget: input } = event;
    if (event.key === "Enter") {
      finish();
      input.select();
    } else if (event.key === "Escape") {
      event.stopPropagation();
      typed = null;
      input.blur();
    } else if (step && (event.key === "ArrowUp" || event.key === "ArrowDown")) {
      event.preventDefault();
      const from = (typed === null ? null : read(typed)) ?? value;
      typed = null;
      change(step(from, event.key === "ArrowUp" ? 1 : -1, event.altKey));
    }
  }
</script>

<div class={{ in: !bare, bare, right, bad }}>
  <input
    class={{ mono: step }}
    aria-label={label}
    aria-invalid={bad}
    {disabled}
    spellcheck="false"
    value={typed ?? write(value)}
    oninput={(e) => (typed = e.currentTarget.value)}
    onfocus={(e) => e.currentTarget.select()}
    onblur={finish}
    onkeydown={key}
  />
  {#if unit}<span class="u">{unit}</span>{/if}
</div>
