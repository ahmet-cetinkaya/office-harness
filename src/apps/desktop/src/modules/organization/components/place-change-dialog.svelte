<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<!--
  Move to and the lead changes (FR-006). Each request carries the place the
  choice opened with, so a change in another window is refused with its
  reason while the choices show the current tree. A done change names the
  holds it kept or that now cover an agent.
-->
<script lang="ts" module>
  export type PlaceChangeRequest =
    | { kind: "move_agent"; agentId: string }
    | { kind: "move_team"; teamId: string }
    | { kind: "change_lead"; teamId: string }
    | { kind: "make_lead"; agentId: string };
</script>

<script lang="ts">
  import type {
    HierarchyController,
    HierarchyTree,
    PlaceChangeOutcome,
  } from "../../hierarchy";
  import type { PanelStore } from "../../panel";
  import {
    agentMoveChoices,
    agentPlaceIn,
    leadCandidates,
    leadTeamChoices,
    NO_PLACE,
    teamMoveChoices,
  } from "../models/place-choices";
  import { placeResultText } from "../models/place-result";
  import LeadDialog, { type LeadAnswer } from "./lead-dialog.svelte";
  import MoveDialog from "./move-dialog.svelte";

  interface Props {
    request: PlaceChangeRequest;
    store: PanelStore;
    hierarchy: HierarchyController;
    tree: HierarchyTree;
    /** The text of a done change, which the window shows and speaks. */
    onresult: (text: string) => void;
    onclose: () => void;
  }

  let { request, store, hierarchy, tree, onresult, onclose }: Props = $props();

  const office = $derived(store.office.snapshot);
  const nameOf = (agentId: string) =>
    office.agents.find((agent) => agent.id === agentId)?.name ?? agentId;
  const teamOf = (teamId: string | null) =>
    tree.teams.find((team) => team.id === teamId) ?? null;
  const projectNameOf = (projectId: string | null) =>
    office.projects.find((project) => project.id === projectId)?.name ?? null;

  // The place the person saw when they chose: the stale checks of the
  // contract. A refusal shows the current targets, so the next try expects
  // the tree as it is now.
  // svelte-ignore state_referenced_locally
  let openedTree = tree;
  const openedAgentPlace = (agentId: string) =>
    agentPlaceIn(openedTree, agentId);
  const openedLeadOf = (teamId: string) =>
    openedTree.teams.find((team) => team.id === teamId)?.lead?.id ?? null;

  function finish(outcome: PlaceChangeOutcome, done: string): string | null {
    if (outcome.kind === "refused") {
      openedTree = tree;
      return outcome.reason;
    }
    onclose();
    onresult(placeResultText(done, outcome.result, nameOf));
    return null;
  }

  async function moveAgent(
    agentId: string,
    value: string,
  ): Promise<string | null> {
    const opened = openedAgentPlace(agentId);
    const teamId = value === NO_PLACE ? null : value;
    const target = teamOf(teamId);
    const outcome = await hierarchy.moveAgent({
      agentId,
      teamId,
      expectedTeamId: opened.teamId,
      expectedRole: opened.role === "member" ? "member" : null,
    });
    const place = target === null ? "No team" : `team ${target.name}`;
    return finish(outcome, `${nameOf(agentId)} moved to ${place}.`);
  }

  async function moveTeam(
    teamId: string,
    value: string,
  ): Promise<string | null> {
    const projectId = value === NO_PLACE ? null : value;
    const outcome = await hierarchy.moveTeam({
      teamId,
      projectId,
      expectedProjectId:
        openedTree.teams.find((team) => team.id === teamId)?.project_id ?? null,
    });
    const projectName = projectNameOf(projectId);
    const place =
      projectName === null ? "No project" : `project ${projectName}`;
    return finish(
      outcome,
      `Team ${teamOf(teamId)?.name ?? ""} moved to ${place}.`,
    );
  }

  async function changeLead(answer: LeadAnswer): Promise<string | null> {
    const outcome = await hierarchy.changeLead({
      ...answer,
      expectedLeadId: openedLeadOf(answer.teamId),
    });
    return finish(
      outcome,
      `${nameOf(answer.newLeadId)} is the lead of team ${teamOf(answer.teamId)?.name ?? ""}.`,
    );
  }

  function leadNameOf(teamId: string): string | null {
    const lead = teamOf(teamId)?.lead ?? null;
    return lead === null ? null : nameOf(lead.id);
  }
</script>

{#if request.kind === "move_agent"}
  <MoveDialog
    subject={nameOf(request.agentId)}
    choices={agentMoveChoices(
      tree,
      office.agents,
      office.projects,
      request.agentId,
    )}
    onconfirm={(value) => moveAgent(request.agentId, value)}
    {onclose}
  />
{:else if request.kind === "move_team"}
  {@const team = teamOf(request.teamId)}
  <MoveDialog
    subject={`team ${team?.name ?? ""}`}
    choices={team === null ? [] : teamMoveChoices(team, office.projects)}
    onconfirm={(value) => moveTeam(request.teamId, value)}
    {onclose}
  />
{:else if request.kind === "change_lead"}
  {@const team = teamOf(request.teamId)}
  <LeadDialog
    title={`Change the lead of team ${team?.name ?? ""}`}
    teams={team === null ? [] : [{ value: team.id, label: team.name }]}
    isTeamFixed={true}
    isLeadFixed={false}
    candidatesOf={(teamId) => leadCandidates(tree, office.agents, teamId)}
    {leadNameOf}
    onconfirm={changeLead}
    {onclose}
  />
{:else}
  {@const agentId = request.agentId}
  <LeadDialog
    title={`Make ${nameOf(agentId)} a lead`}
    teams={leadTeamChoices(tree, office.agents, agentId)}
    isTeamFixed={false}
    isLeadFixed={true}
    candidatesOf={() => [{ value: agentId, label: nameOf(agentId) }]}
    {leadNameOf}
    onconfirm={changeLead}
    {onclose}
  />
{/if}
