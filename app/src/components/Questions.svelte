<script lang="ts">
  import { desk } from "../lib/desk.svelte.ts";
  import Dialog from "./Dialog.svelte";
  import Field from "./Field.svelte";
  import Row from "./Row.svelte";
  import Settings from "./Settings.svelte";

  let from = $state(1);
  let step = $state(1);

  const close = () => (desk.asking = null);
  const number = (text: string) => (/^\d+(\.\d+)?$/.test(text.trim()) ? Number(text) : null);

  async function finish(save: boolean): Promise<void> {
    const { asking } = desk;
    if (asking === null || typeof asking === "string") return;
    close();
    if (!save || (await desk.save())) asking.then();
  }
</script>

{#if desk.asking === "settings"}
  <Settings {close} />
{:else if desk.asking === "renumber"}
  <Dialog title="Renumber {desk.selected.length} cue{desk.selected.length === 1 ? '' : 's'}" small {close}>
    <div class="sec">
      <Row name="First"><Field label="First" value={from} write={String} read={number} change={(n) => (from = n)} /></Row>
      <Row name="Step"><Field label="Step" value={step} write={String} read={number} change={(n) => (step = n)} /></Row>
    </div>
    <footer><button class="btn primary" onclick={() => (void desk.edit({ do: "renumber", cues: desk.selected, from, step }), close())}>Renumber</button></footer>
  </Dialog>
{:else if desk.asking === "recover"}
  <Dialog title="Recover the last unsaved show?" small {close}>
    <footer>
      <button class="btn" onclick={() => (void desk.forgetRecovery(), close())}>Discard</button>
      <button class="btn primary" onclick={() => (void desk.recover(), close())}>Recover</button>
    </footer>
  </Dialog>
{:else if desk.asking?.why === "running"}
  <Dialog title="Stop the running cues?" small {close}>
    <footer>
      <button class="btn" onclick={() => void finish(false)}>Stop</button>
      <button class="btn primary" onclick={close}>Keep running</button>
    </footer>
  </Dialog>
{:else if desk.asking}
  <Dialog title="Save changes to {desk.name}?" small {close}>
    <footer>
      <button class="btn" onclick={() => void finish(false)}>Don't save</button>
      <button class="btn" onclick={close}>Cancel</button>
      <button class="btn primary" onclick={() => void finish(true)}>Save</button>
    </footer>
  </Dialog>
{/if}
