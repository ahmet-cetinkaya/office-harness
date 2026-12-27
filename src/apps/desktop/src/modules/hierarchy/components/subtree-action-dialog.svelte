<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<!--
  The delete and stop question for one agent and the agents below it, used
  wherever an agent can be deleted or stopped (the Team view and the agent
  region). The question is asked with the descendant count the server holds
  now, and the answer carries that count for the server to re-check (FR-006,
  FR-007). A stop with descendants is a two-choice question: stop only this
  agent, or stop the counted subtree. A delete that removes a worktree asks
  the worktree question instead (0010, FR-005), and is asked again when a
  worktree changed after the question. A permanent delete also names the
  memory entries that go with it (0100/FR-007), and is asked again when their
  number changed.
-->
<script lang="ts" module>
  import type { FailureText } from "../state/hierarchy-controller";

  /** What an answered question did: the server's refusal, or null, and for
   * a delete the text of what it left in the repositories. `asksAgain` is
   * true when a worktree or the number of memory entries changed after the
   * question, which is then asked again, so the dialog stays. */
  export interface SubtreeActionResult {
    refusal: FailureText;
    deleteResult: string | null;
    asksAgain: boolean;
    /** The agents a delete removed, the asked agent included; 0 otherwise. */
    deletedAgentCount: number;
  }

  /** The archive facts of an archived agent that a permanent delete asks about
   * (0044/FR-007): the agents of its set below it, and its archived team. */
  export interface ArchivedSubject {
    descendantIds: readonly string[];
    teamName: string | null;
  }
</script>

<script lang="ts">
  import { onDestroy, onMount } from "svelte";
  import {
    WorktreeDeleteDialog,
    deleteResultText,
    type Agent,
    type WorktreeChoice,
    type WorktreeStatus,
  } from "../../agent";
  import {
    deleteQuestionText as memoryLineText,
    type DeleteQuestion,
    type DeleteQuestionController,
  } from "../../memory";
  import { descendantIdsOf } from "../models/hierarchy";
  import {
    deleteQuestionText,
    permanentDeleteQuestionText,
    stopChoiceTexts,
    stopConfirmLabel,
    stopQuestionText,
    type StopSubject,
  } from "../models/confirmations";
  import type { HierarchyController } from "../state/hierarchy-controller";
  import HierarchyConfirmDialog from "./hierarchy-confirm-dialog.svelte";

  interface Props {
    controller: HierarchyController;
    /** The office's agents, to find the worktrees a delete removes. */
    agents: Agent[];
    kind: "delete" | "stop";
    agentId: string;
    agentName: string;
    /** Set for an archived agent, whose delete is permanent (0044/FR-007);
     * left out, the tree gives the agents below. */
    archived?: ArchivedSubject;
    /** Called once the request was sent, or the worktree read failed. The
     * caller closes the dialog unless `asksAgain` is set. */
    onfinish: (result: SubtreeActionResult) => void;
    oncancel: () => void;
  }

  let {
    controller,
    agents,
    kind,
    agentId,
    agentName,
    archived,
    onfinish,
    oncancel,
  }: Props = $props();

  let isAsked = $state(false);
  let descendantCount = $state(0);
  let countFailure = $state<string | null>(null);
  /** The worktrees among the agents a delete removes; empty asks no
   * worktree question. */
  let worktrees = $state<WorktreeStatus[]>([]);
  /** The memory entries that a permanent delete takes; null for a question
   * that takes none. */
  let memory = $state.raw<DeleteQuestion | null>(null);
  let memoryQuestion: DeleteQuestionController | null = null;
  let isLeft = false;
  let isRecounted = $state(false);
  /** The stop answer the user picked; delete has no choice to make. */
  let stopsDescendants = $state(false);

  const stopSubject = $derived<StopSubject>({
    name: agentName,
    isTemp: agents.some((known) => known.id === agentId && known.temp != null),
  });
  const question = $derived(
    kind === "stop"
      ? stopQuestionText(stopSubject, descendantCount)
      : archived === undefined
        ? deleteQuestionText(agentName, descendantCount)
        : permanentDeleteQuestionText(
            agentName,
            archived.descendantIds.map(nameOf),
            archived.teamName,
          ),
  );
  const body = $derived(
    countFailure === null
      ? question.body
      : `${question.body} The descendant count could not be read: ${countFailure}`,
  );
  const hasStopChoice = $derived(kind === "stop" && descendantCount > 0);
  const stopChoices = $derived(stopChoiceTexts(stopSubject, descendantCount));
  const memoryLine = $derived(
    memory === null ? null : memoryLineText(memory, isRecounted),
  );
  const isMemoryUnknown = $derived(memory?.phase === "failed");
  const confirmLabel = $derived(
    kind === "stop"
      ? stopConfirmLabel(stopSubject, descendantCount, stopsDescendants)
      : archived === undefined
        ? "Delete agent"
        : "Delete permanently",
  );

  function nameOf(id: string): string {
    return agents.find((known) => known.id === id)?.name ?? id;
  }

  /** The agents below this one: those of its archive set, or those of the tree. */
  function descendantIds(): readonly string[] {
    return (
      archived?.descendantIds ??
      descendantIdsOf(controller.snapshot.tree, agentId)
    );
  }

  /** The worktrees among the agents a delete removes, or null after the
   * read failure was handed back. */
  async function readWorktrees(): Promise<WorktreeStatus[] | null> {
    const ids = [agentId, ...descendantIds()];
    const hasWorktree = agents.some(
      (known) => ids.includes(known.id) && known.worktree,
    );
    if (!hasWorktree) return [];
    try {
      return await controller.worktreeStatus(ids);
    } catch (rejection) {
      onfinish({
        refusal: controller.describeCountFailure(rejection),
        deleteResult: null,
        asksAgain: false,
        deletedAgentCount: 0,
      });
      return null;
    }
  }

  /** Counts the memory entries of the archived team that goes with the agent;
   * the office holds their number until the question ends. */
  async function readMemory(): Promise<void> {
    if (kind !== "delete" || archived === undefined) return;
    // A question that opens after the dialog went would hold the memory of the
    // team, and nobody would end it.
    if (isLeft) return;
    const before = memory;
    memoryQuestion?.close();
    memoryQuestion = controller.memoryQuestion({ agent_id: agentId });
    const now = await memoryQuestion.open();
    isRecounted =
      before?.phase === "counted" &&
      now.phase === "counted" &&
      before.entryCount !== now.entryCount;
    memory = now;
  }

  async function ask(): Promise<void> {
    isAsked = false;
    stopsDescendants = false;
    worktrees = [];
    if (kind === "delete") {
      const statuses = await readWorktrees();
      if (statuses === null) return;
      worktrees = statuses;
    }
    try {
      descendantCount = await controller.countDescendants(agentId);
      countFailure = null;
    } catch (rejection) {
      // The count is part of the question; hiding its failure would read a
      // wrong subtree size as fact (FR-006, FR-007).
      descendantCount = 0;
      countFailure = controller.describeCountFailure(rejection);
    }
    await readMemory();
    isAsked = true;
  }

  async function confirm(choice?: WorktreeChoice): Promise<void> {
    isAsked = false;
    const includeDescendants =
      descendantCount > 0 && (kind === "delete" || stopsDescendants);
    if (kind === "stop") {
      onfinish({
        refusal: await controller.stopSubtree(agentId, includeDescendants),
        deleteResult: null,
        asksAgain: false,
        deletedAgentCount: 0,
      });
      return;
    }
    const outcome = await controller.deleteSubtree(
      agentId,
      includeDescendants,
      descendantCount,
      descendantIds(),
      memory?.phase === "counted" ? memory.entryCount : null,
      choice,
    );
    if (outcome.kind === "deleted") {
      onfinish({
        refusal: null,
        deleteResult: deleteResultText(outcome.result),
        asksAgain: false,
        deletedAgentCount: includeDescendants ? descendantCount + 1 : 1,
      });
      return;
    }
    // What the question named changed after it, so it is asked again.
    const asksAgain = outcome.kind === "changed";
    onfinish({
      refusal: outcome.message,
      deleteResult: null,
      asksAgain,
      deletedAgentCount: 0,
    });
    if (asksAgain) await ask();
  }

  onMount(() => {
    void ask();
  });
  onDestroy(() => {
    isLeft = true;
    memoryQuestion?.close();
  });
</script>

{#if isAsked && kind === "delete" && worktrees.length > 0 && !isMemoryUnknown}
  <WorktreeDeleteDialog
    title={question.title}
    {body}
    note={memoryLine}
    statuses={worktrees}
    onanswer={(choice) => void confirm(choice)}
    {oncancel}
  />
{:else if isAsked}
  <HierarchyConfirmDialog
    title={question.title}
    {body}
    note={memoryLine}
    choices={hasStopChoice ? stopChoices : null}
    selectedChoice={hasStopChoice ? stopsDescendants : null}
    onchoose={hasStopChoice
      ? (withDescendants) => (stopsDescendants = withDescendants)
      : null}
    confirmLabel={isMemoryUnknown ? null : confirmLabel}
    onconfirm={() => void confirm()}
    {oncancel}
  />
{/if}
