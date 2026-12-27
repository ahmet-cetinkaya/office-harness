<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<!-- What agents proposed about an entry and the person rejected (0101/FR-001). -->
<script lang="ts">
  import { formatTimestamp } from "$shared/utils";
  import type { EntryProposal } from "../models/memory-entry";
  import { authorText } from "../models/memory-text";
  import MemoryContent from "./memory-content.svelte";

  interface Props {
    proposals: readonly EntryProposal[];
  }

  let { proposals }: Props = $props();

  const uid = $props.id();
  const headingId = `${uid}-heading`;
</script>

<section aria-labelledby={headingId} class="flex flex-col gap-2">
  <h4 id={headingId} class="font-semibold text-fg">Rejected proposals</h4>
  <ul class="flex flex-col gap-2">
    {#each proposals as proposal (proposal.item_id)}
      <li class="flex flex-col gap-1 rounded-md border border-hair p-2">
        <p>
          Rejected: {authorText(proposal.author)} proposed {proposal.action ===
          "removal"
            ? "to remove this entry"
            : "a change"}, {formatTimestamp(proposal.made_at)}
        </p>
        {#if proposal.action === "removal"}
          <p class="[overflow-wrap:anywhere]">Reason: {proposal.reason}</p>
        {:else}
          <MemoryContent content={proposal} />
        {/if}
      </li>
    {/each}
  </ul>
</section>
