<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<!--
  The dialog of one add, delete, or place-change action, from the view
  header, a row action menu, or the detail region. The place of a row fills
  in the form (FR-004); a team delete asks with the number of agents that
  lose their team (FR-007).
-->
<script lang="ts" module>
  import type { PlaceChangeRequest } from "./place-change-dialog.svelte";

  export type PlaceRequest =
    | PlaceChangeRequest
    | { kind: "new_project" }
    | { kind: "new_ceo" }
    | { kind: "new_team"; projectId: string | null }
    | { kind: "new_agent"; projectId: string | null }
    | { kind: "new_member"; teamId: string }
    | { kind: "from_template"; projectId: string | null; teamId: string | null }
    | { kind: "delete_team"; teamId: string }
    | { kind: "change_folder"; projectId: string }
    | { kind: "delete_project"; projectId: string };
</script>

<script lang="ts">
  import { untrack } from "svelte";
  import {
    AgentFormDialog,
    ConfirmDialog,
    ProjectFormDialog,
  } from "../../agent";
  import {
    HIERARCHY_REFUSAL_LEAD,
    HierarchyAgentDialog,
    type HierarchyController,
    type HierarchyTree,
    TeamFormDialog,
  } from "../../hierarchy";
  import type { PanelStore } from "../../panel";
  import { CreateFromTemplateDialog } from "../../template";
  import { folderAgentsOf } from "../models/folder-agents";
  import { placeResultText } from "../models/place-result";
  import PlaceChangeDialog from "./place-change-dialog.svelte";
  import ProjectFolderDialog from "./project-folder-dialog.svelte";

  interface Props {
    request: PlaceRequest;
    store: PanelStore;
    hierarchy: HierarchyController;
    tree: HierarchyTree;
    /** The text of a done change of place, which the window shows and speaks. */
    onresult: (text: string) => void;
    onclose: () => void;
  }

  let { request, store, hierarchy, tree, onresult, onclose }: Props = $props();

  const office = $derived(store.office.snapshot);
  // The dialogs mount with the templates the store already holds; the
  // subscription keeps them current.
  // svelte-ignore state_referenced_locally
  let templateSnapshot = $state(store.templates.snapshot);
  $effect(() => store.templates.subscribe((next) => (templateSnapshot = next)));
  const controller = $derived(store.office.controller);
  const team = $derived(
    request.kind === "new_member" || request.kind === "delete_team"
      ? (tree.teams.find((known) => known.id === request.teamId) ?? null)
      : null,
  );
  const project = $derived(
    request.kind === "delete_project" || request.kind === "change_folder"
      ? (office.projects.find((known) => known.id === request.projectId) ??
          null)
      : null,
  );

  // A team or project that another window deletes takes its dialog with it:
  // the window closes it the usual way and says why.
  const placeKind = $derived(
    request.kind === "delete_project" || request.kind === "change_folder"
      ? "Project"
      : request.kind === "new_member" || request.kind === "delete_team"
        ? "Team"
        : null,
  );
  // svelte-ignore state_referenced_locally
  const openedPlaceName = team?.name ?? project?.name ?? "";
  $effect(() => {
    const kind = placeKind;
    if (kind === null || team !== null || project !== null) return;
    untrack(() => {
      onclose();
      onresult(`${kind} ${openedPlaceName} was deleted in another window.`);
    });
  });

  /** The lead and the members: temps keep their parent, not their team. */
  function agentsLosingTeam(): number {
    if (team === null) return 0;
    const ids = [team.lead.id, ...team.members.map((member) => member.id)];
    return ids.filter(
      (id) => office.agents.find((agent) => agent.id === id)?.temp == null,
    ).length;
  }

  /** A create request is in flight, so a double press sends one create. */
  let isHierarchyBusy = $state(false);

  async function submitHierarchyCreate(
    work: () => Promise<string | null>,
  ): Promise<string | null> {
    isHierarchyBusy = true;
    try {
      const failure = await work();
      if (failure === null) onclose();
      return failure;
    } finally {
      isHierarchyBusy = false;
    }
  }

  // Each delete reads its target before the dialog closes and unmounts.
  async function deleteTeam(): Promise<void> {
    const target = team;
    const officeController = controller;
    onclose();
    if (target === null) return;
    const nameOf = (agentId: string) =>
      office.agents.find((agent) => agent.id === agentId)?.name ?? agentId;
    const outcome = await hierarchy.deleteTeam(target.id);
    if (outcome.kind === "done") {
      onresult(
        placeResultText(`Team ${target.name} deleted.`, outcome.result, nameOf),
      );
    } else {
      officeController.showNotice(HIERARCHY_REFUSAL_LEAD, outcome.reason);
    }
  }

  function deleteProject(): void {
    const target = project;
    const officeController = controller;
    onclose();
    if (target !== null) void officeController.deleteProject(target.id);
  }

  /** Runs before the dialog unmounts, so it still knows the project. */
  function folderSaved(name: string, isChanged: boolean): void {
    onclose();
    if (isChanged) onresult(`Folder of ${name} changed.`);
  }

  function agentCountText(count: number): string {
    return count === 1 ? "1 agent loses" : `${count} agents lose`;
  }
</script>

{#if request.kind === "move_agent" || request.kind === "move_team" || request.kind === "change_lead" || request.kind === "make_lead"}
  <PlaceChangeDialog
    {request}
    {store}
    {hierarchy}
    {tree}
    {onresult}
    {onclose}
  />
{:else if request.kind === "new_project"}
  <ProjectFormDialog
    isBusy={office.isBusy}
    onsubmit={controller.createProject}
    {onclose}
  />
{:else if request.kind === "new_ceo"}
  <HierarchyAgentDialog
    subject="New CEO"
    isBusy={isHierarchyBusy}
    onsubmit={(agent) =>
      submitHierarchyCreate(() => hierarchy.createCeo(agent))}
    onworktreeinfo={hierarchy.worktreeInfo}
    {onclose}
  />
{:else if request.kind === "new_team"}
  <TeamFormDialog
    projects={office.projects}
    isBusy={isHierarchyBusy}
    initialProjectId={request.projectId}
    onsubmit={(newTeam) =>
      submitHierarchyCreate(() => hierarchy.createTeam(newTeam))}
    {onclose}
  />
{:else if request.kind === "new_agent"}
  <AgentFormDialog
    projects={office.projects}
    isBusy={office.isBusy}
    initialProjectId={request.projectId}
    onsubmit={controller.createAgent}
    oncreateproject={controller.createProject}
    onworktreeinfo={controller.worktreeInfo}
    {onclose}
  />
{:else if request.kind === "from_template"}
  <CreateFromTemplateDialog
    controller={store.templates}
    templates={templateSnapshot.templates}
    {tree}
    agents={office.agents}
    projects={office.projects}
    initialProjectId={request.projectId}
    initialTeamId={request.teamId}
    {onclose}
  />
{:else if request.kind === "new_member" && team !== null}
  <HierarchyAgentDialog
    subject={`New member of team ${team.name}`}
    isBusy={isHierarchyBusy}
    onsubmit={(agent) =>
      submitHierarchyCreate(() => hierarchy.createMember(agent, team.lead.id))}
    onworktreeinfo={hierarchy.worktreeInfo}
    {onclose}
  />
{:else if request.kind === "change_folder" && project !== null}
  <ProjectFolderDialog
    {project}
    folderAgents={folderAgentsOf(
      project.id,
      office.agents,
      office.archivedAgents,
      office.stoppingAgentIds,
    )}
    isBusy={office.isBusy}
    onsubmit={(folder, expectedFolder) =>
      controller.setProjectFolder(project.id, folder, expectedFolder)}
    onsaved={(isChanged) => folderSaved(project.name, isChanged)}
    {onclose}
  />
{:else if request.kind === "delete_team" && team !== null}
  <ConfirmDialog
    text={{
      title: `Delete team ${team.name}?`,
      body: `${agentCountText(agentsLosingTeam())} their team. They keep running and show in the No team group of their project; each temp stays under its parent.`,
      confirmLabel: "Delete team",
      isDestructive: true,
    }}
    onconfirm={() => void deleteTeam()}
    oncancel={onclose}
  />
{:else if request.kind === "delete_project" && project !== null}
  <ConfirmDialog
    text={{
      title: `Delete project ${project.name}?`,
      body: "The server refuses this while an agent or a team still uses the project, and names them.",
      confirmLabel: "Delete project",
      isDestructive: true,
    }}
    onconfirm={deleteProject}
    oncancel={onclose}
  />
{/if}
