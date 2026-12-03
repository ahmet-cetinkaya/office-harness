<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import Button from "$shared/ui/button.svelte";
  import FailureMessage from "$shared/ui/failure-message.svelte";
  import type { DismissFailure, NeedsYouRow } from "../../modules/needs-you";

  interface Props {
    row: NeedsYouRow;
    ondismiss: (agentId: string) => Promise<DismissFailure>;
  }

  let { row, ondismiss }: Props = $props();

  let failure = $state<DismissFailure>(null);

  async function dismiss(): Promise<void> {
    failure = await ondismiss(row.agentId);
  }
</script>

<section
  aria-label="Needs you"
  class="flex flex-col gap-2 rounded-md border border-line bg-card p-3 text-sm text-fg"
>
  <p>
    <strong>Needs you</strong>
    <span class="text-mut">{row.wait}</span>
  </p>
  <p>{row.event}</p>
  {#if failure !== null}
    <FailureMessage lead="The item did not leave." message={failure} />
  {/if}
  <div>
    <Button variant="secondary" onclick={() => void dismiss()}>
      <span aria-hidden="true">Dismiss</span>
      <span class="sr-only">Dismiss the item of {row.agentName}</span>
    </Button>
  </div>
</section>
