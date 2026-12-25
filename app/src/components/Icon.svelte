<script lang="ts" module>
  import type { KindName } from "../lib/types.ts";

  const shapes = {
    audio: '<path d="M4 9v6h4l5 4V5L8 9H4z"/><path d="M16.5 8.5a5 5 0 0 1 0 7M19 6a8.5 8.5 0 0 1 0 12"/>',
    video: '<rect x="3" y="5" width="18" height="14" rx="2"/><path d="m10 9 5 3-5 3z"/>',
    fade: '<path d="M3 5c9 0 9 14 18 14"/><path d="M3 19h18" opacity=".45"/>',
    group: '<path d="M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z"/>',
    start: '<path d="M6 4v16M10 6v12l9-6z"/>',
    stop: '<rect x="6" y="6" width="12" height="12" rx="1.5"/>',
    pause: '<path d="M8 5v14M16 5v14"/>',
    leave: '<path d="M4 12a7 7 0 0 1 12-5l2 2M18 4v5h-5M12 19h8m-3-3 3 3-3 3"/>',
    goto: '<path d="M4 12h13m-5-5 5 5-5 5M20 5v14"/>',
    arm: '<circle cx="12" cy="12" r="8"/><path d="m8.5 12 2.5 2.5 4.5-5"/>',
    disarm: '<circle cx="12" cy="12" r="8"/><path d="m6.5 6.5 11 11"/>',
    wait: '<circle cx="12" cy="12" r="8.5"/><path d="M12 7v5l3 2"/>',
    memo: '<path d="M6 3h9l4 4v14H6zM9 11h7M9 15h7"/>',
    osc: '<path d="M4 12h3l2-6 4 12 3-9 1.5 3H20"/>',
    midi: '<path d="M7 4v10M12 4v10M17 4v10M4 4h16v16H4z"/>',
    search: '<circle cx="11" cy="11" r="6.5"/><path d="m16 16 4.5 4.5"/>',
    gear: '<circle cx="12" cy="12" r="3"/><path d="M12 2.5v3M12 18.5v3M2.5 12h3M18.5 12h3M5.3 5.3l2.1 2.1M16.6 16.6l2.1 2.1M18.7 5.3l-2.1 2.1M7.4 16.6l-2.1 2.1"/>',
    plus: '<path d="M12 5v14M5 12h14"/>',
    minus: '<path d="M5 12h14"/>',
    close: '<path d="m6 6 12 12M18 6 6 18"/>',
    warn: '<path d="M12 3.5 2.5 20h19z"/><path d="M12 10v4M12 17h.01"/>',
    play: '<path d="M7 4.5v15l12-7.5z"/>',
    arrow: '<path d="M5 12h14m-5-5 5 5-5 5"/>',
    down: '<path d="m6 9 6 6 6-6"/>',
    right: '<path d="m9 6 6 6-6 6"/>',
    continue: '<path d="M12 4v15m-5-5 5 5 5-5"/>',
    follow: '<path d="M12 4v11m-5-4 5 5 5-5M6 20h12"/>',
    panel: '<rect x="3" y="5" width="18" height="14" rx="2"/><path d="M14 5v14"/>',
  } satisfies Record<KindName, string> & Record<string, string>;

  export type Shape = keyof typeof shapes;
</script>

<script lang="ts">
  let { shape }: { shape: Shape } = $props();
</script>

<svg viewBox="0 0 24 24" aria-hidden="true">{@html shapes[shape]}</svg>
