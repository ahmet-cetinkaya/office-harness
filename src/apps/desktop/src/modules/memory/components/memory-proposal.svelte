<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import Button from "$shared/ui/button.svelte";
  import { formatTimestamp } from "$shared/utils";
  import {
    changedFields,
    type EntryProposal,
    type MemoryEntry,
  } from "../models/memory-entry";
  import { authorText } from "../models/memory-text";
  import MemoryContent from "./memory-content.svelte";

  interface Props {
    entry: MemoryEntry;
    proposal: EntryProposal;
    isBusy: boolean;
    onapprove: () => void;
    onreject: () => void;
    /** Opens the form with the proposed content. */
    onedit: () => void;
  }

  let { entry, proposal, isBusy, onapprove, onreject, onedit }: Props =
    $props();

  const uid = $props.id();
  const headingId = `${uid}-heading`;
  const outdatedId = `${uid}-outdated`;
  const HEADING_CLASS = "mb-1 font-semibold text-fg";

  const isRemoval = $derived(proposal.action === "removal");
  const isOutdated = $derived(proposal.base_version !== entry.version);
  const changed = $derived(changedFields(entry, proposal));
</script>

<section
  aria-labelledby={headingId}
  class="flex flex-col gap-2 rounded-md border border-line p-3"
>
  <h4 id={headingId} class="font-semibold text-fg">
    Waiting: {authorText(proposal.author)} proposes {isRemoval
      ? "to remove this entry"
      : "a change"}
  </h4>
  <p class="text-mut">{formatTimestamp(proposal.made_at)}</p>
  {#if isRemoval}
    <p class="[overflow-wrap:anywhere]">Reason: {proposal.reason}</p>
  {:else}
    <div class="grid grid-cols-[repeat(auto-fit,minmax(14rem,1fr))] gap-3">
      <div>
        <h5 class={HEADING_CLASS}>Now</h5>
        <MemoryContent content={entry} />
      </div>
      <div>
        <h5 class={HEADING_CLASS}>Proposed</h5>
        <MemoryContent content={proposal} {changed} />
      </div>
    </div>
  {/if}
  {#if isOutdated}
    <p id={outdatedId}>
      The entry changed after this proposal, so it cannot be approved as it is.
    </p>
  {/if}
  <div class="flex flex-wrap gap-2">
    <Button
      size="compact"
      disabled={isBusy || isOutdated}
      describedby={isOutdated ? outdatedId : undefined}
      onclick={onapprove}
    >
      Approve
    </Button>
    {#if !isRemoval}
      <Button
        variant="secondary"
        size="compact"
        disabled={isBusy}
        onclick={onedit}
      >
        Edit then approve
      </Button>
    {/if}
    <Button
      variant="secondary"
      size="compact"
      disabled={isBusy}
      onclick={onreject}
    >
      Reject
    </Button>
  </div>
</section>
