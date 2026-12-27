<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import Button from "$shared/ui/button.svelte";
  import Dialog from "$shared/ui/dialog.svelte";
  import DialogFooter from "$shared/ui/dialog-footer.svelte";
  import {
    countsText,
    memoryInFileText,
    sizeText,
    type PreparedExport,
  } from "../models/office-result";

  interface Props {
    prepared: PreparedExport;
    isBusy: boolean;
    onconfirm: () => void;
    oncancel: () => void;
  }

  let { prepared, isBusy, onconfirm, oncancel }: Props = $props();

  // The explanation takes the opening focus, so one Enter cannot write a file
  // that the person has not read about.
  let explanation = $state<HTMLElement | null>(null);
  const notice = $derived(prepared.notice);
</script>

<Dialog title="Export office" onclose={oncancel} initialFocus={explanation}>
  <p bind:this={explanation} tabindex="-1" class="text-mut">
    The file will hold {countsText(prepared.counts)}, {sizeText(
      prepared.size_bytes,
    )} in all. Keep it private: only you can read it on this computer. Press Escape
    to cancel.
  </p>
  <section aria-labelledby="export-not-held" class="flex flex-col gap-1">
    <h3 id="export-not-held" class="text-ui font-semibold text-fg">
      What the file does not hold
    </h3>
    <ul class="list-disc pl-5 text-ui text-fg">
      {#each notice.not_held as kind (kind)}
        <li>{kind}</li>
      {/each}
    </ul>
    <p class="text-ui text-fg">{memoryInFileText(prepared.memory_left_out)}</p>
  </section>
  <section aria-labelledby="export-changed" class="flex flex-col gap-1">
    <h3 id="export-changed" class="text-ui font-semibold text-fg">
      What the file changes
    </h3>
    <ul class="list-disc pl-5 text-ui text-fg">
      <li>
        {notice.environment_values_emptied}
        {notice.environment_values_emptied === 1
          ? "environment value is"
          : "environment values are"} left empty.
      </li>
      <li>
        {notice.placeholders_made_nameless}
        {notice.placeholders_made_nameless === 1
          ? "secret placeholder loses its"
          : "secret placeholders lose their"} secret name.
      </li>
    </ul>
  </section>
  <section aria-labelledby="export-as-is" class="flex flex-col gap-1">
    <h3 id="export-as-is" class="text-ui font-semibold text-fg">
      Written as it is, so remove a secret from it first
    </h3>
    <ul class="list-disc pl-5 text-ui text-fg">
      {#each notice.written_as_is as kind (kind)}
        <li>{kind}</li>
      {/each}
    </ul>
  </section>
  <DialogFooter>
    <Button disabled={isBusy} onclick={onconfirm}>Choose file</Button>
    <Button variant="secondary" disabled={isBusy} onclick={oncancel}
      >Cancel</Button
    >
  </DialogFooter>
</Dialog>
