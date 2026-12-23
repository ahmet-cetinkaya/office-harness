<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  interface Props {
    id: string;
    notes: string[];
  }

  let { id, notes }: Props = $props();
</script>

{#if notes.length > 0}
  <div
    {id}
    class="flex flex-col gap-0.5 text-xs [overflow-wrap:anywhere] text-mut"
  >
    {#each notes as note (note)}
      <p>{note}</p>
    {/each}
  </div>
{/if}
