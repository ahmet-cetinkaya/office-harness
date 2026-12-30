// SPDX-License-Identifier: AGPL-3.0-or-later

import {
  forceCollide,
  forceSimulation,
  forceX,
  forceY,
  type SimulationNodeDatum,
} from "d3-force";

export interface Point {
  x: number;
  y: number;
}

interface HubOfGroup {
  key: string;
  projectKey: string | null;
}

const GROUP_GAP = 26;
const GROUP_ROUNDS = 260;
const FULL_TURN = 2 * Math.PI;

/** A number from 0 to 1 that follows from an id alone (FNV-1a). */
export function shareOf(id: string): number {
  let value = 0x811c9dc5;
  for (let index = 0; index < id.length; index += 1)
    value = Math.imul(value ^ id.charCodeAt(index), 0x01000193);
  // The last characters reach the high bits only after a mix.
  value = Math.imul(value ^ (value >>> 15), 0x2c1b3c6d);
  value = Math.imul(value ^ (value >>> 12), 0x297a2d39);
  return ((value ^ (value >>> 15)) >>> 0) / 2 ** 32;
}

interface Group extends Omit<SimulationNodeDatum, "x" | "y">, Point {
  members: { hub: number; x: number; y: number }[];
  reach: number;
}

/** The teams of a project stand around it; a team without one stands alone. */
function groupsOf(
  hubs: readonly HubOfGroup[],
  radii: readonly number[],
): Group[] {
  const teamsOf = new Map<string, number[]>();
  for (const hub of hubs) if (hub.projectKey === null) teamsOf.set(hub.key, []);
  hubs.forEach((hub, index) => {
    if (hub.projectKey !== null) teamsOf.get(hub.projectKey)?.push(index);
  });
  return hubs.flatMap((hub, index) => {
    const teams = teamsOf.get(hub.key);
    if (hub.projectKey !== null || teams === undefined) return [];
    const own = radii[index]!;
    const members = [{ hub: index, x: 0, y: 0 }];
    let reach = own;
    const turn = shareOf(hub.key);
    teams.forEach((team, place) => {
      const radius = radii[team]!;
      // Many teams need a wider ring, so that neighbours do not overlap.
      const ring =
        teams.length < 3 ? 0 : radius / Math.sin(Math.PI / teams.length);
      const way = Math.max(own + radius, ring);
      const angle = (turn + place / teams.length) * FULL_TURN;
      members.push({
        hub: team,
        x: Math.cos(angle) * way,
        y: Math.sin(angle) * way,
      });
      reach = Math.max(reach, way + radius);
    });
    return [{ members, reach, x: 0, y: 0 }];
  });
}

/** Places where the hubs do not stand in each other, a team beside its project. */
export function hubPlaces(
  hubs: readonly HubOfGroup[],
  radii: readonly number[],
  aspect: number,
): Point[] {
  const groups = groupsOf(hubs, radii);
  const width = Math.min(2.2, Math.max(0.5, aspect));
  groups.forEach((group, index) => {
    const angle = (index / groups.length) * FULL_TURN;
    group.x = Math.cos(angle) * group.reach * width;
    group.y = Math.sin(angle) * group.reach;
  });
  forceSimulation(groups)
    .force(
      "room",
      forceCollide<Group>((group) => group.reach + GROUP_GAP).iterations(4),
    )
    .force("x", forceX<Group>(0).strength(0.05))
    .force("y", forceY<Group>(0).strength(0.05 * width ** 2))
    .stop()
    .tick(GROUP_ROUNDS);
  const places = hubs.map(() => ({ x: 0, y: 0 }));
  for (const group of groups)
    for (const member of group.members)
      places[member.hub] = { x: group.x + member.x, y: group.y + member.y };
  return places;
}
