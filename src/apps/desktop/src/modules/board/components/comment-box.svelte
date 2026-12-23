<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { untrack } from "svelte";
  import Button from "$shared/ui/button.svelte";
  import FailureMessage from "$shared/ui/failure-message.svelte";
  import { watchFocusLeaving } from "$shared/ui/focus-watch";
  import {
    COMMENT_NOT_CONFIRMED_HINT,
    COMMENT_PICTURE_REFUSAL,
  } from "../models/board";
  import type { MentionAgent } from "../models/mention";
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
    /** Names the box: "new", or the id of the edited comment. */
    boxId: string;
    /** Typed text from before, which the box opens with again. */
    keptText?: string;
    /** True while a send of this box from before it was drawn again waits. */
    isSendingElsewhere?: boolean;
    /** Called when that send kept the text of an edit, which then ends. */
    onKeptElsewhere?: () => void;
    /** Sends the text; the box keeps the typed text when it was not kept. */
    onSubmit: (text: string) => Promise<CommentOutcome>;
    /** Given for an edit, which ends with Cancel; a new comment has none and
     * the box empties after a kept post. */
    onCancel?: () => void;
    onOpenLink: (address: string) => void;
    /** Called with the files that are pasted or dropped into the box. */
    onFiles?: (files: File[]) => void;
    /** The agents that `@` offers. */
    mentionAgents: MentionAgent[];
    /** The agents that the opened text mentions. */
    mentionIds?: string[];
    /** True turns Post off, with the reason shown by the caller. */
    isPostingOff?: boolean;
    /** True moves the caret into the box when it opens. */
    isFocusedOnOpen?: boolean;
    /** Called with the typed text that a close would lose, or null for none. */
    onDraftChange: (text: string | null) => void;
  }

  let {
    label,
    submitLabel,
    failureLead,
    initialText = "",
    boxId,
    keptText,
    isSendingElsewhere = false,
    onKeptElsewhere,
    onSubmit,
    onCancel,
    onOpenLink,
    onFiles,
    mentionAgents,
    mentionIds,
    isPostingOff = false,
    isFocusedOnOpen = false,
    onDraftChange,
  }: Props = $props();

  const uid = $props.id();
  const labelId = `${uid}-label`;
  const failureId = `${uid}-failure`;

  // svelte-ignore state_referenced_locally
  let openedText = $state(keptText ?? initialText);
  // svelte-ignore state_referenced_locally
  let typedText = $state(keptText ?? initialText);
  let failure = $state<string | null>(null);
  let isSending = $state(false);
  // A new key mounts a fresh editor, which is how a kept post empties the box.
  let editorKey = $state(0);
  // The Post button is off while sending, which drops the focus to the page;
  // the fresh editor takes it, so a keyboard post stays inside the window. It
  // leaves the focus alone when the person moved on before the answer.
  let isFocusedAfterPost = $state(false);
  let boxElement = $state<HTMLElement | null>(null);

  // A new comment is a draft once it holds more than blanks; an edit is one
  // once it differs from the comment that it opened with.
  const hasDraft = $derived(
    onCancel === undefined
      ? typedText.trim() !== ""
      : typedText !== initialText,
  );
  // The report runs untracked: the caller keeps its list in state, which this
  // effect must not depend on.
  $effect(() => {
    const draft = hasDraft ? typedText : null;
    untrack(() => onDraftChange(draft));
  });

  // A box that was drawn again while its text was being sent learns here that
  // the text was kept: the send ends and the page holds no typed text for it.
  // svelte-ignore state_referenced_locally
  let wasSendingElsewhere = isSendingElsewhere;
  $effect(() => {
    const isWaiting = isSendingElsewhere;
    const hasKeptText = keptText !== undefined;
    untrack(() => {
      const isKept = wasSendingElsewhere && !isWaiting && !hasKeptText;
      wasSendingElsewhere = isWaiting;
      if (!isKept || isSending) return;
      if (onKeptElsewhere !== undefined) return onKeptElsewhere();
      typedText = initialText;
      openedText = initialText;
      editorKey += 1;
    });
  });

  function type(markdown: string | null): void {
    typedText = markdown ?? openedText;
  }

  const isNewComment = $derived(onCancel === undefined);

  function handleKeys(event: KeyboardEvent): void {
    if (event.key !== "Enter" || !(event.ctrlKey || event.metaKey)) return;
    event.preventDefault();
    event.stopPropagation();
    if (!isPostingOff) void send();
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
    if (isSending || isSendingElsewhere) return;
    // An edit that changed nothing is not sent, so it is not marked edited.
    if (onCancel !== undefined && typedText === initialText) return onCancel();
    isSending = true;
    failure = null;
    const endFocusWatch = watchFocusLeaving(() => boxElement);
    const outcome = await onSubmit(typedText);
    const hasPersonMovedOn = endFocusWatch();
    isSending = false;
    if (!outcome.saved) {
      failure = failureMessage(outcome);
      return;
    }
    if (onCancel !== undefined) return;
    typedText = "";
    openedText = "";
    isFocusedAfterPost = !hasPersonMovedOn;
    editorKey += 1;
  }
</script>

<!-- A new comment is one quiet line until it has focus or text. The keys are
  those of the editor inside it. -->
<div
  role="presentation"
  class="flex flex-col gap-2"
  data-part="comment-box"
  data-box-id={boxId}
  data-quiet={isNewComment && !hasDraft && !isPostingOff && failure === null
    ? ""
    : undefined}
  bind:this={boxElement}
  onkeydowncapture={handleKeys}
>
  <span
    id={labelId}
    class={isNewComment ? "sr-only" : "text-ui font-semibold text-fg"}
    >{label}</span
  >
  {#key editorKey}
    <MarkdownEditor
      markdown={openedText}
      {labelId}
      errorId={failure === null ? undefined : failureId}
      placeholder={isNewComment ? label : "Write a comment"}
      isCompact
      isFocusedOnOpen={isFocusedOnOpen || isFocusedAfterPost}
      isReadOnly={isSending || isSendingElsewhere}
      pictureRefusal={COMMENT_PICTURE_REFUSAL}
      {onFiles}
      onChange={type}
      {mentionAgents}
      {mentionIds}
      {onOpenLink}
    />
  {/key}
  {#if failure !== null}
    <FailureMessage lead={failureLead} message={failure} id={failureId} />
  {/if}
  <div
    role="presentation"
    class="flex gap-2"
    data-part="comment-submit"
    onpointerdown={(event) => event.preventDefault()}
  >
    <Button
      disabled={isSending || isSendingElsewhere || isPostingOff}
      onclick={() => void send()}
    >
      {submitLabel}
    </Button>
    {#if onCancel !== undefined}
      <Button variant="secondary" onclick={onCancel}>Cancel</Button>
    {/if}
  </div>
</div>
