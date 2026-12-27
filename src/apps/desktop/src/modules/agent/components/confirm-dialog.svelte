<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import type { Snippet } from "svelte";
  import Button from "$shared/ui/button.svelte";
  import Dialog from "$shared/ui/dialog.svelte";
  import DialogFooter from "$shared/ui/dialog-footer.svelte";
  import type { ConfirmationText } from "../services/confirmations";

  interface Props {
    text: ConfirmationText;
    /** A line of its own under the text, spoken when it changes. */
    note?: string;
    /** "waiting" while the question still reads what it asks about, "none"
     * when it could not read it, so that nothing can be confirmed. */
    confirm?: "offered" | "waiting" | "none";
    onconfirm: () => void;
    oncancel: () => void;
    /** A live region that this dialog holds while it is open, for a text that
     * must be spoken behind the modal page. */
    announcer?: Snippet;
  }

  let {
    text,
    note,
    confirm = "offered",
    onconfirm,
    oncancel,
    announcer,
  }: Props = $props();

  // Cancel takes the first focus, so a stray Enter does not confirm.
  let cancelButton = $state<HTMLButtonElement | null>(null);
</script>

<Dialog title={text.title} onclose={oncancel} initialFocus={cancelButton}>
  {@render announcer?.()}
  <p class="text-mut">{text.body} Press Escape to cancel.</p>
  {#if note !== undefined}
    <p role="status" class="text-fg">{note}</p>
  {/if}
  <DialogFooter>
    {#if confirm !== "none"}
      <Button
        variant={text.isDestructive ? "danger" : "primary"}
        disabled={confirm === "waiting"}
        onclick={onconfirm}
      >
        {text.confirmLabel}
      </Button>
    {/if}
    <Button variant="secondary" onclick={oncancel} bind:element={cancelButton}>
      Cancel
    </Button>
  </DialogFooter>
</Dialog>
