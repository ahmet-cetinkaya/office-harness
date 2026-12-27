<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { tick } from "svelte";
  import { dataFolderPlatform } from "../../../core/connection/data-folder-place";
  import type { Attachment } from "../models/attachment";
  import { createAttachmentCopies } from "../services/attachment-copies";
  import type { BoardController } from "../state/board-controller";
  import AttachmentList from "./attachment-list.svelte";
  import UploadNotices from "./upload-notices.svelte";

  interface Props {
    controller: BoardController;
    attachments: Attachment[];
    /** The files that the office has not answered for yet. */
    uploadingCount: number;
    /** The refusals of the last files, each with the file and the rule. */
    failures: string[];
    onAdd: (files: File[]) => void;
    /** Called with an attachment that the office removed. */
    onRemoved: (attachmentId: string) => void;
  }

  let {
    controller,
    attachments,
    uploadingCount,
    failures,
    onAdd,
    onRemoved,
  }: Props = $props();

  const uid = $props.id();
  const copies = createAttachmentCopies();
  // The web view of Linux does not hand dropped files to the app.
  const HINT_TEXT =
    dataFolderPlatform() === "linux"
      ? "You can also paste an image."
      : "You can also drop files on this page or paste an image.";

  let picker = $state<HTMLInputElement | null>(null);
  let addButton = $state<HTMLButtonElement | null>(null);

  function pick(): void {
    picker?.click();
  }

  function addPicked(): void {
    if (picker === null) return;
    onAdd([...(picker.files ?? [])]);
    // The same file can be picked again after a refusal.
    picker.value = "";
  }

  // The focus goes to the button that adds files once the row is gone, so it
  // never falls to the page.
  async function remove(attachment: Attachment): Promise<string | null> {
    const outcome = await controller.removeAttachment(attachment.id);
    if (!outcome.removed) return outcome.message;
    onRemoved(attachment.id);
    await tick();
    addButton?.focus();
    return null;
  }
</script>

<section
  class="flex flex-col gap-2 border-t border-hair pt-3"
  aria-labelledby="{uid}-heading"
>
  <h3 id="{uid}-heading" class="text-xs font-semibold text-mut">Attachments</h3>
  <AttachmentList {controller} {copies} {attachments} onRemove={remove} />
  <UploadNotices {uploadingCount} {failures} />
  <div>
    <input
      bind:this={picker}
      type="file"
      multiple
      hidden
      aria-label="Files to attach"
      onchange={addPicked}
    />
    <button
      bind:this={addButton}
      type="button"
      title={HINT_TEXT}
      class="inline-flex min-h-6 items-center gap-1.5 rounded-md px-1.5 text-xs text-mut hover:bg-s2 hover:text-fg"
      onclick={pick}
    >
      <svg
        aria-hidden="true"
        viewBox="0 0 20 20"
        class="size-3.5 fill-none stroke-current stroke-[1.8]"
        stroke-linecap="round"
      >
        <path d="M10 4v12M4 10h12" />
      </svg>
      Attach
    </button>
  </div>
</section>
