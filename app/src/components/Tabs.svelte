<script lang="ts">
  import { desk } from "../lib/desk.svelte.ts";
  import Icon from "./Icon.svelte";

  let lists = $derived(desk.show?.lists ?? []);

  function walk(event: KeyboardEvent & { currentTarget: HTMLElement }): void {
    const by = { ArrowLeft: -1, ArrowRight: 1 }[event.key];
    const next = by && lists[lists.findIndex((l) => l.id === desk.list?.id) + by];
    if (!next) return;
    event.stopPropagation();
    desk.chooseList(next.id);
    event.currentTarget.querySelectorAll<HTMLElement>("[role=tab]")[lists.indexOf(next)]?.focus();
  }
</script>

<div class="tabs">
  <div role="tablist" tabindex="-1" aria-label="Cue lists" onkeydown={walk}>
    {#each lists as list (list.id)}
      <button role="tab" aria-selected={list.id === desk.list?.id} tabindex={list.id === desk.list?.id ? 0 : -1} onclick={() => desk.chooseList(list.id)}>{list.name}</button>
    {/each}
  </div>
  {#if !desk.locked}<button class="ib" aria-label="Add a cue list" title="Add a cue list" onclick={() => void desk.addList()}><Icon shape="plus" /></button>{/if}
</div>
