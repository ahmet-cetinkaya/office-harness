<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import AgentSearch from "$shared/ui/agent-search.svelte";
  import Button from "$shared/ui/button.svelte";
  import FailureMessage from "$shared/ui/failure-message.svelte";
  import {
    AgentFormDialog,
    ConfirmDialog,
    ProjectFormDialog,
    ProjectList,
    type Project,
  } from "../../agent";
  import {
    INITIAL_HIERARCHY,
    roleText,
    type HierarchyController,
  } from "../../hierarchy";
  import { holdOfAgent, INITIAL_HOLD, type HoldSnapshot } from "../../hold";
  import { interruptedCount, ResumeAction } from "../../resume";
  import { SweepStatus } from "../../sweep";
  import type { PanelStore } from "../state/panel-store.svelte";
  import AgentRow from "../components/agent-row.svelte";
  import AgentTable from "../components/agent-table.svelte";
  import { matchesAgentName } from "../models/name-matcher";
  import ProjectSwitcher from "$shared/ui/project-switcher.svelte";
  import {
    agentHierarchy,
    effectiveChoice,
    isEmptyProject,
    projectNameOf,
    visibleAgents,
  } from "../models/panel";

  interface Props {
    store: PanelStore;
    /** The 0002 tree that gives each row its role and team (D10). */
    hierarchy: HierarchyController;
    /** Click or Enter on a row: opens the agent in the agent region. */
    onopen: (agentId: string, control: HTMLElement) => void;
    /** Space on a row: selects the agent and keeps focus on the row. */
    onselect: (agentId: string) => void;
    /** The search for an agent by name; the window keeps it across views. */
    searchText: string;
  }

  let {
    store,
    hierarchy: treeController,
    onopen,
    onselect,
    searchText = $bindable(),
  }: Props = $props();

  const office = $derived(store.office.snapshot);
  const controller = $derived(store.office.controller);
  // The controller's snapshot is a plain value, so the view subscribes and
  // keeps the last seen one in runes state; the effect's cleanup stops the
  // subscription when the view unmounts. Subscribe calls back with the
  // current snapshot at once, so `treeSnapshot` starts at the controller's.
  let treeSnapshot = $state(INITIAL_HIERARCHY);
  $effect(() => treeController.subscribe((next) => (treeSnapshot = next)));
  // The hold snapshot is a plain value too, so it subscribes the same way.
  let holdSnapshot = $state<HoldSnapshot>(INITIAL_HOLD);
  $effect(() => store.hold.subscribe((next) => (holdSnapshot = next)));
  const holds = $derived(holdSnapshot.state);

  const choice = $derived(
    effectiveChoice(office.projects, store.projectChoice),
  );
  const inChoice = $derived(visibleAgents(office.agents, choice));
  const shown = $derived(
    searchText.trim() === ""
      ? inChoice
      : inChoice.filter((agent) => matchesAgentName(agent, searchText)),
  );
  const emptyProject = $derived(
    isEmptyProject(office.projects, inChoice, choice),
  );

  const interrupted = $derived(interruptedCount(office.agents));

  function identifyForResume(agentId: string): { name: string; role: string } {
    const agent = office.agents.find((known) => known.id === agentId);
    const { role } = agentHierarchy(treeSnapshot.tree, agentId);
    return { name: agent?.name ?? agentId, role: roleText(role) };
  }

  const HEADING_CLASS = "text-ui font-bold text-fg";
  const AGENTS_HEADING_ID = "panel-agents-heading";
  const EMPTY_HEADING_ID = "panel-empty-heading";

  let isCreatingAgent = $state(false);
  /** The project the agent form opens with, from an empty-project offer. */
  let createAgentInProject = $state<string | null>(null);
  let isCreatingProject = $state(false);
  let projectToDelete = $state<Project | null>(null);

  function deleteProject(): void {
    if (projectToDelete === null) return;
    const { id } = projectToDelete;
    projectToDelete = null;
    void controller.deleteProject(id);
  }

  /**
   * The form opens for one project only: the empty-project offer sets its
   * project, and the header's action clears it again (LOW-3).
   */
  function offerAgentForm(projectId: string | null): void {
    createAgentInProject = projectId;
    isCreatingAgent = true;
  }

  function closeAgentForm(): void {
    isCreatingAgent = false;
    createAgentInProject = null;
  }
</script>

<div class="flex flex-col">
  <header
    class="flex h-10 flex-wrap items-center justify-between gap-2 border-b border-hair px-3"
  >
    <h1
      id={AGENTS_HEADING_ID}
      data-view-heading
      tabindex="-1"
      class={HEADING_CLASS}
    >
      Agents
    </h1>
    {#if office.phase === "ready"}
      <div class="flex flex-wrap items-center gap-2">
        <Button
          variant="secondary"
          size="compact"
          onclick={() => (isCreatingProject = true)}
        >
          New project
        </Button>
        <ResumeAction
          controller={store.resume}
          count={interrupted}
          identify={identifyForResume}
        />
        <Button size="compact" onclick={() => offerAgentForm(null)}>
          New agent
        </Button>
      </div>
    {/if}
  </header>

  <div class="flex flex-col gap-3 p-3">
    <SweepStatus controller={store.sweep} />

    {#if office.notice !== null}
      <FailureMessage
        lead={office.notice.lead}
        message={office.notice.message}
      />
    {/if}

    {#if office.phase === "loading"}
      <p role="status" class="text-mut">Loading the office.</p>
    {:else if office.phase === "failed"}
      <FailureMessage
        lead="The office did not load."
        message={office.failure ?? ""}
      />
      <div>
        <Button
          variant="secondary"
          size="compact"
          onclick={() => void controller.load()}
        >
          Try again
        </Button>
      </div>
    {:else}
      <div class="flex flex-wrap items-end gap-3">
        <ProjectSwitcher
          projects={office.projects}
          value={choice}
          onchange={store.setProjectChoice}
        />
        {#if office.agents.length > 0}
          <AgentSearch bind:value={searchText} />
        {/if}
      </div>

      {#if office.agents.length === 0}
        <section
          aria-labelledby={EMPTY_HEADING_ID}
          class="flex flex-col items-start gap-3"
        >
          <h2 id={EMPTY_HEADING_ID} class={HEADING_CLASS}>
            The office is empty
          </h2>
          <p class="text-mut">
            No agent exists yet. An agent runs one CLI, such as claude or codex,
            in a folder that you choose.
          </p>
          <Button size="compact" onclick={() => offerAgentForm(null)}>
            Create the first agent
          </Button>
        </section>
      {:else if emptyProject}
        <section
          aria-labelledby="panel-empty-project-heading"
          class="flex flex-col items-start gap-3"
        >
          <h2 id="panel-empty-project-heading" class={HEADING_CLASS}>
            This project has no agents
          </h2>
          <p class="text-mut">
            The project exists, but no agent runs in it yet.
          </p>
          <Button size="compact" onclick={() => offerAgentForm(choice)}>
            Create an agent in this project
          </Button>
        </section>
      {:else}
        <section
          aria-labelledby={AGENTS_HEADING_ID}
          class="flex flex-col gap-2"
        >
          {#if shown.length === 0}
            <p class="text-mut">No agent matches the search.</p>
          {:else}
            <AgentTable>
              {#each shown as agent (agent.id)}
                {@const isStopping = office.stoppingAgentIds.has(agent.id)}
                <AgentRow
                  {agent}
                  projectName={projectNameOf(agent, office.projects)}
                  hierarchy={agentHierarchy(treeSnapshot.tree, agent.id)}
                  {isStopping}
                  isSelected={agent.id === office.selectedAgentId}
                  isOnHold={holdOfAgent(holds, agent.id) !== null}
                  {onopen}
                  {onselect}
                />
              {/each}
            </AgentTable>
          {/if}
        </section>
      {/if}
      <ProjectList
        projects={office.projects}
        isBusy={office.isBusy}
        ondelete={(project) => (projectToDelete = project)}
      />
    {/if}
  </div>
</div>

{#if isCreatingAgent}
  <AgentFormDialog
    projects={office.projects}
    isBusy={office.isBusy}
    initialProjectId={createAgentInProject}
    onsubmit={controller.createAgent}
    oncreateproject={controller.createProject}
    onworktreeinfo={controller.worktreeInfo}
    onclose={closeAgentForm}
  />
{/if}
{#if isCreatingProject}
  <ProjectFormDialog
    isBusy={office.isBusy}
    onsubmit={controller.createProject}
    onclose={() => (isCreatingProject = false)}
  />
{/if}
{#if projectToDelete !== null}
  <ConfirmDialog
    text={{
      title: `Delete project ${projectToDelete.name}?`,
      body: "The server refuses this while an agent still uses the project, and names those agents.",
      confirmLabel: "Delete project",
      isDestructive: true,
    }}
    onconfirm={deleteProject}
    oncancel={() => (projectToDelete = null)}
  />
{/if}
