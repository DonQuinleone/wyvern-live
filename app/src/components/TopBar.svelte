<script lang="ts">
  import { desk } from "../lib/desk.svelte.ts";
  import type { KindName } from "../lib/types.ts";
  import { KINDS, short } from "../lib/words.ts";
  import Choice from "./Choice.svelte";
  import Icon from "./Icon.svelte";

  let { narrow }: { narrow: boolean } = $props();

  let adding = $state(false);
  let listing = $state(false);
  let now = $state(new Date());
  let problems = $derived(desk.document?.problems ?? []);
  let trouble = $derived(desk.status?.problem);

  $effect(() => {
    const tick = setInterval(() => (now = new Date()), 250);
    return () => clearInterval(tick);
  });

  const focusFirst = (box: HTMLElement) => box.querySelector("button")?.focus();

  function walk(event: KeyboardEvent & { currentTarget: HTMLElement }, columns: number): void {
    const step = { ArrowDown: columns, ArrowUp: -columns, ArrowRight: 1, ArrowLeft: -1 }[event.key];
    if (event.key === "Escape") {
      adding = listing = false;
    } else if (step) {
      const items = [...event.currentTarget.querySelectorAll("button")];
      items[items.indexOf(document.activeElement as HTMLButtonElement) + step]?.focus();
      event.preventDefault();
    } else if (event.key !== " " && event.key !== "Enter") {
      return;
    }
    // Space chooses here, and is not GO.
    event.stopPropagation();
  }

  function left(event: FocusEvent & { currentTarget: HTMLElement }): void {
    if (!event.currentTarget.contains(event.relatedTarget as Node | null)) adding = listing = false;
  }

  function add(kind: KindName): void {
    adding = false;
    void desk.add(kind);
  }
</script>

<header class="top" data-tauri-drag-region>
  <span class="show-name" data-tauri-drag-region>{desk.name}{#if desk.document?.unsaved}<span class="muted unsaved" title="Not saved">•<span class="sr">Not saved</span></span>{/if}</span>
  <Choice
    label="Mode"
    value={desk.locked}
    options={[{ value: false, text: "Edit" }, { value: true, text: "Show" }]}
    change={(locked) => void desk.lock(locked)}
  />
  <span class="grow" data-tauri-drag-region></span>
  {#if desk.locked}
    <time class="clock">{now.toLocaleTimeString("en-GB")}</time>
    <span class="grow" data-tauri-drag-region></span>
  {:else}
    <div onfocusout={left} role="presentation">
      <button class="btn" aria-haspopup="menu" aria-expanded={adding} onclick={() => (adding = !adding)}>Add cue</button>
      {#if adding}
        <div class="menu" role="menu" tabindex="-1" aria-label="Add cue" {@attach focusFirst} onkeydown={(e) => walk(e, 3)}>
          {#each Object.entries(KINDS) as [kind, name] (kind)}
            <button role="menuitem" tabindex="-1" onclick={() => add(kind as KindName)}><Icon shape={kind as KindName} />{name}</button>
          {/each}
        </div>
      {/if}
    </div>
  {/if}
  {#if problems.length}
    <div onfocusout={left} role="presentation">
      <button class="state warn" aria-label="Problems: {problems.length}" title="Problems" aria-expanded={listing} onclick={() => (listing = !listing)}>
        <Icon shape="warn" /><span class="mono">{problems.length}</span>
      </button>
      {#if listing}
        <div class="popover" role="menu" tabindex="-1" aria-label="Problems" {@attach focusFirst} onkeydown={(e) => walk(e, 1)}>
          {#each problems as problem (problem)}
            <button role="menuitem" tabindex="-1" onclick={() => ((listing = false), desk.reveal(problem.cue))}>
              <span class="mono">{desk.places.has(problem.cue) ? short(desk.places.get(problem.cue)!.cue, desk.places) : ""}</span>
              <span>{problem.text}</span>
            </button>
          {/each}
        </div>
      {/if}
    </div>
  {/if}
  <span class={["state", (trouble || !desk.status?.device) && "lost"]} role="status" aria-label="Sound device">
    <i></i><span class="dev">{trouble ?? desk.status?.device ?? "No sound device"}</span>
    {#if desk.status?.dropouts}<span class="mono bad" title="Dropouts" aria-label="Dropouts: {desk.status.dropouts}">{desk.status.dropouts}</span>{/if}
  </span>
  {#if desk.search !== null}
    <div class="in find">
      <input
        type="search"
        aria-label="Find"
        bind:value={desk.search}
        {@attach (input) => input.focus()}
        onkeydown={(e) => e.key === "Escape" && (e.stopPropagation(), (desk.search = null))}
      />
    </div>
  {/if}
  {#if !desk.locked}
    <button class="ib" aria-label="Find" title="Find" aria-pressed={desk.search !== null} onclick={() => (desk.search = desk.search === null ? "" : null)}><Icon shape="search" /></button>
    {#if narrow}
      <button class="ib" aria-label="Inspector" title="Inspector" aria-pressed={desk.inspecting} onclick={() => (desk.inspecting = !desk.inspecting)}><Icon shape="panel" /></button>
    {/if}
  {/if}
  <button class="ib" aria-label="Settings" title="Settings" onclick={() => (desk.asking = "settings")}><Icon shape="gear" /></button>
</header>
