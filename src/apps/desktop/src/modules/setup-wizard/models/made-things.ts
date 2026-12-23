// SPDX-License-Identifier: AGPL-3.0-or-later

import type { Agent, Project } from "../../agent";
import type { HierarchyTree, HierarchyTreeTeam } from "../../hierarchy";
import type { SetupMade, SetupValues } from "./setup-state";

/** What the office holds, read before each create (0078 D4). */
export interface OfficeView {
  agents: Agent[];
  projects: Project[];
  tree: HierarchyTree;
}

const isSameName = (first: string, second: string): boolean =>
  first.trim().toLowerCase() === second.trim().toLowerCase();

export function ceoOf(office: OfficeView): Agent | null {
  const ceoId = office.tree.ceo?.id;
  return office.agents.find((agent) => agent.id === ceoId) ?? null;
}

export function madeProject(
  office: OfficeView,
  made: SetupMade,
): Project | null {
  return office.projects.find(({ id }) => id === made.projectId) ?? null;
}

export function madeTeam(
  office: OfficeView,
  made: SetupMade,
): HierarchyTreeTeam | null {
  return office.tree.teams.find(({ id }) => id === made.teamId) ?? null;
}

/** The made project, or the one that a lost write left behind. */
export function knownProject(
  office: OfficeView,
  values: SetupValues,
  made: SetupMade,
): Project | null {
  return (
    madeProject(office, made) ??
    office.projects.find(
      (project) =>
        isSameName(project.name, values.projectName) &&
        project.folder === values.projectFolder.trim(),
    ) ??
    null
  );
}

/** The made team, or the one under this project that a lost write left behind. */
export function knownTeam(
  office: OfficeView,
  projectId: string,
  values: SetupValues,
  made: SetupMade,
): HierarchyTreeTeam | null {
  return (
    madeTeam(office, made) ??
    office.tree.teams.find(
      (team) =>
        team.project_id === projectId && isSameName(team.name, values.teamName),
    ) ??
    null
  );
}

export function agentName(office: OfficeView, agentId: string): string {
  return office.agents.find((agent) => agent.id === agentId)?.name ?? agentId;
}
