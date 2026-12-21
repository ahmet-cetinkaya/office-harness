<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import FailureMessage from "$shared/ui/failure-message.svelte";
  import { trayCountText } from "../models/tray";

  interface Props {
    count: number;
    isOpen: boolean;
    /** The id of the list that Show and Hide controls. */
    listId: string;
    /** Why the last add was refused, or null. */
    refusal: string | null;
    ontoggle: () => void;
  }

  let { count, isOpen, listId, refusal, ontoggle }: Props = $props();
</script>

<div class="border-b border-hair px-3 py-1.5">
  <div class="flex min-h-6 items-center gap-2 text-ui">
    <span class="font-medium text-fg">{trayCountText(count)}</span>
    <button
      type="button"
      aria-expanded={isOpen}
      aria-controls={listId}
      onclick={ontoggle}
      class="min-h-6 rounded-md border border-line px-2 text-xs text-fg hover:bg-s2"
    >
      {isOpen ? "Hide" : "Show"}
    </button>
  </div>
  {#if refusal !== null}
    <FailureMessage
      lead="The reference was not added."
      message={refusal}
      isReportable={false}
    />
  {/if}
</div>
