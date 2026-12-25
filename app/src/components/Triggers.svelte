<script lang="ts">
  import { keyName, keyOf } from "../lib/keys.ts";
  import type { MidiMatch, Trigger } from "../lib/types.ts";
  import Icon from "./Icon.svelte";
  import MidiFields from "./MidiFields.svelte";
  import Pick from "./Pick.svelte";

  let { triggers, change }: { triggers: Trigger[]; change: (triggers: Trigger[]) => void } = $props();

  let waiting = $state<number | null>(null);

  const NOTE: MidiMatch = { message: "note", channel: null, number: 60 };

  const put = (i: number, trigger: Trigger) => change(triggers.map((t, at) => (at === i ? trigger : t)));

  function key(event: KeyboardEvent, i: number): void {
    if (waiting !== i || event.key === "Tab") return;
    event.stopPropagation();
    event.preventDefault();
    if (event.key === "Escape") waiting = null;
    const pressed = keyOf(event);
    if (!pressed) return;
    waiting = null;
    put(i, { by: "key", key: pressed });
  }

  function add(): void {
    waiting = triggers.length;
    change([...triggers, { by: "key", key: "" }]);
  }
</script>

{#each triggers as trigger, i (i)}
  <div class="trigger">
    <Pick
      label="Trigger {i + 1}"
      value={trigger.by}
      options={[{ value: "key", text: "Key" }, { value: "midi", text: "MIDI" }]}
      change={(by) => put(i, by === "midi" ? { by, ...NOTE } : { by: "key", key: "" })}
    />
    {#if trigger.by === "key"}
      <button
        class="keyed"
        aria-label="Key {keyName(trigger.key)}"
        aria-pressed={waiting === i}
        {@attach (button) => (waiting === i ? button.focus() : undefined)}
        onclick={() => (waiting = i)}
        onblur={() => (waiting = null)}
        onkeydown={(e) => key(e, i)}>{waiting === i ? "Press a key" : keyName(trigger.key) || "None"}</button>
    {:else}
      <MidiFields value={trigger} change={(match) => put(i, { by: "midi", ...match })} />
    {/if}
    <button class="ib" aria-label="Remove trigger {i + 1}" title="Remove" onclick={() => change(triggers.filter((_, at) => at !== i))}><Icon shape="minus" /></button>
  </div>
{/each}
<button class="ib" aria-label="Add a trigger" title="Add a trigger" onclick={add}><Icon shape="plus" /></button>
