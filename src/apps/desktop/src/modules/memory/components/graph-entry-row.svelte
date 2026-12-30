<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<!-- One entry of the office, in the list and beside the graph. -->
<script lang="ts">
  import { formatTimestamp } from "$shared/utils";
  import { isWaiting, type GraphEntry } from "../models/memory-graph";
  import { authorText, MARK_WORDS } from "../models/memory-text";
  import KindSign from "./kind-sign.svelte";

  interface Props {
    entry: GraphEntry;
    /** The memory of the entry; null where the list says it already. */
    place: string | null;
    isOpen: boolean;
    /** Says when the entry last changed. */
    hasTime?: boolean;
    onopen: (entryId: string) => void;
    /** The pointer or the focus came to the row, or left it (null). */
    onpoint?: (entryId: string | null) => void;
  }

  let {
    entry,
    place,
    isOpen,
    hasTime = false,
    onopen,
    onpoint,
  }: Props = $props();

  const waits = $derived(isWaiting(entry));
  const words = $derived([
    ...(waits ? [MARK_WORDS.waiting] : []),
    ...entry.marks
      .filter((mark) => mark !== "waiting")
      .map((mark) => MARK_WORDS[mark]),
  ]);
  const about = $derived(
    [
      entry.kind,
      authorText(entry.author),
      place,
      hasTime ? formatTimestamp(entry.changed_at) : null,
    ]
      .filter((part) => part !== null)
      .join(", "),
  );
</script>

<li>
  <button
    type="button"
    data-graph-entry={entry.entry_id}
    aria-current={isOpen ? "true" : undefined}
    class="flex w-full gap-2 rounded-md px-2 py-1.5 text-left hover:bg-s2 aria-[current=true]:bg-s2 aria-[current=true]:shadow-[inset_2px_0_0_var(--pri)]"
    onclick={() => onopen(entry.entry_id)}
    onpointerenter={() => onpoint?.(entry.entry_id)}
    onpointerleave={() => onpoint?.(null)}
    onfocus={() => onpoint?.(entry.entry_id)}
    onblur={() => onpoint?.(null)}
  >
    <span class="pt-1"><KindSign kind={entry.kind} isWaiting={waits} /></span>
    <span class="flex min-w-0 flex-1 flex-col gap-0.5">
      <span class="flex flex-wrap items-baseline gap-x-1.5">
        <span class="[overflow-wrap:anywhere] font-medium text-fg"
          >{entry.title}</span
        >
        {#each words as word (word)}
          <span
            class="rounded-[5px] border px-1 text-xs {word ===
            MARK_WORDS.waiting
              ? 'border-acc text-acc'
              : 'border-hair'}">{word}</span
          >
        {/each}
      </span>
      <span class="[overflow-wrap:anywhere] text-xs text-mut">{about}</span>
    </span>
  </button>
</li>
