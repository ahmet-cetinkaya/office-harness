<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import FailureMessage from "$shared/ui/failure-message.svelte";
  import {
    base64Of,
    imageAddress,
    type Attachment,
  } from "../models/attachment";
  import {
    isTextReadable,
    textViewOf,
    tooLargeView,
    type TextView,
  } from "../models/attachment-text";
  import { visibleBodyText } from "../models/visible-body-text";
  import type { BoardController } from "../state/board-controller";

  interface Props {
    controller: BoardController;
    /** An image or a text attachment; the other kinds have no preview here. */
    attachment: Attachment;
  }

  let { controller, attachment }: Props = $props();

  type Shown =
    | { kind: "loading" }
    | { kind: "failed"; message: string }
    | { kind: "image"; address: string }
    | { kind: "text"; view: TextView };

  const LOADING_TEXT = "Loading the file";
  const NOT_A_PICTURE_TEXT = "This kind of file is not a picture.";
  const READ_FAILED_TEXT = "The file was not shown.";

  let shown = $state<Shown>({ kind: "loading" });
  const name = $derived(visibleBodyText(attachment.name));

  async function show(wanted: Attachment): Promise<Shown> {
    if (wanted.kind === "text" && !isTextReadable(wanted.size)) {
      return { kind: "text", view: tooLargeView(wanted.name, wanted.size) };
    }
    const read = await controller.readAttachmentFile(wanted.id);
    if ("failure" in read) return { kind: "failed", message: read.failure };
    if (wanted.kind !== "text") {
      const address = imageAddress(wanted.kind, base64Of(read.bytes));
      return address === null
        ? { kind: "failed", message: NOT_A_PICTURE_TEXT }
        : { kind: "image", address };
    }
    return { kind: "text", view: textViewOf(read.bytes) };
  }

  $effect(() => {
    let isCurrent = true;
    shown = { kind: "loading" };
    void show(attachment).then((result) => {
      if (isCurrent) shown = result;
    });
    return () => {
      isCurrent = false;
    };
  });
</script>

<div data-part="attachment-preview">
  {#if shown.kind === "loading"}
    <p role="status" class="text-ui text-mut">{LOADING_TEXT}</p>
  {:else if shown.kind === "failed"}
    <FailureMessage lead={READ_FAILED_TEXT} message={shown.message} />
  {:else if shown.kind === "image"}
    <!-- The one source is the data address of the checked kind. -->
    <img
      src={shown.address}
      alt="Picture {name}"
      class="max-h-96 max-w-full rounded-md border border-line object-contain"
    />
  {:else if shown.view.kind === "notice"}
    <p class="text-ui text-mut">{shown.view.text}</p>
  {:else}
    <!-- The text may be longer than the box, so the keyboard must reach it. -->
    <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
    <pre
      class="max-h-96 overflow-auto rounded-md border border-line bg-s2 p-2 font-mono text-sm whitespace-pre-wrap [unicode-bidi:isolate]"
      role="region"
      tabindex="0"
      aria-label="Content of {name}">{shown.view.text}</pre>
  {/if}
</div>
