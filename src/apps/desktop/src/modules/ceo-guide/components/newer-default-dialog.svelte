<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import Button from "$shared/ui/button.svelte";
  import Dialog from "$shared/ui/dialog.svelte";
  import DialogFooter from "$shared/ui/dialog-footer.svelte";
  import { FIELD_CLASS } from "$shared/ui/field-class";

  interface Props {
    /** The default guide that comes with the app, read-only. */
    defaultText: string;
    onclose: () => void;
  }

  let { defaultText, onclose }: Props = $props();

  const TEXT_ID = "newer-default-text";
  let closeButton = $state<HTMLButtonElement | null>(null);
</script>

<Dialog title="The newer default guide" {onclose} initialFocus={closeButton}>
  <p class="text-mut">
    This is the default guide of this version. Your custom guide stays in force
    until you reset it or edit it.
  </p>
  <label for={TEXT_ID} class="sr-only">The newer default guide</label>
  <textarea
    id={TEXT_ID}
    readonly
    aria-readonly="true"
    rows="12"
    value={defaultText}
    class={`${FIELD_CLASS} w-full resize-y whitespace-pre-wrap`}></textarea>
  <DialogFooter>
    <Button variant="secondary" onclick={onclose} bind:element={closeButton}>
      Close
    </Button>
  </DialogFooter>
</Dialog>
