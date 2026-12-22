<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { tick } from "svelte";
  import Button from "$shared/ui/button.svelte";
  import FailureMessage from "$shared/ui/failure-message.svelte";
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
    onDelete: (comment: Comment) => Promise<CommentDeleteOutcome>;
    onOpenLink: (address: string) => void;
    onFiles: (files: File[]) => void;
    onDraftChange: (boxId: string, text: string | null) => void;
    mentionAgents: MentionAgent[];
    agentNameOf: (agentId: string) => string | null;
    /** Moves focus to the box that adds a comment. */
    focusBox: () => void;
  }

  let {
    comments,
    onEdit,
    onDelete,
    onOpenLink,
    onFiles,
    onDraftChange,
    mentionAgents,
    agentNameOf,
    focusBox,
  }: Props = $props();

  const NO_COMMENTS_TEXT = "No comments yet";
  const PERSON_NAME = "You";

  // More than one, so Edit on another comment keeps the text of the first.
  let editingIds = $state<string[]>([]);
  let confirmingId = $state<string | null>(null);
  let deleteFailure = $state<{ id: string; message: string } | null>(null);
  let keepButton = $state<HTMLButtonElement | null>(null);
  let listElement = $state<HTMLElement | null>(null);

  // The buttons of a comment are its Edit (own comments only) and its Delete,
  // in this order, so the first one is Edit when there is one.
  const FIRST_BUTTON = "button:first-of-type";
  const LAST_BUTTON = "button:last-of-type";

  async function focusButton(
    commentId: string,
    selector: string,
  ): Promise<boolean> {
    await tick();
    const item = listElement?.querySelector(
      `[data-comment-id="${CSS.escape(commentId)}"]`,
    );
    const button = item?.querySelector<HTMLElement>(
      `[data-part="comment-actions"] ${selector}`,
    );
    button?.focus();
    return button !== undefined && button !== null;
  }

  // After a delete the focus goes to the next comment, else the previous one,
  // else the box that adds a comment, so it never falls to the page.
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
    const outcome = await onDelete(comment);
    if (!outcome.deleted) {
      deleteFailure = { id: comment.id, message: outcome.message };
      return void focusButton(comment.id, LAST_BUTTON);
    }
    if (neighbour === undefined) return focusBox();
    void focusButton(neighbour.id, FIRST_BUTTON);
  }

  function keepComment(comment: Comment): void {
    confirmingId = null;
    void focusButton(comment.id, LAST_BUTTON);
  }

  function leaveEdit(comment: Comment): void {
    editingIds = editingIds.filter((id) => id !== comment.id);
    void focusButton(comment.id, FIRST_BUTTON);
  }

  async function save(comment: Comment, text: string): Promise<CommentOutcome> {
    const outcome = await onEdit(comment, text);
    if (outcome.saved) leaveEdit(comment);
    return outcome;
  }
</script>

{#if comments.length === 0}
  <p class="text-ui text-mut">{NO_COMMENTS_TEXT}</p>
{:else}
  <ul class="flex flex-col gap-3" bind:this={listElement}>
    {#each comments as comment (comment.id)}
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
        {#if editingIds.includes(comment.id)}
          <CommentBox
            label="Edit the comment"
            submitLabel="Save"
            failureLead="The comment was not saved."
            initialText={comment.text}
            onSubmit={(text) => save(comment, text)}
            onCancel={() => leaveEdit(comment)}
            isFocusedOnOpen
            {onDraftChange}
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
                  onclick={() => (editingIds = [...editingIds, comment.id])}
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
