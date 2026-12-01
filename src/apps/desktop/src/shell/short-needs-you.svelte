<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import {
    EMPTY_TEXT,
    groupRows,
    type NeedsYouRow,
  } from "../modules/needs-you";

  interface Props {
    rows: NeedsYouRow[];
    /** Opens the item's agent in the agent region; the control is its origin. */
    onopen: (agentId: string, control: HTMLElement) => void;
  }

  let { rows, onopen }: Props = $props();

  const groups = $derived(groupRows(rows));

  // The visible name and wait time come first and in order, so the name
  // holds the visible text; the project and the event follow.
  function itemName(row: NeedsYouRow): string {
    const project =
      row.projectName === null ? [] : [`project ${row.projectName}`];
    return [row.agentName, row.wait, ...project, row.event].join(", ");
  }
</script>

<section aria-label="Waiting on you" class="flex min-h-0 flex-col gap-2">
  {#if groups.length === 0}
    <p class="px-3 text-sm text-mut">{EMPTY_TEXT}</p>
  {/if}
  {#each groups as group (group.id)}
    <div class="flex flex-col gap-1">
      <h3 class="px-3 text-xs font-semibold text-mut">
        {group.name} ({group.rows.length})
      </h3>
      <ul class="flex flex-col gap-1">
        {#each group.rows as row (row.agentId)}
          <li>
            <button
              type="button"
              aria-label={itemName(row)}
              class="flex min-h-11 w-full flex-col items-start rounded-md px-3 py-1 text-left text-sm text-fg hover:bg-s2 focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-foc"
              onclick={(event) => onopen(row.agentId, event.currentTarget)}
            >
              <span class="w-full truncate font-medium">{row.agentName}</span>
              <span class="text-xs text-mut">{row.wait}</span>
            </button>
          </li>
        {/each}
      </ul>
    </div>
  {/each}
</section>
