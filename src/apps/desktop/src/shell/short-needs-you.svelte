<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import type { Agent } from "../modules/agent";
  import {
    EMPTY_TEXT,
    groupRows,
    type NeedsYouRow,
  } from "../modules/needs-you";
  import Character from "./assets/characters/character.svelte";
  import { shortWait, spokenWait } from "./short-wait";

  interface Props {
    rows: NeedsYouRow[];
    /** The agents of the office, for the character before each name. */
    agents: readonly Agent[];
    /** Opens the item's agent in the agent region; the control is its origin. */
    onopen: (agentId: string, control: HTMLElement) => void;
  }

  let { rows, agents, onopen }: Props = $props();

  const groups = $derived(groupRows(rows));
  const agentById = $derived(new Map(agents.map((agent) => [agent.id, agent])));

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
    <p
      class="mx-1 flex items-center gap-2 rounded-md border border-dashed border-hair px-2 py-1.5 text-ui text-mut"
    >
      <svg
        aria-hidden="true"
        viewBox="0 0 24 24"
        class="h-4 w-4 shrink-0 fill-none stroke-current stroke-[1.75]"
        stroke-linecap="round"
        stroke-linejoin="round"
      >
        <path d="M5 12.5l4.5 4.5L19 7.5" />
      </svg>
      {EMPTY_TEXT}
    </p>
  {/if}
  {#each groups as group (group.id)}
    <div class="flex flex-col">
      <h3 class="flex gap-1 px-2 pt-3 pb-1 text-xs text-mut">
        {group.name}
        <span>{group.rows.length}</span>
      </h3>
      <ul class="flex flex-col gap-px">
        {#each group.rows as row (row.agentId)}
          {@const agent = agentById.get(row.agentId)}
          <li>
            <button
              type="button"
              aria-label={itemName(row)}
              class="flex h-7 w-full items-center justify-between gap-2 rounded-md px-2 text-left text-ui text-fg hover:bg-s2"
              onclick={(event) => onopen(row.agentId, event.currentTarget)}
            >
              <span class="flex min-w-0 items-center gap-1.5">
                {#if agent !== undefined}
                  <span class="block w-[18px] shrink-0">
                    <Character command={agent.command} status={agent.status} />
                  </span>
                {/if}
                <span class="min-w-0 truncate font-mono text-xs"
                  >{row.agentName}</span
                >
              </span>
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
