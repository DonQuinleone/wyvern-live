<script lang="ts">
  let { text, on, change, disabled = false, quiet = false }: { text: string; on: boolean; change: (on: boolean) => void; disabled?: boolean; /** Named by the row it is in. */ quiet?: boolean } = $props();
</script>

<label class="tog"><input type="checkbox" role="switch" checked={on} {disabled} onchange={(e) => change(e.currentTarget.checked)} />{#if quiet}<span class="sr">{text}</span>{:else}{text}{/if}</label>
