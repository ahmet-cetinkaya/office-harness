<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import Button from "$shared/ui/button.svelte";
  import Dialog from "$shared/ui/dialog.svelte";
  import DialogFooter from "$shared/ui/dialog-footer.svelte";
  import { APPROVAL_RISK_TEXT } from "../models/ceo-guide";

  interface Props {
    onconfirm: () => void;
    oncancel: () => void;
  }

  let { onconfirm, oncancel }: Props = $props();

  // Cancel takes the first focus, so a stray Enter does not approve (0073 UX).
  let cancelButton = $state<HTMLButtonElement | null>(null);
</script>

<Dialog
  title="Edit the CEO guide?"
  onclose={oncancel}
  initialFocus={cancelButton}
>
  <p class="text-mut">{APPROVAL_RISK_TEXT} Press Escape to cancel.</p>
  <DialogFooter>
    <Button variant="danger" onclick={onconfirm}>I understand, edit</Button>
    <Button variant="secondary" onclick={oncancel} bind:element={cancelButton}>
      Cancel
    </Button>
  </DialogFooter>
</Dialog>
