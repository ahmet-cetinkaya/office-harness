<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import Button from "$shared/ui/button.svelte";
  import Dialog from "$shared/ui/dialog.svelte";
  import DialogFooter from "$shared/ui/dialog-footer.svelte";

  interface Props {
    onconfirm: () => void;
    oncancel: () => void;
  }

  let { onconfirm, oncancel }: Props = $props();
</script>

<Dialog title="Export templates" onclose={oncancel}>
  <p class="text-mut">
    The file leaves out every environment value. Flags and startup prompts are
    written as they are, so remove a secret from them first. Press Escape to
    cancel.
  </p>
  <DialogFooter>
    <Button onclick={onconfirm}>Choose a file and export</Button>
    <Button variant="secondary" onclick={oncancel}>Cancel</Button>
  </DialogFooter>
</Dialog>
