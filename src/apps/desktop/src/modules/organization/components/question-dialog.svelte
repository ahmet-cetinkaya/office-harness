<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<!--
  The archive and the restore question (0044 design, "Questions"): a title,
  the paragraphs of what happens, a confirm button in the primary tone because
  both can be undone, and Cancel, which takes the first focus so that a stray
  Enter does not confirm. While the request runs the dialog stays open with
  the confirm button off. A refusal shows as an alert above the buttons; a
  changed set shows as a status and the question below it is the new one.
-->
<script lang="ts">
  import Button from "$shared/ui/button.svelte";
  import Dialog from "$shared/ui/dialog.svelte";
  import DialogFooter from "$shared/ui/dialog-footer.svelte";
  import ReportButton from "$shared/ui/report-button.svelte";
  import { tick } from "svelte";

  interface Props {
    title: string;
    paragraphs: readonly string[];
    confirmLabel: string;
    /** The confirm button's text while the request runs. */
    busyLabel: string;
    isBusy: boolean;
    /** Spoken, not a failure: why the question changed. */
    status: string | null;
    /** The reason the request was refused; nothing changed. */
    alert: string | null;
    onconfirm: () => void;
    oncancel: () => void;
  }

  let {
    title,
    paragraphs,
    confirmLabel,
    busyLabel,
    isBusy,
    status,
    alert,
    onconfirm,
    oncancel,
  }: Props = $props();

  let confirmButton = $state<HTMLButtonElement | null>(null);
  let cancelButton = $state<HTMLButtonElement | null>(null);
  let wasBusy = false;

  $effect(() => {
    const finishedBusy = wasBusy && !isBusy;
    wasBusy = isBusy;
    if (!finishedBusy) return;
    void tick().then(() => confirmButton?.focus());
  });

  function cancel(): void {
    if (!isBusy) oncancel();
  }
</script>

<Dialog {title} onclose={cancel} initialFocus={cancelButton}>
  {#each paragraphs as paragraph (paragraph)}
    <p class="text-mut">{paragraph}</p>
  {/each}
  <!-- In the page from the start, so that a screen reader hears each text. -->
  <p role="status" class="text-ui text-fg">{status ?? ""}</p>
  {#if alert !== null}
    <div class="flex items-start gap-2">
      <p role="alert" class="min-w-0 flex-1 text-ui text-bad">{alert}</p>
      <!-- A fixed name: the confirm label is the app's own word. -->
      <ReportButton name="The {confirmLabel} request did not go through." />
    </div>
  {/if}
  <DialogFooter>
    <Button disabled={isBusy} onclick={onconfirm} bind:element={confirmButton}>
      {isBusy ? busyLabel : confirmLabel}
    </Button>
    <Button
      variant="secondary"
      disabled={isBusy}
      onclick={cancel}
      bind:element={cancelButton}
    >
      Cancel
    </Button>
  </DialogFooter>
</Dialog>
