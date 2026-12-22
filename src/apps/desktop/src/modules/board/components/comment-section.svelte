<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { COMMENT_CAP, type Comment } from "../models/board";
  import type { MentionAgent } from "../models/mention";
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
    /** Called with the files that are pasted or dropped into a comment box. */
    onFiles: (files: File[]) => void;
    onDraftChange: (boxId: string, text: string | null) => void;
    /** The agents of the office, which a comment can mention. */
    mentionAgents: MentionAgent[];
    /** The name that an agent has now, or null when it is not in the office. */
    agentNameOf: (agentId: string) => string | null;
  }

  let {
    controller,
    cardId,
    comments,
    onKept,
    onRemoved,
    onOpenLink,
    onFiles,
    onDraftChange,
    mentionAgents,
    agentNameOf,
  }: Props = $props();

  const uid = $props.id();
  const CAP_TEXT = `This task holds ${COMMENT_CAP} comments, the most that it can hold. Posting is off.`;
  const isCapReached = $derived(comments.length >= COMMENT_CAP);

  let boxArea = $state<HTMLElement | null>(null);

  function focusBox(): void {
    boxArea?.querySelector<HTMLElement>("[contenteditable]")?.focus();
  }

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
  <CommentList
    {comments}
    onEdit={edit}
    onPost={post}
    onDelete={remove}
    {onOpenLink}
    {onFiles}
    {onDraftChange}
    {mentionAgents}
    {agentNameOf}
    {focusBox}
  />
  {#if isCapReached}
    <p role="status" class="text-ui text-mut">{CAP_TEXT}</p>
  {/if}
  <!-- The box stays when a live comment reaches the cap, so a typed draft is
       not lost; only Post turns off. -->
  <div bind:this={boxArea}>
    <CommentBox
      label="Add a comment"
      submitLabel="Post comment"
      failureLead="The comment was not posted."
      onSubmit={post}
      isPostingOff={isCapReached}
      {onDraftChange}
      {onOpenLink}
      {onFiles}
      {mentionAgents}
    />
  </div>
</section>
