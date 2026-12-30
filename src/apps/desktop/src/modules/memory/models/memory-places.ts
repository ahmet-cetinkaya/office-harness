// SPDX-License-Identifier: AGPL-3.0-or-later

import type { MemoryPlace } from "./graph-scene";
import type { MemoryNews, NewsByScope } from "./memory-scope";
import { scopeKey } from "./memory-scope";

interface Named {
  id: string;
  name: string;
}

/** Every project with its teams after it, then the teams without a project. */
export function memoryPlaces(
  projects: readonly Named[],
  teams: readonly (Named & { project_id: string | null })[],
): MemoryPlace[] {
  const placeOfTeam = (
    { id, name }: Named,
    project: Named | null,
  ): MemoryPlace => ({ scope: { kind: "team", id }, name, project });
  const known = new Set(projects.map(({ id }) => id));
  return [
    ...projects.flatMap(({ id, name }) => [
      { scope: { kind: "project" as const, id }, name, project: null },
      ...teams
        .filter((team) => team.project_id === id)
        .map((team) => placeOfTeam(team, { id, name })),
    ]),
    ...teams
      .filter(({ project_id }) => project_id === null || !known.has(project_id))
      .map((team) => placeOfTeam(team, null)),
  ];
}

/** "Web, Storefront" for a team of a project, or the name alone. */
export function placeText({ name, project }: MemoryPlace): string {
  return project === null ? name : `${name}, ${project.name}`;
}

/** The proposals that wait in the memories that the tree shows (0119/FR-006). */
export function waitingIn(
  places: readonly MemoryPlace[],
  news: NewsByScope,
): number {
  return places
    .map((place): MemoryNews | undefined => news.get(scopeKey(place.scope)))
    .reduce((sum, own) => sum + (own?.waiting ?? 0), 0);
}
