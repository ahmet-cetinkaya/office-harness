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

<!-- One line with Dismiss at its end, so the terminal below keeps its height. -->
<section
  aria-label="Needs you"
  class="flex flex-col gap-2 border-b border-hair px-3 py-1.5 text-ui text-fg shadow-[inset_3px_0_0_var(--acc)]"
>
  <div class="flex flex-wrap items-center gap-x-3 gap-y-1">
    <p class="min-w-0 flex-1 break-words">
      <strong class="font-bold">Needs you</strong>
      <span>{row.wait}</span>
      <span class="text-mut">{row.event}</span>
    </p>
    <Button size="compact" variant="secondary" onclick={() => void dismiss()}>
      <span aria-hidden="true">Dismiss</span>
      <span class="sr-only">Dismiss the item of {row.agentName}</span>
    </Button>
  </div>
  {#if failure !== null}
    <FailureMessage lead="The item did not leave." message={failure} />
  {/if}
</section>
