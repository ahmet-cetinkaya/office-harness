<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { cutText } from "./agent-region-model";

  interface Item {
    label: string;
    text: string;
  }

  interface Props {
    /** Program, project, role and parent, and working folder, in this order. */
    items: Item[];
  }

  let { items }: Props = $props();
</script>

<!-- A long text is cut with a visible sign; the full text is read aloud. -->
<ul
  class="flex flex-wrap gap-x-3 gap-y-0.5 text-xs text-fg"
  aria-label="Agent summary"
>
  {#each items as item (item.label)}
    {@const line = cutText(item.text)}
    <li class="min-w-0">
      <span class="text-mut">{item.label}</span>
      {#if line.isCut}
        <span aria-hidden="true">{line.shown}</span>
        <span class="sr-only">{line.full}</span>
      {:else}
        <span>{line.full}</span>
      {/if}
    </li>
  {/each}
</ul>
