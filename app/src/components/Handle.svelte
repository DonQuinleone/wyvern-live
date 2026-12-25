<script lang="ts">
  /** An edge on the waveform, moved by dragging or with the arrow keys. */
  let { label, value, min, max, whole, change }: { label: string; value: number; min: number; max: number; whole: number; change: (value: number) => void } = $props();

  let held = $state(false);

  const move = (to: number) => change(Number(Math.min(max, Math.max(min, to)).toFixed(3)));

  function drag(event: PointerEvent & { currentTarget: HTMLElement }): void {
    if (!held) return;
    const { left, width } = event.currentTarget.parentElement!.getBoundingClientRect();
    move(((event.clientX - left) / width) * whole);
  }

  function key(event: KeyboardEvent): void {
    const by = { ArrowLeft: -1, ArrowDown: -1, ArrowRight: 1, ArrowUp: 1 }[event.key];
    if (!by) return;
    event.preventDefault();
    event.stopPropagation();
    move(value + by * (event.altKey ? 0.001 : event.shiftKey ? 1 : 0.01));
  }
</script>

<div
  class="handle"
  role="slider"
  tabindex="0"
  aria-label={label}
  aria-valuemin={min}
  aria-valuemax={max}
  aria-valuenow={value}
  style:left="{(value / whole) * 100}%"
  onpointerdown={(e) => ((held = true), e.currentTarget.setPointerCapture(e.pointerId))}
  onpointermove={drag}
  onpointerup={() => (held = false)}
  onpointercancel={() => (held = false)}
  onkeydown={key}
></div>
