<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import type { Snippet } from "svelte";
  import Button from "$shared/ui/button.svelte";
  import Dialog from "$shared/ui/dialog.svelte";
  import type { ConfirmationText } from "../services/confirmations";

  interface Props {
    text: ConfirmationText;
    onconfirm: () => void;
    oncancel: () => void;
    /** A live region that this dialog holds while it is open, for a text that
     * must be spoken behind the modal page. */
    announcer?: Snippet;
  }

  let { text, onconfirm, oncancel, announcer }: Props = $props();

  // Cancel takes the first focus, so a stray Enter does not confirm.
  let cancelButton = $state<HTMLButtonElement | null>(null);
</script>

<Dialog title={text.title} onclose={oncancel} initialFocus={cancelButton}>
  {@render announcer?.()}
  <p class="text-neutral-700">{text.body} Press Escape to cancel.</p>
  <div class="flex flex-wrap gap-3">
    <Button
      variant={text.isDestructive ? "danger" : "primary"}
      onclick={onconfirm}
    >
      {text.confirmLabel}
    </Button>
    <Button variant="secondary" onclick={oncancel} bind:element={cancelButton}>
      Cancel
    </Button>
  </div>
</Dialog>
