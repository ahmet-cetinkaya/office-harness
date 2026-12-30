<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<!-- The entries that an entry links to, and those that link to it. -->
<script lang="ts">
  import { targetsOf } from "../models/linked-text";
  import type { MemoryScope } from "../models/memory-scope";
  import type { EntryLinks, LinkedEntry } from "../models/memory-entry";

  interface Props {
    entry: EntryLinks;
    onopenentry: (entryId: string) => void;
    /** The name of a memory, or null while the window does not know it. */
    nameOfPlace: (scope: MemoryScope) => string | null;
  }

  let { entry, onopenentry, nameOfPlace }: Props = $props();

  const targets = $derived(targetsOf(entry.links));
</script>

{#snippet list(heading: string, entries: LinkedEntry[], more: number)}
  {#if entries.length > 0}
    <section class="flex flex-col gap-1">
      <h4 class="font-semibold text-fg">{heading}</h4>
      <ul class="-mx-2 flex flex-col">
        {#each entries as linked (linked.entry_id)}
          <li>
            <button
              type="button"
              class="w-full [overflow-wrap:anywhere] rounded-md px-2 py-1 text-left text-fg hover:bg-s2"
              onclick={() => onopenentry(linked.entry_id)}
            >
              {linked.title}
              <span class="text-xs text-mut">{nameOfPlace(linked.scope)}</span>
            </button>
          </li>
        {/each}
      </ul>
      {#if more > 0}
        <p class="text-mut">and {more} more</p>
      {/if}
    </section>
  {/if}
{/snippet}

{@render list("Links to", targets, 0)}
{@render list("Linked from", entry.linked_from, entry.linked_from_more)}
