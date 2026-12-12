// SPDX-License-Identifier: AGPL-3.0-or-later

import type { CoreClient } from "../../../core/api";
import {
  readDeleteResult,
  type DeleteResult,
  type NewAgent,
  type WorktreeChoice,
} from "../../agent";
import { readHierarchyTree, type HierarchyTree } from "../models/hierarchy";
import {
  readPlaceChange,
  type PlaceChangeResult,
} from "../models/place-change";
import type { RoleKind } from "../models/placement";

export const TREE_REQUEST = "hierarchy.tree";

/** The `role` object of `agent.create` (contract 0002, FR-003). */
export interface RolePlacement {
  kind: RoleKind;
  parent_agent_id?: string;
  team_id?: string;
}

/** The `lead` object of `team.create`: an `agent.create` body plus nothing. */
export interface NewTeamLead {
  name: string;
  command: string;
  working_folder?: string;
}

/** The fields of `agent.move` (0040 contract). */
export interface AgentMove {
  agentId: string;
  /** Null for the No team group of the agent's own project. */
  teamId: string | null;
  expectedTeamId: string | null;
  expectedRole: "member" | null;
}

/** The fields of `team.move` (0040 contract). */
export interface TeamMove {
  teamId: string;
  /** Null for No project. */
  projectId: string | null;
  expectedProjectId: string | null;
}

/** The fields of `team.change_lead` (0040 contract). */
export interface LeadChange {
  teamId: string;
  newLeadId: string;
  oldLeadStays: boolean;
  expectedLeadId: string;
}

/** The fields of `team.create` (contract 0002, FR-002). */
export interface NewTeam {
  name: string;
  project_id?: string;
  lead: NewTeamLead;
}

function readTeamAnswer(answer: unknown): string {
  const id = (answer as { id?: unknown })?.id;
  return typeof id === "string" ? id : "";
}

/**
 * The typed face of the `hierarchy.*` and `team.*` requests, and of the
 * `agent.create` places (contract 0002).
 */
export function createHierarchyService(client: CoreClient) {
  const send = (kind: string, fields?: Record<string, unknown>) =>
    client.sendRequest(kind, fields);

  return {
    fetchTree: async (): Promise<HierarchyTree> =>
      readHierarchyTree(await send(TREE_REQUEST)),

    /** Creates the CEO: an agent with `role.kind` "ceo" (FR-001, FR-003). */
    createCeo: async (input: NewAgent) => {
      const role: RolePlacement = { kind: "ceo" };
      return await send("agent.create", { ...input, role });
    },

    /** Creates a member under a team lead; its team is the lead's (A6). */
    createMember: async (input: NewAgent, leadAgentId: string) => {
      const role: RolePlacement = {
        kind: "member",
        parent_agent_id: leadAgentId,
      };
      return await send("agent.create", { ...input, role });
    },

    /** Creates a team with its lead, in one request (FR-002). */
    createTeam: async (input: NewTeam): Promise<string> =>
      readTeamAnswer(await send("team.create", { ...input })),

    /** Renames a team; `expectedName` is the name the field opened with,
     * so a rename from another window answers `conflict` (0040/FR-005). */
    renameTeam: async (
      teamId: string,
      name: string,
      expectedName: string,
    ): Promise<void> => {
      await send("team.rename", {
        team_id: teamId,
        name,
        expected_name: expectedName,
      });
    },

    /** Deletes a team; its agents keep running without a team (0040/FR-007). */
    deleteTeam: async (teamId: string): Promise<PlaceChangeResult> =>
      readPlaceChange(
        await send("team.delete", { team_id: teamId, confirm: true }),
      ),

    /** Moves a member or an agent without a role into a team, or to No team
     * with a null team; the expected place is the one the choice opened
     * with (0040/FR-006). */
    moveAgent: async (move: AgentMove): Promise<PlaceChangeResult> =>
      readPlaceChange(
        await send("agent.move", {
          agent_id: move.agentId,
          team_id: move.teamId,
          expected_team_id: move.expectedTeamId,
          expected_role: move.expectedRole,
        }),
      ),

    /** Moves a team, with its lead and members, to a project or No project. */
    moveTeam: async (move: TeamMove): Promise<PlaceChangeResult> =>
      readPlaceChange(
        await send("team.move", {
          team_id: move.teamId,
          project_id: move.projectId,
          expected_project_id: move.expectedProjectId,
        }),
      ),

    /** Gives a team a new lead; the old lead stays as a member or leaves. */
    changeLead: async (change: LeadChange): Promise<PlaceChangeResult> =>
      readPlaceChange(
        await send("team.change_lead", {
          team_id: change.teamId,
          new_lead_id: change.newLeadId,
          old_lead_stays: change.oldLeadStays,
          expected_lead_id: change.expectedLeadId,
        }),
      ),

    /** The agents that sit below this one (FR-006, FR-007). */
    countDescendants: async (agentId: string): Promise<number> => {
      const answer = await send("hierarchy.descendants", {
        agent_id: agentId,
      });
      const count = (answer as { count?: unknown })?.count;
      return typeof count === "number" ? count : 0;
    },

    /** Stops an agent and, when asked, its whole subtree (FR-007). */
    stopSubtree: async (agentId: string, includeDescendants: boolean) => {
      await send("agent.stop", {
        agent_id: agentId,
        include_descendants: includeDescendants,
      });
    },

    /** Deletes an agent and, when asked, its whole subtree; the server
     * recounts `descendant_count` (FR-006). The worktree choice is the one
     * the question gave (0010, FR-005). */
    deleteSubtree: async (
      agentId: string,
      includeDescendants: boolean,
      descendantCount: number,
      choice?: WorktreeChoice,
    ): Promise<DeleteResult> =>
      readDeleteResult(
        await send("agent.delete", {
          agent_id: agentId,
          include_descendants: includeDescendants,
          descendant_count: descendantCount,
          ...choice,
        }),
      ),
  };
}

export type HierarchyService = ReturnType<typeof createHierarchyService>;
