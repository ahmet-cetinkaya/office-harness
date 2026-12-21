<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import Button from "$shared/ui/button.svelte";
  import FailureMessage from "$shared/ui/failure-message.svelte";
  import {
    COMMENT_NOT_CONFIRMED_HINT,
    COMMENT_PICTURE_REFUSAL,
  } from "../models/board";
  import type { CommentOutcome } from "../state/board-controller";
  import MarkdownEditor from "./markdown-editor.svelte";

  interface Props {
    /** The visible name of the field, such as "Add a comment". */
    label: string;
    submitLabel: string;
    /** The start of the lead of a refusal, such as "The comment was not posted." */
    failureLead: string;
    /** The text that the box opens with; empty for a new comment. */
    initialText?: string;
    /** Sends the text; the box keeps the typed text when it was not kept. */
    onSubmit: (text: string) => Promise<CommentOutcome>;
    /** Given for an edit, which ends with Cancel; a new comment has none and
     * the box empties after a kept post. */
    onCancel?: () => void;
    onOpenLink: (address: string) => void;
  }

  let {
    label,
    submitLabel,
    failureLead,
    initialText = "",
    onSubmit,
    onCancel,
    onOpenLink,
  }: Props = $props();

  const uid = $props.id();
  const labelId = `${uid}-label`;
  const failureId = `${uid}-failure`;

  // svelte-ignore state_referenced_locally
  let typedText = $state(initialText);
  let failure = $state<string | null>(null);
  let isSending = $state(false);
  // A new key mounts a fresh editor, which is how a kept post empties the box.
  let editorKey = $state(0);

  function type(markdown: string | null): void {
    typedText = markdown ?? initialText;
  }

  function failureMessage(outcome: {
    message: string;
    isNotConfirmed: boolean;
  }) {
    return outcome.isNotConfirmed
      ? `${outcome.message} ${COMMENT_NOT_CONFIRMED_HINT}`
      : outcome.message;
  }

  async function send(): Promise<void> {
    if (isSending) return;
    isSending = true;
    failure = null;
    const outcome = await onSubmit(typedText);
    isSending = false;
    if (!outcome.saved) {
      failure = failureMessage(outcome);
      return;
    }
    if (onCancel !== undefined) return;
    typedText = "";
    editorKey += 1;
  }
</script>

<div class="flex flex-col gap-2" data-part="comment-box">
  <span id={labelId} class="text-ui font-semibold text-fg">{label}</span>
  {#key editorKey}
    <MarkdownEditor
      markdown={initialText}
      {labelId}
      errorId={failure === null ? undefined : failureId}
      placeholder="Write a comment"
      isCompact
      pictureRefusal={COMMENT_PICTURE_REFUSAL}
      onChange={type}
      {onOpenLink}
    />
  {/key}
  {#if failure !== null}
    <FailureMessage lead={failureLead} message={failure} id={failureId} />
  {/if}
  <div class="flex gap-2">
    <Button disabled={isSending} onclick={() => void send()}>
      {submitLabel}
    </Button>
    {#if onCancel !== undefined}
      <Button variant="secondary" onclick={onCancel}>Cancel</Button>
    {/if}
  </div>
</div>
