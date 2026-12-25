<script lang="ts">
  import type { Snippet } from "svelte";
  import Icon from "./Icon.svelte";

  let { title, close, small = false, children }: { title: string; close: () => void; small?: boolean; children: Snippet } = $props();

  const id = $props.id();
  function open(dialog: HTMLDialogElement): void {
    dialog.showModal();
    if (small) (dialog.querySelector("input") ?? dialog.querySelector<HTMLElement>(".primary"))?.focus();
  }
</script>

<dialog class={{ small }} aria-labelledby={id} {@attach open} onclose={close}>
  <header>
    <h1 {id}>{title}</h1>
    <button class="ib" aria-label="Close" onclick={close}><Icon shape="close" /></button>
  </header>
  {@render children()}
</dialog>
