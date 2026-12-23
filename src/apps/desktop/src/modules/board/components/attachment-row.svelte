<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { tick } from "svelte";
  import Button from "$shared/ui/button.svelte";
  import FailureMessage from "$shared/ui/failure-message.svelte";
  import {
    kindText,
    sizeText,
    viewOf,
    type Attachment,
  } from "../models/attachment";
  import { timeLook } from "../models/board";
  import { visibleBodyText } from "../models/visible-body-text";
  import type { createAttachmentCopies } from "../services/attachment-copies";
  import type { BoardController } from "../state/board-controller";
  import AttachmentPreview from "./attachment-preview.svelte";

  interface Props {
    controller: BoardController;
    copies: ReturnType<typeof createAttachmentCopies>;
    attachment: Attachment;
    /** Removes the attachment; resolves to why it was not removed, or null. */
    onRemove: (attachment: Attachment) => Promise<string | null>;
  }

  let { controller, copies, attachment, onRemove }: Props = $props();

  const PERSON_NAME = "You";
  const MISSING_TEXT = "missing";
  const OPEN_PDF_LABEL = "Open with the system program";
  const SAVE_LABEL = "Save a copy";
  const REMOVE_FAILED_TEXT = "The attachment was not removed.";
  const OPEN_FAILED_TEXT = "The PDF was not opened.";
  const SAVE_FAILED_TEXT = "The copy was not saved.";

  const view = $derived(viewOf(attachment.kind));
  const name = $derived(visibleBodyText(attachment.name));
  const authorName = $derived(
    attachment.author.kind === "person" ? PERSON_NAME : attachment.author.name,
  );
  const created = $derived(timeLook(attachment.createdAt, Date.now()));
  const isPreviewable = $derived(view === "image" || view === "text");

  // The chip holds the name and the size; the rest shows when it is activated.
  let isOpen = $state(false);
  let isShown = $state(false);
  let isConfirming = $state(false);
  let failure = $state<{
    action: "remove" | "open" | "save";
    message: string;
  } | null>(null);
  let status = $state<string | null>(null);
  let keepButton = $state<HTMLButtonElement | null>(null);

  async function askToRemove(): Promise<void> {
    failure = null;
    isConfirming = true;
    await tick();
    keepButton?.focus();
  }

  async function remove(): Promise<void> {
    isConfirming = false;
    const message = await onRemove(attachment);
    if (message !== null) {
      failure = { action: "remove", message };
    }
  }

  async function openPdf(): Promise<void> {
    failure = null;
    status = null;
    const read = await controller.readAttachmentFile(attachment.id);
    if ("failure" in read) {
      failure = { action: "open", message: read.failure };
      return;
    }
    const result = await copies.openPdf(read.bytes);
    if (!result.isDone) {
      failure = { action: "open", message: result.message };
    }
  }

  async function save(): Promise<void> {
    failure = null;
    status = null;
    const result = await copies.save(attachment.id, attachment.name);
    if (!result.isDone) {
      failure = { action: "save", message: result.message };
      return;
    }
    if (result.savedName !== null) {
      status = `Saved a copy as ${visibleBodyText(result.savedName)}`;
    }
  }
</script>

<li
  class="flex max-w-full flex-col gap-2 {isOpen
    ? 'basis-full rounded-lg border border-hair p-2'
    : ''}"
  data-part="attachment"
  data-attachment-id={attachment.id}
>
  <button
    type="button"
    aria-expanded={isOpen}
    class="inline-flex min-h-7 max-w-full items-center gap-1.5 self-start rounded-lg border border-hair px-2.5 text-left text-ui hover:bg-s2"
    onclick={() => (isOpen = !isOpen)}
  >
    <svg
      aria-hidden="true"
      viewBox="0 0 20 20"
      class="size-4 shrink-0 fill-none stroke-current stroke-[1.5]"
      stroke-linejoin="round"
    >
      <path d="M5 3h7l3 3v11H5Z" />
    </svg>
    <span
      class="min-w-0 [unicode-bidi:isolate] break-all"
      data-part="attachment-name">{name}</span
    >
    <span class="shrink-0 text-xs text-mut" data-part="attachment-size"
      >{sizeText(attachment.size)}</span
    >
    {#if attachment.isMissing}
      <strong class="shrink-0 text-bad" data-part="attachment-missing"
        >{MISSING_TEXT}</strong
      >
    {/if}
  </button>
  {#if isOpen}
    <p class="flex flex-wrap items-baseline gap-x-2 text-ui">
      <span class="text-mut" data-part="attachment-kind"
        >{kindText(attachment.kind)}</span
      >
      <span class="[unicode-bidi:isolate]" data-part="attachment-author"
        >{authorName}</span
      >
      {#if created !== null}
        <time class="text-mut" datetime={created.iso} title={created.full}
          >{created.relative}</time
        >
      {/if}
    </p>
  {/if}
  {#if isOpen && isShown && isPreviewable && !attachment.isMissing}
    <AttachmentPreview {controller} {attachment} />
  {/if}
  {#if isConfirming && isOpen}
    <div
      role="group"
      aria-label="Remove the attachment {name}?"
      class="flex flex-wrap items-center gap-2"
    >
      <p class="text-ui font-semibold text-fg">
        Remove <span class="[unicode-bidi:isolate]">{name}</span>? The file
        leaves the office. It cannot be undone.
      </p>
      <Button variant="danger" onclick={() => void remove()}>Remove</Button>
      <Button
        bind:element={keepButton}
        variant="secondary"
        onclick={() => (isConfirming = false)}>Keep</Button
      >
    </div>
  {:else if isOpen}
    <div class="flex flex-wrap gap-2" data-part="attachment-actions">
      {#if !attachment.isMissing}
        {#if isPreviewable}
          <Button
            size="compact"
            variant="secondary"
            pressed={isShown}
            onclick={() => (isShown = !isShown)}
            >{isShown ? "Hide" : "Show"}<span class="sr-only">
              {name}</span
            ></Button
          >
        {/if}
        {#if view === "pdf"}
          <Button
            size="compact"
            variant="secondary"
            onclick={() => void openPdf()}
            >{OPEN_PDF_LABEL}<span class="sr-only"> {name}</span></Button
          >
        {/if}
        {#if view === "pdf" || view === "zip"}
          <Button size="compact" variant="secondary" onclick={() => void save()}
            >{SAVE_LABEL}<span class="sr-only"> {name}</span></Button
          >
        {/if}
      {/if}
      <Button
        size="compact"
        variant="outline-danger"
        onclick={() => void askToRemove()}
        >Remove<span class="sr-only"> {name}</span></Button
      >
    </div>
  {/if}
  {#if status !== null}
    <p role="status" class="text-ui text-mut">{status}</p>
  {/if}
  {#if failure !== null}
    {#if failure.action === "remove"}
      <FailureMessage lead={REMOVE_FAILED_TEXT} message={failure.message} />
    {:else if failure.action === "open"}
      <FailureMessage lead={OPEN_FAILED_TEXT} message={failure.message} />
    {:else}
      <FailureMessage lead={SAVE_FAILED_TEXT} message={failure.message} />
    {/if}
  {/if}
</li>
