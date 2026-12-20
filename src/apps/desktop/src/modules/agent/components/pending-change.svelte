<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import Button from "$shared/ui/button.svelte";
  import FailureMessage from "$shared/ui/failure-message.svelte";
  import {
    pendingChangeTexts,
    type PendingChange,
  } from "../models/pending-change";
  import type { FailureText } from "../state/office-controller";

  interface Props {
    change: PendingChange;
    /** Cancels the pending change; resolves to the refusal text, or null. */
    oncancel: () => Promise<FailureText>;
  }

  let { change, oncancel }: Props = $props();

  const texts = $derived(pendingChangeTexts(change));
  let failure = $state<FailureText>(null);
  let isCancelling = $state(false);

  async function cancel(): Promise<void> {
    isCancelling = true;
    failure = await oncancel();
    isCancelling = false;
  }
</script>

{#if texts.length > 0}
  <section
    aria-label="Pending change"
    class="flex flex-col gap-2 rounded-md border border-hair bg-s1 p-3"
  >
    {#each texts as text (text)}
      <p role="status" class="text-ui break-words text-fg">{text}</p>
    {/each}
    {#if failure !== null}
      <FailureMessage lead="The change was not cancelled." message={failure} />
    {/if}
    <div>
      <Button
        size="compact"
        variant="secondary"
        disabled={isCancelling}
        onclick={() => void cancel()}
      >
        Cancel change
      </Button>
    </div>
  </section>
{/if}
