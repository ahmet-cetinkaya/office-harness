<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import Button from "$shared/ui/button.svelte";
  import Dialog from "$shared/ui/dialog.svelte";
  import DialogFooter from "$shared/ui/dialog-footer.svelte";
  import FailureMessage from "$shared/ui/failure-message.svelte";
  import type { ActionResult } from "../state/memory-tab-controller";

  interface Props {
    /** The title of the entry that the question names. */
    entryTitle: string;
    remove: () => Promise<ActionResult>;
    ondeleted: () => void;
    oncancel: () => void;
  }

  let { entryTitle, remove, ondeleted, oncancel }: Props = $props();

  let cancelButton = $state<HTMLButtonElement | null>(null);
  let isDeleting = $state(false);
  let failure = $state<string | null>(null);

  async function confirm(): Promise<void> {
    isDeleting = true;
    const result = await remove();
    // After a delete the button stays unavailable until the page is left.
    if (result.kind === "done") {
      ondeleted();
      return;
    }
    isDeleting = false;
    failure = result.message;
  }
</script>

<Dialog
  title="Delete this entry permanently?"
  onclose={oncancel}
  initialFocus={cancelButton}
>
  <p class="[overflow-wrap:anywhere] font-medium">{entryTitle}</p>
  <p class="text-mut">
    It goes with all its versions and proposals. This cannot be undone.
  </p>
  {#if failure !== null}
    <FailureMessage lead="The entry was not deleted." message={failure} />
  {/if}
  <DialogFooter>
    <Button
      variant="danger"
      disabled={isDeleting}
      onclick={() => void confirm()}
    >
      Delete permanently
    </Button>
    <Button variant="secondary" bind:element={cancelButton} onclick={oncancel}>
      Cancel
    </Button>
  </DialogFooter>
</Dialog>
