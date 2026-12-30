<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<!-- The text of an entry with its links as controls (0119/FR-010). It is plain
  text else: an entry can hold any text of an agent (0015/FR-003). -->
<script lang="ts">
  import { partsOf } from "../models/linked-text";
  import type { EntryLink } from "../models/memory-entry";

  interface Props {
    text: string;
    links: EntryLink[];
    onopenentry?: (entryId: string) => void;
  }

  let { text, links, onopenentry }: Props = $props();

  const parts = $derived(
    onopenentry === undefined
      ? [{ kind: "plain" as const, text }]
      : partsOf(text, links),
  );
</script>

<!-- prettier-ignore -->
<p class="[overflow-wrap:anywhere] whitespace-pre-wrap">{#each parts as part, index (index)}{#if part.kind === "link"}<button
      type="button"
      class="cursor-pointer text-left text-pri underline underline-offset-2"
      onclick={() => onopenentry?.(part.target.entry_id)}>{part.text}</button>{:else if part.kind === "dead"}<span
      class="border-b border-dotted border-mut"
      title="No entry with this title">{part.text}<span class="sr-only"> (No entry with this title)</span></span>{:else}{part.text}{/if}{/each}</p>
