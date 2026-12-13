<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<!--
  The archive question for one agent (0044/FR-001). It names the agents, the
  temps that end, and the teams as the window sees them now, and sends that
  set with the request. A changed set is asked again with the current one; a
  failed stop keeps the dialog open and names the agents that did not stop.
-->
<script lang="ts">
  import type { Agent, ArchiveExpectation } from "../../agent";
  import {
    archiveExpectationOf,
    type HierarchyController,
  } from "../../hierarchy";
  import {
    ARCHIVE_SET_CHANGED_TEXT,
    archivedText,
    archiveQuestionText,
    stopFailedText,
  } from "../models/archive-text";
  import QuestionDialog from "./question-dialog.svelte";

  interface Props {
    controller: HierarchyController;
    /** The active agents, for the names of the temps and of the agents that did not stop. */
    agents: readonly Agent[];
    agentId: string;
    agentName: string;
    /** The sentence of a done archive, which the window speaks. */
    ondone: (text: string) => void;
    /** The office refused for a reason that the question cannot fix. */
    onrefused: (message: string) => void;
    oncancel: () => void;
  }

  let {
    controller,
    agents,
    agentId,
    agentName,
    ondone,
    onrefused,
    oncancel,
  }: Props = $props();

  const NAME_FALLBACK = "another agent";
  const UNNAMED_TEAM = "unnamed";
  // The question names the tree as it was when it opened.
  // svelte-ignore state_referenced_locally
  const tree = controller.snapshot.tree;
  // svelte-ignore state_referenced_locally
  let expected = $state<ArchiveExpectation>(
    archiveExpectationOf(tree, agents, agentId),
  );
  let isBusy = $state(false);
  let status = $state<string | null>(null);
  let alert = $state<string | null>(null);

  const nameOf = (id: string) =>
    agents.find((known) => known.id === id)?.name ?? NAME_FALLBACK;
  const question = $derived(
    archiveQuestionText({
      name: agentName,
      belowCount: expected.agentIds.length - 1,
      tempNames: expected.tempIds.map(nameOf),
      teamNames: expected.teamIds.map(
        (teamId) =>
          tree.teams.find((team) => team.id === teamId)?.name ?? UNNAMED_TEAM,
      ),
      isCeo: tree.ceo?.id === agentId,
    }),
  );

  async function confirm(): Promise<void> {
    isBusy = true;
    status = null;
    alert = null;
    const outcome = await controller.archiveAgent(agentId, expected);
    isBusy = false;
    switch (outcome.kind) {
      case "archived":
        ondone(archivedText(agentName, outcome.result.archived.length - 1));
        break;
      case "stale":
        expected = outcome.current;
        status = ARCHIVE_SET_CHANGED_TEXT;
        break;
      case "stop_failed":
        alert = stopFailedText(agentName, outcome.agentIds.map(nameOf));
        break;
      case "refused":
        onrefused(outcome.message);
        break;
    }
  }
</script>

<QuestionDialog
  title={question.title}
  paragraphs={question.paragraphs}
  confirmLabel="Archive"
  busyLabel="Archiving"
  {isBusy}
  {status}
  {alert}
  onconfirm={() => void confirm()}
  {oncancel}
/>
