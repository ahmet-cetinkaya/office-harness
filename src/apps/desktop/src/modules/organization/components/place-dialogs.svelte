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
    | { kind: "add_lead" | "add_member"; teamId: string }
    | { kind: "from_template"; projectId: string | null; teamId: string | null }
    | { kind: "delete_team"; teamId: string; isAskedAgain?: true }
    | { kind: "change_folder"; projectId: string }
    | { kind: "delete_project"; projectId: string; isAskedAgain?: true };

  /** A team or agent that a dialog made, for the view to show. */
  export interface CreatedItem {
    kind: "team" | "agent";
    id: string;
  }
</script>

<script lang="ts">
  import { untrack } from "svelte";
  import {
    AgentFormDialog,
    type AgentFormPlace,
    type CreateOutcome,
    type NewAgent,
    type NewAgentRole,
    ProjectFormDialog,
  } from "../../agent";
  import {
    HIERARCHY_REFUSAL_LEAD,
    type HierarchyController,
    type HierarchyTree,
    type NewTeam,
    teamAgentIds,
    TeamFormDialog,
  } from "../../hierarchy";
  import type { PanelStore } from "../../panel";
  import { CreateFromTemplateDialog } from "../../template";
  import { folderAgentsOf } from "../models/folder-agents";
  import { placeResultText } from "../models/place-result";
  import DeletePlaceDialog from "./delete-place-dialog.svelte";
  import PlaceChangeDialog from "./place-change-dialog.svelte";
  import ProjectFolderDialog from "./project-folder-dialog.svelte";

  interface Props {
    request: PlaceRequest;
    store: PanelStore;
    hierarchy: HierarchyController;
    tree: HierarchyTree;
    /** The text of a done change of place, which the window shows and speaks. */
    onresult: (text: string) => void;
    /** Called after the close of a dialog that made a team or an agent. */
    oncreated?: (item: CreatedItem) => void;
    /** Opens the delete question again, after its close: the number of memory
     * entries is not the one that it named (0100/FR-007). */
    onaskagain: (request: PlaceRequest) => void;
    onclose: () => void;
  }

  let {
    request,
    store,
    hierarchy,
    tree,
    onresult,
    oncreated,
    onaskagain,
    onclose,
  }: Props = $props();

  const office = $derived(store.office.snapshot);
  // The dialogs mount with the templates the store already holds; the
  // subscription keeps them current.
  // svelte-ignore state_referenced_locally
  let templateSnapshot = $state(store.templates.snapshot);
  $effect(() => store.templates.subscribe((next) => (templateSnapshot = next)));
  const controller = $derived(store.office.controller);
  const team = $derived(
    request.kind === "add_lead" ||
      request.kind === "add_member" ||
      request.kind === "delete_team"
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
      : request.kind === "add_lead" ||
          request.kind === "add_member" ||
          request.kind === "delete_team"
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
    return teamAgentIds(team).filter(
      (id) => office.agents.find((agent) => agent.id === id)?.temp == null,
    ).length;
  }

  let createdItem: CreatedItem | null = null;

  function keepCreated(
    kind: CreatedItem["kind"],
    outcome: CreateOutcome,
  ): string | null {
    if (outcome.kind === "refused") return outcome.reason;
    createdItem = { kind, id: outcome.id };
    return null;
  }

  /** Runs before the dialog unmounts, so it still knows what was made. */
  function closeCreate(): void {
    const item = createdItem;
    const report = oncreated;
    onclose();
    if (item !== null) report?.(item);
  }

  async function createAgent(
    agent: NewAgent,
    role?: NewAgentRole,
  ): Promise<string | null> {
    const input = role === undefined ? agent : { ...agent, role };
    const outcome = await controller.createAgent(input);
    // The view moves focus to the new row, so its place must show.
    if (role !== undefined && outcome.kind === "created")
      await hierarchy.reloadTree();
    return keepCreated("agent", outcome);
  }

  /** A team create is in flight, so a double press sends one create. */
  let isCreatingTeam = $state(false);

  async function createTeam(newTeam: NewTeam): Promise<string | null> {
    isCreatingTeam = true;
    try {
      return keepCreated("team", await hierarchy.createTeam(newTeam));
    } finally {
      isCreatingTeam = false;
    }
  }

  // Each delete reads its target before the dialog closes and unmounts.
  async function deleteTeam(memoryEntryCount: number): Promise<void> {
    const target = team;
    const officeController = controller;
    const askAgain = onaskagain;
    onclose();
    if (target === null) return;
    const nameOf = (agentId: string) =>
      office.agents.find((agent) => agent.id === agentId)?.name ?? agentId;
    const outcome = await hierarchy.deleteTeam(target.id, memoryEntryCount);
    if (outcome.kind === "done") {
      onresult(
        placeResultText(`Team ${target.name} deleted.`, outcome.result, nameOf),
      );
    } else if (outcome.kind === "recounted") {
      askAgain({ kind: "delete_team", teamId: target.id, isAskedAgain: true });
    } else {
      officeController.showNotice(HIERARCHY_REFUSAL_LEAD, outcome.reason);
    }
  }

  async function deleteProject(memoryEntryCount: number): Promise<void> {
    const target = project;
    const officeController = controller;
    const askAgain = onaskagain;
    onclose();
    if (target === null) return;
    const outcome = await officeController.deleteProject(
      target.id,
      memoryEntryCount,
    );
    if (outcome === "recounted") {
      askAgain({
        kind: "delete_project",
        projectId: target.id,
        isAskedAgain: true,
      });
    }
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

{#snippet agentForm(
  place: AgentFormPlace | null,
  initialProjectId: string | null,
  role?: NewAgentRole,
)}
  <AgentFormDialog
    projects={office.projects}
    isBusy={office.isBusy}
    {initialProjectId}
    {place}
    onsubmit={(agent) => createAgent(agent, role)}
    oncreateproject={controller.createProject}
    onworktreeinfo={controller.worktreeInfo}
    onclose={closeCreate}
  />
{/snippet}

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
{:else if request.kind === "new_team"}
  <TeamFormDialog
    projects={office.projects}
    isBusy={isCreatingTeam}
    initialProjectId={request.projectId}
    onsubmit={createTeam}
    onclose={closeCreate}
  />
{:else if request.kind === "new_agent"}
  {@render agentForm(null, request.projectId)}
{:else if request.kind === "new_ceo"}
  {@render agentForm({ kind: "ceo" }, null, { kind: "ceo" })}
{:else if (request.kind === "add_lead" || request.kind === "add_member") && team !== null}
  {@const role = request.kind === "add_lead" ? "lead" : "member"}
  {@render agentForm(
    { kind: role, teamName: team.name, projectId: team.project_id },
    null,
    { kind: role, team_id: team.id },
  )}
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
  <DeletePlaceDialog
    {hierarchy}
    target={{ team_id: team.id }}
    title={`Delete team ${team.name}?`}
    body={`${agentCountText(agentsLosingTeam())} their team. They keep running and show in the No team group of their project; each temp stays under its parent.`}
    confirmLabel="Delete team"
    isAskedAgain={request.isAskedAgain === true}
    ondelete={deleteTeam}
    oncancel={onclose}
  />
{:else if request.kind === "delete_project" && project !== null}
  <DeletePlaceDialog
    {hierarchy}
    target={{ project_id: project.id }}
    title={`Delete project ${project.name}?`}
    body="The server refuses this while an agent or a team still uses the project, and names them."
    confirmLabel="Delete project"
    isAskedAgain={request.isAskedAgain === true}
    ondelete={deleteProject}
    oncancel={onclose}
  />
{/if}
