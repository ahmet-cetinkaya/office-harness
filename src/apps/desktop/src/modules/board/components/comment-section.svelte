<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { COMMENT_CAP, type Comment } from "../models/board";
  import type { MentionAgent } from "../models/mention";
  import type {
    BoardController,
    CommentDeleteOutcome,
    CommentOutcome,
  } from "../state/board-controller";
  import type { CardPageStore, CommentDraft } from "../state/card-page-state";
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
    /** The typed texts that the page holds. */
    drafts: CommentDraft[];
    onDraftChange: (
      boxId: string,
      text: string | null,
      comment?: Comment,
    ) => void;
    /** Sends the text of a box and drops its draft when it was kept. */
    sendDraft: CardPageStore["sendComment"];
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
    drafts,
    onDraftChange,
    sendDraft,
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

  async function post(text: string, boxId = "new"): Promise<CommentOutcome> {
    const outcome = await sendDraft(boxId, text, () =>
      controller.postComment(cardId, text),
    );
    if (outcome.saved) onKept(outcome.comment);
    return outcome;
  }

  async function edit(comment: Comment, text: string): Promise<CommentOutcome> {
    const outcome = await sendDraft(comment.id, text, () =>
      controller.editComment(comment.id, text),
    );
    if (outcome.saved) onKept(outcome.comment);
    return outcome;
  }

  async function remove(comment: Comment): Promise<CommentDeleteOutcome> {
    const outcome = await controller.deleteComment(comment.id);
    if (outcome.deleted) onRemoved(comment.id);
    return outcome;
  }
</script>

<section
  class="flex flex-col gap-2 border-t border-hair pt-3"
  aria-labelledby="{uid}-heading"
>
  <h3 id="{uid}-heading" class="text-xs font-semibold text-mut">Comments</h3>
  <CommentList
    {comments}
    onEdit={edit}
    onPost={post}
    onDelete={remove}
    {onOpenLink}
    {onFiles}
    {drafts}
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
  <div class="grid grid-cols-[20px_minmax(0,1fr)] gap-x-2">
    <span
      aria-hidden="true"
      class="mt-1.5 grid size-5 place-items-center rounded-full bg-s2 text-[9px] font-bold text-fg"
      >Y</span
    >
    <div bind:this={boxArea}>
      <CommentBox
        label="Add a comment"
        submitLabel="Comment"
        failureLead="The comment was not posted."
        onSubmit={(text) => post(text)}
        isPostingOff={isCapReached}
        boxId="new"
        keptText={drafts.find((draft) => draft.boxId === "new")?.text}
        isSendingElsewhere={drafts.find((draft) => draft.boxId === "new")
          ?.isSending}
        onDraftChange={(text) => onDraftChange("new", text)}
        {onOpenLink}
        {onFiles}
        {mentionAgents}
      />
    </div>
  </div>
</section>
