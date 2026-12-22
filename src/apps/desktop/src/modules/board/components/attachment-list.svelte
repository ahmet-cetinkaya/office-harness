<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import type { Attachment } from "../models/attachment";
  import type { createAttachmentCopies } from "../services/attachment-copies";
  import type { BoardController } from "../state/board-controller";
  import AttachmentRow from "./attachment-row.svelte";

  interface Props {
    controller: BoardController;
    copies: ReturnType<typeof createAttachmentCopies>;
    /** Oldest first. */
    attachments: Attachment[];
    /** Removes the attachment; resolves to why it was not removed, or null. */
    onRemove: (attachment: Attachment) => Promise<string | null>;
  }

  let { controller, copies, attachments, onRemove }: Props = $props();

  const NO_ATTACHMENTS_TEXT = "No attachments yet";
</script>

{#if attachments.length === 0}
  <p class="text-ui text-mut">{NO_ATTACHMENTS_TEXT}</p>
{:else}
  <ul class="flex flex-col gap-3" data-part="attachments">
    {#each attachments as attachment (attachment.id)}
      <AttachmentRow {controller} {copies} {attachment} {onRemove} />
    {/each}
  </ul>
{/if}
