// SPDX-License-Identifier: AGPL-3.0-or-later

import type { HierarchyTreeTeam } from "./hierarchy";

/** The name that stands in for the project of the teams without one. */
export const NO_PROJECT_NAME = "No project";

/** The teams of one project, or of no known project when `project` is null. */
export interface ProjectTeams<P> {
  project: P | null;
  teams: HierarchyTreeTeam[];
}

/** The order of the projects in every view: by name, ignoring case. */
export function byNameIgnoringCase(
  first: { name: string },
  second: { name: string },
): number {
  return first.name.toLowerCase().localeCompare(second.name.toLowerCase());
}

/** The newest team first; the id decides between teams of one millisecond. */
function newestFirst(
  first: HierarchyTreeTeam,
  second: HierarchyTreeTeam,
): number {
  return (
    second.created_at - first.created_at || second.id.localeCompare(first.id)
  );
}

/**
 * The one order of projects and teams that the Office view and the
 * Organization view share (0114): each project, also one without a team, and
 * last the teams without a known project.
 */
export function teamsByProject<P extends { id: string; name: string }>(
  teams: readonly HierarchyTreeTeam[],
  projects: readonly P[],
): ProjectTeams<P>[] {
  const ordered = [...teams].sort(newestFirst);
  const known = new Set(projects.map((project) => project.id));
  return [
    ...[...projects].sort(byNameIgnoringCase).map((project) => ({
      project,
      teams: ordered.filter((team) => team.project_id === project.id),
    })),
    {
      project: null,
      teams: ordered.filter(
        (team) => team.project_id === null || !known.has(team.project_id),
      ),
    },
  ];
}
