<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<!--
  The delete and stop question for one agent and the agents below it, used
  wherever an agent can be deleted or stopped (the Team view and the agent
  region). The question is asked with the descendant count the server holds
  now, and the answer carries that count for the server to re-check (FR-006,
  FR-007). A stop with descendants is a two-choice question: stop only this
  agent, or stop the counted subtree. A delete that removes a worktree asks
  the worktree question instead (0010, FR-005), and is asked again when a
  worktree changed after the question.
-->
<script lang="ts" module>
  import type { FailureText } from "../state/hierarchy-controller";

  /** What an answered question did: the server's refusal, or null, and for
   * a delete the text of what it left in the repositories. `asksAgain` is
   * true when a worktree changed after the question, which is then asked
   * again, so the dialog stays. */
  export interface SubtreeActionResult {
    refusal: FailureText;
    deleteResult: string | null;
    asksAgain: boolean;
  }
</script>

<script lang="ts">
  import { onMount } from "svelte";
  import {
    WorktreeDeleteDialog,
    deleteResultText,
    type Agent,
    type WorktreeChoice,
    type WorktreeStatus,
  } from "../../agent";
  import { descendantIdsOf } from "../models/hierarchy";
  import {
    deleteQuestionText,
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
    /** The agents below an archived agent, which the active tree does not
     * hold (0044/FR-007); left out, the tree gives them. */
    archivedDescendantIds?: readonly string[];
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
    archivedDescendantIds,
    onfinish,
    oncancel,
  }: Props = $props();

  let isAsked = $state(false);
  let descendantCount = $state(0);
  let countFailure = $state<string | null>(null);
  /** The worktrees among the agents a delete removes; empty asks no
   * worktree question. */
  let worktrees = $state<WorktreeStatus[]>([]);
  /** The stop answer the user picked; delete has no choice to make. */
  let stopsDescendants = $state(false);

  const stopSubject = $derived<StopSubject>({
    name: agentName,
    isTemp: agents.some((known) => known.id === agentId && known.temp != null),
  });
  const question = $derived(
    kind === "delete"
      ? deleteQuestionText(agentName, descendantCount)
      : stopQuestionText(stopSubject, descendantCount),
  );
  const body = $derived(
    countFailure === null
      ? question.body
      : `${question.body} The descendant count could not be read: ${countFailure}`,
  );
  const hasStopChoice = $derived(kind === "stop" && descendantCount > 0);
  const stopChoices = $derived(stopChoiceTexts(stopSubject, descendantCount));
  const confirmLabel = $derived(
    kind === "delete"
      ? "Delete agent"
      : stopConfirmLabel(stopSubject, descendantCount, stopsDescendants),
  );

  /** The worktrees among the agents a delete removes, or null after the
   * read failure was handed back. */
  async function readWorktrees(): Promise<WorktreeStatus[] | null> {
    const ids = [
      agentId,
      ...(archivedDescendantIds ??
        descendantIdsOf(controller.snapshot.tree, agentId)),
    ];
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
      });
      return null;
    }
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
      });
      return;
    }
    const outcome = await controller.deleteSubtree(
      agentId,
      includeDescendants,
      descendantCount,
      choice,
    );
    if (outcome.kind === "deleted") {
      onfinish({
        refusal: null,
        deleteResult: deleteResultText(outcome.result),
        asksAgain: false,
      });
      return;
    }
    // A worktree changed after the question, so the question is asked again.
    const asksAgain = outcome.kind === "changed";
    onfinish({ refusal: outcome.message, deleteResult: null, asksAgain });
    if (asksAgain) await ask();
  }

  onMount(() => {
    void ask();
  });
</script>

{#if isAsked && kind === "delete" && worktrees.length > 0}
  <WorktreeDeleteDialog
    title={question.title}
    {body}
    statuses={worktrees}
    onanswer={(choice) => void confirm(choice)}
    {oncancel}
  />
{:else if isAsked}
  <HierarchyConfirmDialog
    title={question.title}
    {body}
    choices={hasStopChoice ? stopChoices : null}
    selectedChoice={hasStopChoice ? stopsDescendants : null}
    onchoose={hasStopChoice
      ? (withDescendants) => (stopsDescendants = withDescendants)
      : null}
    {confirmLabel}
    onconfirm={() => void confirm()}
    {oncancel}
  />
{/if}
