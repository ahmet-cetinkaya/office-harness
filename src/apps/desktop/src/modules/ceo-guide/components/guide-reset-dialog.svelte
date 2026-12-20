<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import Button from "$shared/ui/button.svelte";
  import Dialog from "$shared/ui/dialog.svelte";
  import DialogFooter from "$shared/ui/dialog-footer.svelte";
  import { RESET_EFFECT_TEXT } from "../models/ceo-guide";

  interface Props {
    /** True while the reset is sent; the confirm action waits. */
    isResetting: boolean;
    onconfirm: () => void;
    oncancel: () => void;
  }

  let { isResetting, onconfirm, oncancel }: Props = $props();

  // Cancel takes the first focus, so a stray Enter does not reset (0073 UX).
  let cancelButton = $state<HTMLButtonElement | null>(null);
</script>

<Dialog
  title="Reset the CEO guide?"
  onclose={oncancel}
  initialFocus={cancelButton}
>
  <p class="text-mut">{RESET_EFFECT_TEXT} Press Escape to cancel.</p>
  <DialogFooter>
    <Button variant="danger" disabled={isResetting} onclick={onconfirm}>
      Reset
    </Button>
    <Button variant="secondary" onclick={oncancel} bind:element={cancelButton}>
      Cancel
    </Button>
  </DialogFooter>
</Dialog>
