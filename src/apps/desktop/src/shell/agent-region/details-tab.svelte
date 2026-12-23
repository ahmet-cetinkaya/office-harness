<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import type { ComponentProps } from "svelte";
  import {
    AgentDetails,
    BriefingSection,
    creatorText,
    WorktreeDeleteDialog,
    type Agent,
    type WorktreeChoice,
    type WorktreeStatus,
  } from "../../modules/agent";
  import { automaticHoldText, type Hold } from "../../modules/hold";
  import { projectNameOf, type PanelStore } from "../../modules/panel";
  import { SaveAsTemplateDialog } from "../../modules/template";
  import { WaitingListView } from "../../modules/waiting";
  import AgentLine from "./agent-line.svelte";

  interface Props {
    store: PanelStore;
    agent: Agent;
    /** The hold on this agent, or null. */
    hold: Hold | null;
    /** The agent summary, kept here so the terminal tab has the height. */
    summary: ComponentProps<typeof AgentLine>["items"];
    /** True while agents sit below this one: Delete then asks the caller's
     * subtree question through `onasksubtreedelete` (0002/FR-006). */
    asksDeleteElsewhere: boolean;
    /** Asks the server whether agents sit below this one, for a window
     * whose tree lags behind it. */
    hasDescendantsOnServer: () => Promise<boolean>;
    onasksubtreedelete: () => void;
    /** Opens the archive question of this agent (0044/FR-001). */
    onarchive: () => void;
  }

  let {
    store,
    agent,
    hold,
    summary,
    asksDeleteElsewhere,
    hasDescendantsOnServer,
    onasksubtreedelete,
    onarchive,
  }: Props = $props();

  const office = $derived(store.office.snapshot);
  const controller = $derived(store.office.controller);
  let isSavingTemplate = $state(false);

  /** The agent whose delete waits on the worktree question (0010, FR-005). */
  let worktreeQuestion = $state<WorktreeStatus[] | null>(null);

  // An agent with a worktree is asked about it first; the dialog is also the
  // delete confirmation, so the details skip their own for these agents.
  async function deleteAgent(): Promise<void> {
    if (asksDeleteElsewhere || (await hasDescendantsOnServer())) {
      onasksubtreedelete();
      return;
    }
    if (agent.worktree) {
      const statuses = await controller.worktreeStatus([agent.id]);
      if (statuses === null) return;
      if (statuses.length > 0) {
        worktreeQuestion = statuses;
        return;
      }
    }
    await controller.deleteAgent(agent.id);
  }

  async function answerWorktrees(choice: WorktreeChoice): Promise<void> {
    worktreeQuestion = null;
    const outcome = await controller.deleteAgent(agent.id, choice);
    if (outcome.kind === "changed") await deleteAgent();
  }
</script>

<AgentLine items={summary} />
{#if office.details !== null}
  <AgentDetails
    sleep={store.sleep}
    {agent}
    details={office.details}
    statusDetail={office.statusDetails[agent.id] ?? null}
    projectName={projectNameOf(agent, office.projects)}
    creatorName={agent.temp
      ? creatorText(
          agent.temp.creator,
          office.agents,
          agent.temp.creator_label ?? null,
          agent.temp.creator_maker ?? null,
        )
      : null}
    isBusy={office.isBusy}
    isOnHold={hold !== null}
    holdNote={automaticHoldText(hold)}
    onstart={() => void controller.startAgent(agent.id)}
    onnewtask={() => void controller.startNewTask(agent.id)}
    oncontinue={(sessionId) =>
      void controller.continueSession(agent.id, sessionId)}
    onrenamesession={(name) => controller.renameSession(agent.id, name)}
    {asksDeleteElsewhere}
    ondelete={() => void deleteAgent()}
    {onarchive}
    onsavetask={(text) => controller.saveTask(agent.id, text)}
    onsaveastemplate={() => (isSavingTemplate = true)}
    onretry={controller.retryDetails}
  />
{/if}
{#key agent.id}
  <WaitingListView controller={store.waiting} agentId={agent.id} />
{/key}
{#if office.details !== null}
  <BriefingSection
    briefing={office.details.briefing}
    onretry={controller.retryBriefing}
  />
{/if}
{#if isSavingTemplate}
  <SaveAsTemplateDialog
    controller={store.templates}
    agentId={agent.id}
    agentName={agent.name}
    onclose={() => (isSavingTemplate = false)}
  />
{/if}
{#if worktreeQuestion !== null}
  <WorktreeDeleteDialog
    title={`Delete ${agent.name}?`}
    body="This removes the agent, its office additions, and its session list. A running session ends."
    statuses={worktreeQuestion}
    onanswer={(choice) => void answerWorktrees(choice)}
    oncancel={() => (worktreeQuestion = null)}
  />
{/if}
