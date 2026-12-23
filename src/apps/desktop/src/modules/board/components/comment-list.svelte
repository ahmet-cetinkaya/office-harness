<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { tick } from "svelte";
  import type { CommentDraft } from "../state/card-page-state";
  import Button from "$shared/ui/button.svelte";
  import FailureMessage from "$shared/ui/failure-message.svelte";
  import { watchFocusLeaving } from "$shared/ui/focus-watch";
  import { timeLook, type Comment, type CommentAuthor } from "../models/board";
  import type { MentionAgent } from "../models/mention";
  import type {
    CommentDeleteOutcome,
    CommentOutcome,
  } from "../state/board-controller";
  import CommentBox from "./comment-box.svelte";
  import MarkdownView from "./markdown-view.svelte";

  interface Props {
    comments: Comment[];
    onEdit: (comment: Comment, text: string) => Promise<CommentOutcome>;
    /** Posts the text of an edit whose comment was deleted meanwhile. */
    onPost: (text: string, boxId: string) => Promise<CommentOutcome>;
    onDelete: (comment: Comment) => Promise<CommentDeleteOutcome>;
    onOpenLink: (address: string) => void;
    onFiles: (files: File[]) => void;
    /** The typed texts that the page holds. */
    drafts: CommentDraft[];
    onDraftChange: (
      boxId: string,
      text: string | null,
      comment?: Comment,
    ) => void;
    mentionAgents: MentionAgent[];
    agentNameOf: (agentId: string) => string | null;
    /** Moves focus to the box that adds a comment. */
    focusBox: () => void;
  }

  let {
    comments,
    onEdit,
    onPost,
    onDelete,
    onOpenLink,
    onFiles,
    drafts,
    onDraftChange,
    mentionAgents,
    agentNameOf,
    focusBox,
  }: Props = $props();

  const NO_COMMENTS_TEXT = "No comments yet";
  const PERSON_NAME = "You";
  const DELETED_TEXT = "This comment was deleted. Your text is kept here.";

  // More than one, so Edit on another comment keeps the text of the first.
  // Each one is kept as it was, for when it is deleted during the edit.
  // An edit with typed text is open again when the page is drawn anew.
  // svelte-ignore state_referenced_locally
  let edited = $state<Comment[]>(
    drafts.flatMap((draft) => draft.comment ?? []),
  );
  let confirmingId = $state<string | null>(null);
  let deleteFailure = $state<{ id: string; message: string } | null>(null);
  let keepButton = $state<HTMLButtonElement | null>(null);
  let listElement = $state<HTMLElement | null>(null);

  // The buttons of a comment are its Edit (own comments only) and its Delete,
  // in this order, so the first one is Edit when there is one.
  const FIRST_BUTTON = "button:first-of-type";
  const LAST_BUTTON = "button:last-of-type";

  const itemOf = (commentId: string): HTMLElement | null =>
    listElement?.querySelector<HTMLElement>(
      `[data-comment-id="${CSS.escape(commentId)}"]`,
    ) ?? null;

  async function focusButton(
    commentId: string,
    selector: string,
  ): Promise<boolean> {
    await tick();
    const button = itemOf(commentId)?.querySelector<HTMLElement>(
      `[data-part="comment-actions"] ${selector}`,
    );
    button?.focus();
    return button !== undefined && button !== null;
  }

  // After a delete the focus goes to the next comment, else the previous one,
  // else the box that adds a comment, so it never falls to the page. A person
  // who moved on before the answer of a delete or a save keeps their focus.
  function neighbourOf(comment: Comment): Comment | undefined {
    const index = comments.findIndex((known) => known.id === comment.id);
    return comments[index + 1] ?? comments[index - 1];
  }

  // The author is a field of the office, never a part of the text, so a text
  // that reads like an author line shows as text under the real author.
  const authorName = (author: CommentAuthor): string =>
    author.kind === "person" ? PERSON_NAME : author.name;
  const isOwn = (comment: Comment): boolean => comment.author.kind === "person";

  async function askToDelete(comment: Comment): Promise<void> {
    deleteFailure = null;
    if (isOwn(comment)) return void remove(comment);
    confirmingId = comment.id;
    await tick();
    keepButton?.focus();
  }

  async function remove(comment: Comment): Promise<void> {
    confirmingId = null;
    const neighbour = neighbourOf(comment);
    const endFocusWatch = watchFocusLeaving(() => itemOf(comment.id));
    const outcome = await onDelete(comment);
    const hasPersonMovedOn = endFocusWatch();
    if (!outcome.deleted) {
      deleteFailure = { id: comment.id, message: outcome.message };
      if (!hasPersonMovedOn) void focusButton(comment.id, LAST_BUTTON);
      return;
    }
    if (hasPersonMovedOn) return;
    if (neighbour === undefined) return focusBox();
    void focusButton(neighbour.id, FIRST_BUTTON);
  }

  function keepComment(comment: Comment): void {
    confirmingId = null;
    void focusButton(comment.id, LAST_BUTTON);
  }

  const isEdited = (comment: Comment): boolean =>
    edited.some((known) => known.id === comment.id);
  const isDeleted = (comment: Comment): boolean =>
    !comments.some((known) => known.id === comment.id);

  const timeOf = (comment: Comment): number => comment.createdAt ?? 0;

  // A comment that another window deletes stays while its edit holds typed
  // text, so the text is not lost.
  const shownComments = $derived.by(() => {
    const kept = edited.filter(
      (comment) =>
        isDeleted(comment) &&
        drafts.some((draft) => draft.boxId === comment.id),
    );
    if (kept.length === 0) return comments;
    return [...kept, ...comments].sort((a, b) => timeOf(a) - timeOf(b));
  });

  function closeEdit(comment: Comment): void {
    edited = edited.filter((known) => known.id !== comment.id);
    onDraftChange(comment.id, null);
  }

  async function leaveEdit(comment: Comment): Promise<void> {
    closeEdit(comment);
    const isFocused = await focusButton(comment.id, FIRST_BUTTON);
    if (!isFocused) focusBox();
  }

  async function save(comment: Comment, text: string): Promise<CommentOutcome> {
    const endFocusWatch = watchFocusLeaving(() => itemOf(comment.id));
    const outcome = await (isDeleted(comment)
      ? onPost(text, comment.id)
      : onEdit(comment, text));
    const hasPersonMovedOn = endFocusWatch();
    if (!outcome.saved) return outcome;
    if (hasPersonMovedOn) closeEdit(comment);
    else void leaveEdit(comment);
    return outcome;
  }
</script>

{#if shownComments.length === 0}
  <p class="text-ui text-mut">{NO_COMMENTS_TEXT}</p>
{:else}
  <ul class="flex flex-col gap-3" bind:this={listElement}>
    {#each shownComments as comment (comment.id)}
      {@const name = authorName(comment.author)}
      {@const created = timeLook(comment.createdAt, Date.now())}
      <li
        class="flex flex-col gap-2 rounded-md border border-line bg-card p-3"
        data-part="comment"
        data-comment-id={comment.id}
      >
        <p
          class="flex flex-wrap items-baseline gap-x-2 text-ui"
          data-part="author-line"
        >
          <strong class="[unicode-bidi:isolate]">{name}</strong>
          {#if created !== null}
            <time class="text-mut" datetime={created.iso} title={created.full}
              >{created.relative}</time
            >
          {/if}
          {#if comment.editedAt !== null}<span class="text-mut">(edited)</span
            >{/if}
        </p>
        {#if isEdited(comment)}
          {@const isGone = isDeleted(comment)}
          {#if isGone}
            <p role="status" class="text-ui text-mut">{DELETED_TEXT}</p>
          {/if}
          <CommentBox
            label="Edit the comment"
            submitLabel={isGone ? "Post as a new comment" : "Save"}
            failureLead={isGone
              ? "The comment was not posted."
              : "The comment was not saved."}
            initialText={comment.text}
            boxId={comment.id}
            keptText={drafts.find((draft) => draft.boxId === comment.id)?.text}
            isSendingElsewhere={drafts.find(
              (draft) => draft.boxId === comment.id,
            )?.isSending}
            onKeptElsewhere={() => closeEdit(comment)}
            onSubmit={(text) => save(comment, text)}
            onCancel={() => void leaveEdit(comment)}
            isFocusedOnOpen
            onDraftChange={(text) => onDraftChange(comment.id, text, comment)}
            {onOpenLink}
            {onFiles}
            {mentionAgents}
            mentionIds={comment.mentionIds}
          />
        {:else}
          <div data-part="comment-text">
            <MarkdownView
              body={comment.text}
              {onOpenLink}
              mentionIds={comment.mentionIds}
              {agentNameOf}
            />
          </div>
          {#if confirmingId === comment.id}
            <div
              role="group"
              aria-label="Delete the comment by {name}?"
              class="flex flex-wrap items-center gap-2"
            >
              <p class="text-ui font-semibold text-fg">
                Delete the comment by
                <span class="[unicode-bidi:isolate]">{name}</span>? It cannot be
                undone.
              </p>
              <Button variant="danger" onclick={() => void remove(comment)}
                >Delete</Button
              >
              <Button
                bind:element={keepButton}
                variant="secondary"
                onclick={() => keepComment(comment)}>Keep</Button
              >
            </div>
          {:else}
            <div class="flex gap-2" data-part="comment-actions">
              {#if isOwn(comment)}
                <Button
                  size="compact"
                  variant="secondary"
                  onclick={() => (edited = [...edited, comment])}
                  >Edit<span class="sr-only"> comment by {name}</span></Button
                >
              {/if}
              <Button
                size="compact"
                variant="outline-danger"
                onclick={() => void askToDelete(comment)}
                >Delete<span class="sr-only"> comment by {name}</span></Button
              >
            </div>
          {/if}
          {#if deleteFailure?.id === comment.id}
            <FailureMessage
              lead="The comment was not deleted."
              message={deleteFailure.message}
            />
          {/if}
        {/if}
      </li>
    {/each}
  </ul>
{/if}
