<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import {
    EMPTY_TEXT,
    groupRows,
    type NeedsYouRow,
  } from "../modules/needs-you";
  import { shortWait, spokenWait } from "./short-wait";

  interface Props {
    rows: NeedsYouRow[];
    /** Opens the item's agent in the agent region; the control is its origin. */
    onopen: (agentId: string, control: HTMLElement) => void;
  }

  let { rows, onopen }: Props = $props();

  const groups = $derived(groupRows(rows));

  // The visible name and short wait time come first and in order, so the
  // name holds the visible text; the spoken wait time follows because "50s"
  // reads as "fifties"; the project and the event come last.
  function itemName(row: NeedsYouRow): string {
    const project =
      row.projectName === null ? [] : [`project ${row.projectName}`];
    return [
      row.agentName,
      shortWait(row.wait),
      spokenWait(row.wait),
      ...project,
      row.event,
    ].join(", ");
  }
</script>

<section aria-label="Waiting on you" class="flex min-h-0 flex-col gap-1">
  {#if groups.length === 0}
    <p class="px-2 text-sm text-mut">{EMPTY_TEXT}</p>
  {/if}
  {#each groups as group (group.id)}
    <div class="flex flex-col">
      <h3 class="flex gap-1 px-2 pt-1.5 pb-0.5 text-xs text-mut">
        {group.name}
        <span>{group.rows.length}</span>
      </h3>
      <ul class="flex flex-col">
        {#each group.rows as row (row.agentId)}
          <li>
            <button
              type="button"
              aria-label={itemName(row)}
              class="flex h-7 w-full items-center justify-between gap-2 rounded-md px-2 text-left text-sm text-fg hover:bg-s2"
              onclick={(event) => onopen(row.agentId, event.currentTarget)}
            >
              <span class="min-w-0 truncate font-mono">{row.agentName}</span>
              <span class="shrink-0 text-xs text-mut"
                >{shortWait(row.wait)}</span
              >
            </button>
          </li>
        {/each}
      </ul>
    </div>
  {/each}
</section>
