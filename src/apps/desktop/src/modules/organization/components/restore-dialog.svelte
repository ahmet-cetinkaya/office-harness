<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<!--
  The restore question for one archived agent (0044/FR-006). It names the
  agents of its archive set that come back and its team, and sends them with
  the request. A changed set is asked again with the current one; a CEO that
  cannot come back while the office has one keeps the dialog open with the
  reason. The result names each agent that came back without its last place.
-->
<script lang="ts">
  import type { Agent, ArchivedAgent } from "../../agent";
  import {
    agentsWithoutActiveTeam,
    restoreExpectationOf,
    type HierarchyController,
    type RestoreExpectation,
  } from "../../hierarchy";
  import {
    ARCHIVE_SET_CHANGED_TEXT,
    RESTORE_CEO_EXISTS_TEXT,
    restoredText,
    restoreQuestionText,
  } from "../models/archive-text";
  import QuestionDialog from "./question-dialog.svelte";

  interface Props {
    controller: HierarchyController;
    /** The active agents, for their names. */
    agents: readonly Agent[];
    archivedAgents: readonly ArchivedAgent[];
    agentId: string;
    agentName: string;
    /** The sentences of a done restore, which the window speaks and shows. */
    ondone: (text: string) => void;
    /** The office refused for a reason that the question cannot fix. */
    onrefused: (message: string) => void;
    oncancel: () => void;
  }

  let {
    controller,
    agents,
    archivedAgents,
    agentId,
    agentName,
    ondone,
    onrefused,
    oncancel,
  }: Props = $props();

  const UNNAMED_TEAM = "unnamed";
  // svelte-ignore state_referenced_locally
  let tree = $state(controller.snapshot.tree);
  $effect(() => controller.subscribe((next) => (tree = next.tree)));
  // svelte-ignore state_referenced_locally
  let expected = $state<RestoreExpectation>(
    restoreExpectationOf(archivedAgents, agentId),
  );
  let isBusy = $state(false);
  let status = $state<string | null>(null);
  let alert = $state<string | null>(null);

  const nameOf = (id: string) =>
    [...agents, ...archivedAgents].find((known) => known.id === id)?.name ?? id;
  const question = $derived(
    restoreQuestionText({
      name: agentName,
      belowCount: expected.agentIds.length - 1,
      teamName:
        expected.teamId === null
          ? null
          : (archivedAgents.find((known) => known.id === agentId)?.archive
              .last_place.team_name ?? UNNAMED_TEAM),
      withoutTeamNames: agentsWithoutActiveTeam(
        archivedAgents,
        tree,
        expected.agentIds,
      ).map(nameOf),
    }),
  );

  async function confirm(): Promise<void> {
    isBusy = true;
    status = null;
    alert = null;
    // The names are read before the answer moves the agents between the lists.
    const names = new Map(
      expected.agentIds.map((id) => [id, nameOf(id)] as const),
    );
    const outcome = await controller.restoreAgent(
      agentId,
      expected.agentIds,
      expected.teamId,
    );
    isBusy = false;
    switch (outcome.kind) {
      case "restored":
        ondone(
          restoredText(
            agentName,
            outcome.result.restored.length - 1,
            outcome.result.restored.map((restored) => ({
              name: names.get(restored.agent_id) ?? restored.agent_id,
              reasonText: restored.reason?.text ?? null,
            })),
          ),
        );
        break;
      case "stale":
        expected = {
          agentIds: outcome.current.agentIds,
          teamId: outcome.current.teamIds[0] ?? null,
        };
        status = ARCHIVE_SET_CHANGED_TEXT;
        break;
      case "ceo_exists":
        alert = RESTORE_CEO_EXISTS_TEXT;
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
  confirmLabel="Restore"
  busyLabel="Restoring"
  {isBusy}
  {status}
  {alert}
  onconfirm={() => void confirm()}
  {oncancel}
/>
