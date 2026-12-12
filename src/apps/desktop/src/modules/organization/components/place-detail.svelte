<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { onMount, tick } from "svelte";
  import Button from "$shared/ui/button.svelte";
  import { AgentFormDialog, ConfirmDialog, listStatusText } from "../../agent";
  import {
    HierarchyAgentDialog,
    TeamFormDialog,
    type HierarchyController,
    type HierarchyTree,
  } from "../../hierarchy";
  import type { NeedsYouItem } from "../../needs-you";
  import { effectiveChoice, type PanelStore } from "../../panel";
  import {
    buildOrganization,
    type PlaceCounts,
    type SelectedPlace,
  } from "../models/organization-tree";
  import { countsText } from "../models/row-text";

  interface Props {
    place: SelectedPlace;
    store: PanelStore;
    hierarchy: HierarchyController;
    tree: HierarchyTree;
    needsYouItems: readonly NeedsYouItem[];
    /** True while one region shows at a time: the heading takes focus. */
    isOneRegion: boolean;
  }

  let { place, store, hierarchy, tree, needsYouItems, isOneRegion }: Props =
    $props();

  const HEADING_ID = "agent-heading";
  const HEADING_CLASS = "text-[13px] font-semibold text-fg";
  const LABEL_CLASS = "text-mut";
  /** The tab stop of the Organization tree, where focus goes when the item is gone. */
  const TREE_TAB_STOP = '[role="tree"] [role="treeitem"][tabindex="0"]';

  const office = $derived(store.office.snapshot);
  const controller = $derived(store.office.controller);
  const project = $derived(
    place.kind === "project"
      ? (office.projects.find((known) => known.id === place.id) ?? null)
      : null,
  );
  const team = $derived(
    place.kind === "team"
      ? (tree.teams.find((known) => known.id === place.id) ?? null)
      : null,
  );
  const isGone = $derived(project === null && team === null);
  const agentById = $derived(
    new Map(office.agents.map((agent) => [agent.id, agent])),
  );
  const projectNameOf = (projectId: string | null) =>
    office.projects.find((known) => known.id === projectId)?.name ??
    "No project";

  /** The counts of FR-001: in the project choice, or in all projects when the choice hides the row. */
  function countsOfPlace(): PlaceCounts | null {
    const key = `${place.kind}:${place.id}`;
    const countsIn = (projectChoice: string | null) =>
      buildOrganization({
        tree,
        agents: office.agents,
        projects: office.projects,
        needsYouAgentIds: new Set(needsYouItems.map((item) => item.agent_id)),
        projectChoice,
        search: "",
        statusFilter: "all",
        collapsedKeys: new Set(),
      }).rows.find((row) => row.key === key)?.counts ?? null;
    return (
      countsIn(effectiveChoice(office.projects, store.projectChoice)) ??
      countsIn(null)
    );
  }
  const counts = $derived(countsOfPlace());
  const projectTeams = $derived(
    project === null
      ? []
      : tree.teams.filter((known) => known.project_id === project.id),
  );
  const lead = $derived(
    team === null ? null : (agentById.get(team.lead.id) ?? null),
  );

  let heading = $state<HTMLElement>();
  onMount(() => {
    if (isOneRegion) heading?.focus();
  });

  // The item's controls are gone, so focus that was here goes to the tree.
  $effect(() => {
    if (!isGone) return;
    void tick().then(() => {
      const active = document.activeElement;
      if (active !== document.body && active !== heading) return;
      document.querySelector<HTMLElement>(TREE_TAB_STOP)?.focus();
    });
  });

  let isCreatingAgent = $state(false);
  let isCreatingTeam = $state(false);
  let isCreatingMember = $state(false);
  let isDeletingProject = $state(false);
  let isHierarchyBusy = $state(false);

  async function submitHierarchyCreate(
    work: () => Promise<string | null>,
    close: () => void,
  ): Promise<string | null> {
    isHierarchyBusy = true;
    try {
      const failure = await work();
      if (failure === null) close();
      return failure;
    } finally {
      isHierarchyBusy = false;
    }
  }

  function deleteProject(): void {
    isDeletingProject = false;
    if (project !== null) void controller.deleteProject(project.id);
  }
</script>

<section aria-labelledby={HEADING_ID} class="flex flex-col">
  {#if isGone}
    <div
      class="flex h-full flex-col items-center justify-center gap-2 p-6 text-center text-ui"
    >
      <h2
        bind:this={heading}
        id={HEADING_ID}
        tabindex="-1"
        class={HEADING_CLASS}
      >
        {place.kind === "team" ? "Team deleted" : "Project deleted"}
      </h2>
      <p class="text-mut">
        It was deleted. Select a project, a team, or an agent in the
        Organization view.
      </p>
    </div>
  {:else}
    <h2
      bind:this={heading}
      id={HEADING_ID}
      tabindex="-1"
      class="{HEADING_CLASS} px-3 pt-3"
    >
      {team !== null ? `Team ${team.name}` : `Project ${project?.name}`}
    </h2>
    <dl class="grid grid-cols-[auto_1fr] gap-x-3 gap-y-2 p-3 text-ui">
      <dt class={LABEL_CLASS}>Name</dt>
      <dd>{team?.name ?? project?.name}</dd>
      {#if team !== null}
        <dt class={LABEL_CLASS}>Project</dt>
        <dd>{projectNameOf(team.project_id)}</dd>
        <dt class={LABEL_CLASS}>Lead</dt>
        <dd>
          {lead === null
            ? team.lead.id
            : `${lead.name}, ${listStatusText(lead, office.stoppingAgentIds.has(lead.id))}`}
        </dd>
      {:else if project !== null}
        <dt class={LABEL_CLASS}>Folder</dt>
        <dd class="truncate font-mono" title={project.folder}>
          {project.folder}
        </dd>
      {/if}
      <dt class={LABEL_CLASS}>Agents</dt>
      <dd>{counts === null ? "0 agents" : countsText(counts)}</dd>
      {#if project !== null}
        <dt class={LABEL_CLASS}>Teams</dt>
        <dd>
          {projectTeams.length === 0
            ? "none"
            : projectTeams.map((known) => known.name).join(", ")}
        </dd>
      {/if}
    </dl>
    <div class="flex flex-wrap gap-2 p-3">
      {#if team !== null}
        <Button
          variant="secondary"
          size="compact"
          onclick={() => (isCreatingMember = true)}
        >
          New member
        </Button>
      {:else}
        <Button
          variant="secondary"
          size="compact"
          onclick={() => (isCreatingTeam = true)}
        >
          New team
        </Button>
        <Button
          variant="secondary"
          size="compact"
          onclick={() => (isCreatingAgent = true)}
        >
          New agent
        </Button>
        <Button
          variant="outline-danger"
          size="compact"
          onclick={() => (isDeletingProject = true)}
        >
          Delete project
        </Button>
      {/if}
    </div>
  {/if}
</section>

{#if isCreatingAgent}
  <AgentFormDialog
    projects={office.projects}
    isBusy={office.isBusy}
    initialProjectId={project?.id ?? null}
    onsubmit={controller.createAgent}
    oncreateproject={controller.createProject}
    onworktreeinfo={controller.worktreeInfo}
    onclose={() => (isCreatingAgent = false)}
  />
{/if}
{#if isCreatingTeam}
  <TeamFormDialog
    projects={office.projects}
    isBusy={isHierarchyBusy}
    onsubmit={(newTeam) =>
      submitHierarchyCreate(
        () => hierarchy.createTeam(newTeam),
        () => (isCreatingTeam = false),
      )}
    onclose={() => (isCreatingTeam = false)}
  />
{/if}
{#if isCreatingMember && team !== null}
  <HierarchyAgentDialog
    subject={`New member of team ${team.name}`}
    isBusy={isHierarchyBusy}
    onsubmit={(agent) =>
      submitHierarchyCreate(
        () => hierarchy.createMember(agent, team.lead.id),
        () => (isCreatingMember = false),
      )}
    onworktreeinfo={hierarchy.worktreeInfo}
    onclose={() => (isCreatingMember = false)}
  />
{/if}
{#if isDeletingProject && project !== null}
  <ConfirmDialog
    text={{
      title: `Delete project ${project.name}?`,
      body: "The server refuses this while an agent or a team still uses the project, and names them.",
      confirmLabel: "Delete project",
      isDestructive: true,
    }}
    onconfirm={deleteProject}
    oncancel={() => (isDeletingProject = false)}
  />
{/if}
