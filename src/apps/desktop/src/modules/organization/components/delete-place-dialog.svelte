<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<!--
  The question before a team or a project is deleted, with the number of
  memory entries that go with it. While it shows, and until the office has
  answered the delete, no agent can write to that memory (0100/FR-007).
-->
<script lang="ts">
  import { onMount, untrack } from "svelte";
  import { ConfirmDialog } from "../../agent";
  import type { HierarchyController } from "../../hierarchy";
  import {
    deleteQuestionText,
    type DeleteQuestion,
    type DeleteTarget,
  } from "../../memory";

  interface Props {
    hierarchy: HierarchyController;
    target: DeleteTarget;
    title: string;
    body: string;
    confirmLabel: string;
    /** The office refused the last delete, because the number was another one. */
    isAskedAgain: boolean;
    /** Deletes the place, and ends when the office has answered. */
    ondelete: (memoryEntryCount: number) => Promise<void>;
    oncancel: () => void;
  }

  let {
    hierarchy,
    target,
    title,
    body,
    confirmLabel,
    isAskedAgain,
    ondelete,
    oncancel,
  }: Props = $props();

  const memory = untrack(() => hierarchy.memoryQuestion(target));
  let question = $state.raw<DeleteQuestion>({ phase: "counting" });
  let isDeleting = false;

  onMount(() => {
    void memory.open().then((opened) => (question = opened));
    return () => {
      if (!isDeleting) memory.close();
    };
  });

  async function confirm(): Promise<void> {
    if (question.phase !== "counted") return;
    isDeleting = true;
    try {
      await ondelete(question.entryCount);
    } finally {
      memory.close();
    }
  }
</script>

<ConfirmDialog
  text={{ title, body, confirmLabel, isDestructive: true }}
  note={deleteQuestionText(question, isAskedAgain)}
  confirm={question.phase === "counted"
    ? "offered"
    : question.phase === "counting"
      ? "waiting"
      : "none"}
  onconfirm={() => void confirm()}
  {oncancel}
/>
