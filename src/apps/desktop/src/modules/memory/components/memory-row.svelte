<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { formatTimestamp } from "$shared/utils";
  import type { MemoryItem } from "../models/memory-item";
  import {
    authorText,
    flagText,
    itemKindText,
    MARK_WORDS,
  } from "../models/memory-text";

  interface Props {
    item: MemoryItem;
    titleOf: (entryId: string) => string | null;
    onopen: (item: MemoryItem) => void;
  }

  let { item, titleOf, onopen }: Props = $props();

  /** An archived or rejected item says so in front of its marks. */
  const words = $derived([
    ...(item.state === "archived" || item.state === "rejected"
      ? [item.state]
      : []),
    ...item.marks.map((mark) => MARK_WORDS[mark]),
  ]);
</script>

<li>
  <button
    type="button"
    data-memory-item={item.item_id}
    class="flex w-full flex-col gap-0.5 rounded-md px-2 py-1.5 text-left hover:bg-s2"
    onclick={() => onopen(item)}
  >
    <span class="flex max-w-full flex-wrap items-baseline gap-x-1.5">
      <span class="[overflow-wrap:anywhere] font-medium text-fg"
        >{item.title}</span
      >
      {#each words as word (word)}
        <span class="rounded-[5px] border border-hair px-1 text-xs">{word}</span
        >
      {/each}
    </span>
    <span class="text-xs text-mut">
      {itemKindText(item)}, {authorText(item.author)}, {formatTimestamp(
        item.changed_at,
      )}
    </span>
    {#each item.flags as flag (`${flag.reason} ${flag.other_entry_id}`)}
      <span class="text-xs text-fg">{flagText(flag, titleOf)}</span>
    {/each}
  </button>
</li>
