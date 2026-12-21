<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { COMMENT_CAP, type Comment } from "../models/board";
  import type {
    BoardController,
    CommentDeleteOutcome,
    CommentOutcome,
  } from "../state/board-controller";
  import CommentBox from "./comment-box.svelte";
  import CommentList from "./comment-list.svelte";

  interface Props {
    controller: BoardController;
    cardId: string;
    comments: Comment[];
    /** Called with a comment that the office kept, to show it at once. */
    onKept: (comment: Comment) => void;
    onRemoved: (commentId: string) => void;
    onOpenLink: (address: string) => void;
  }

  let { controller, cardId, comments, onKept, onRemoved, onOpenLink }: Props =
    $props();

  const uid = $props.id();
  const CAP_TEXT = `This task holds ${COMMENT_CAP} comments, the most that it can hold. Posting is off.`;
  const isCapReached = $derived(comments.length >= COMMENT_CAP);

  async function post(text: string): Promise<CommentOutcome> {
    const outcome = await controller.postComment(cardId, text);
    if (outcome.saved) onKept(outcome.comment);
    return outcome;
  }

  async function edit(comment: Comment, text: string): Promise<CommentOutcome> {
    const outcome = await controller.editComment(comment.id, text);
    if (outcome.saved) onKept(outcome.comment);
    return outcome;
  }

  async function remove(comment: Comment): Promise<CommentDeleteOutcome> {
    const outcome = await controller.deleteComment(comment.id);
    if (outcome.deleted) onRemoved(comment.id);
    return outcome;
  }
</script>

<section class="flex flex-col gap-3" aria-labelledby="{uid}-heading">
  <h3 id="{uid}-heading" class="text-base font-semibold text-fg">Comments</h3>
  <CommentList {comments} onEdit={edit} onDelete={remove} {onOpenLink} />
  {#if isCapReached}
    <p role="status" class="text-ui text-mut">{CAP_TEXT}</p>
  {:else}
    <CommentBox
      label="Add a comment"
      submitLabel="Post comment"
      failureLead="The comment was not posted."
      onSubmit={post}
      {onOpenLink}
    />
  {/if}
</section>
