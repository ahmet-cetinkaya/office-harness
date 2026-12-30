// SPDX-License-Identifier: AGPL-3.0-or-later

import type { GraphPlan } from "./graph-forces";
import { isWaiting, type GraphEntry } from "./memory-graph";
import { scopeKey, type MemoryScope } from "./memory-scope";

/** A project or a team of the tree, with the words for its memory. */
export interface MemoryPlace {
  scope: MemoryScope;
  name: string;
  /** The project of a team; null for a project and for a team without one. */
  project: { id: string; name: string } | null;
}

export interface SceneHub extends MemoryPlace {
  key: string;
  entryCount: number;
  waitingCount: number;
}

export interface SceneDot {
  key: string;
  entry: GraphEntry;
  /** The place of its hub in `hubs`. */
  hub: number;
  radius: number;
  linkCount: number;
  isPinned: boolean;
  isWaiting: boolean;
}

/**
 * Everything that the graph draws. A point is a hub or a dot; its number
 * counts the hubs first and then the dots, as in the places of the forces.
 */
export interface GraphScene {
  hubs: SceneHub[];
  dots: SceneDot[];
  /** Two places in `dots` for each line between entries. */
  links: [number, number][];
  numberOf: ReadonlyMap<string, number>;
  /** The points that a line joins to each point. */
  neighbours: readonly (readonly number[])[];
}

export const PLAIN_RADIUS = 5.4;
const PINNED_RADIUS = 8.2;
const RADIUS_FOR_LINK = 0.55;
const MOST_RADIUS_FOR_LINKS = 3;

/** Each pair once, also when both entries link to each other. */
function linksOf(entries: readonly GraphEntry[]): [number, number][] {
  const places = new Map(
    entries.map((entry, index) => [entry.entry_id, index]),
  );
  const pairs = new Map<string, [number, number]>();
  entries.forEach((entry, source) => {
    for (const id of entry.links) {
      const target = places.get(id);
      if (target === undefined || target === source) continue;
      const pair: [number, number] =
        source < target ? [source, target] : [target, source];
      pairs.set(pair.join(" "), pair);
    }
  });
  return [...pairs.values()];
}

/** An entry whose memory the tree does not know yet waits for the next one. */
export function sceneOf(
  places: readonly MemoryPlace[],
  allEntries: readonly GraphEntry[],
): GraphScene {
  const hubNumbers = new Map(
    places.map((place, index) => [scopeKey(place.scope), index]),
  );
  const entries = allEntries.filter((entry) =>
    hubNumbers.has(scopeKey(entry.scope)),
  );
  const links = linksOf(entries);
  const linkCounts = entries.map(() => 0);
  for (const pair of links) for (const dot of pair) linkCounts[dot]! += 1;
  const dots = entries.map((entry, index): SceneDot => {
    const isPinned = entry.marks.includes("pinned");
    const linkCount = linkCounts[index]!;
    return {
      key: entry.entry_id,
      entry,
      hub: hubNumbers.get(scopeKey(entry.scope))!,
      radius:
        (isPinned ? PINNED_RADIUS : PLAIN_RADIUS) +
        Math.min(MOST_RADIUS_FOR_LINKS, linkCount * RADIUS_FOR_LINK),
      linkCount,
      isPinned,
      isWaiting: isWaiting(entry),
    };
  });
  const hubs = places.map((place, index): SceneHub => {
    const own = dots.filter((dot) => dot.hub === index);
    return {
      ...place,
      key: scopeKey(place.scope),
      entryCount: own.length,
      waitingCount: own.filter((dot) => dot.isWaiting).length,
    };
  });
  const keys = [...hubs, ...dots].map((point) => point.key);
  return {
    hubs,
    dots,
    links,
    numberOf: new Map(keys.map((key, number) => [key, number])),
    neighbours: neighboursOf(hubs, dots, links),
  };
}

/** The number of the project's hub for a team, or null. */
export function projectHubOf(
  hubs: readonly SceneHub[],
  hub: SceneHub,
): number | null {
  const { project } = hub;
  if (project === null) return null;
  const number = hubs.findIndex(
    ({ scope }) => scope.kind === "project" && scope.id === project.id,
  );
  return number < 0 ? null : number;
}

function neighboursOf(
  hubs: readonly SceneHub[],
  dots: readonly SceneDot[],
  links: readonly [number, number][],
): number[][] {
  const neighbours: number[][] = [...hubs, ...dots].map(() => []);
  const join = (first: number, second: number) => {
    neighbours[first]!.push(second);
    neighbours[second]!.push(first);
  };
  dots.forEach((dot, index) => join(dot.hub, hubs.length + index));
  hubs.forEach((hub, index) => {
    const project = projectHubOf(hubs, hub);
    if (project !== null) join(index, project);
  });
  for (const [first, second] of links)
    join(hubs.length + first, hubs.length + second);
  return neighbours;
}

/** The points that shine while the pointer is on one of them. A project
 * shines with everything of its teams. */
export function litAround(
  scene: GraphScene,
  point: number,
): ReadonlySet<number> {
  const lit = new Set([point, ...scene.neighbours[point]!]);
  if (scene.hubs[point]?.scope.kind !== "project") return lit;
  scene.hubs.forEach((hub, index) => {
    if (projectHubOf(scene.hubs, hub) !== point) return;
    for (const own of scene.neighbours[index]!) lit.add(own);
  });
  return lit;
}

/** The points that shine while a search or a filter leaves others out. */
export function litFor(
  scene: GraphScene,
  matches: readonly GraphEntry[],
): ReadonlySet<number> {
  const lit = new Set<number>();
  for (const entry of matches) {
    const number = scene.numberOf.get(entry.entry_id);
    if (number === undefined) continue;
    lit.add(number);
    lit.add(scene.dots[number - scene.hubs.length]!.hub);
  }
  return lit;
}

export function planOf(
  scene: GraphScene,
  halfWidths: readonly number[],
  { aspect, nameScale }: Pick<GraphPlan, "aspect" | "nameScale">,
): GraphPlan {
  return {
    hubs: scene.hubs.map((hub, index) => {
      const project = projectHubOf(scene.hubs, hub);
      return {
        key: hub.key,
        projectKey: project === null ? null : scene.hubs[project]!.key,
        halfWidth: halfWidths[index]!,
      };
    }),
    dots: scene.dots.map(({ key, hub, radius }) => ({ id: key, hub, radius })),
    links: scene.links,
    aspect,
    nameScale,
  };
}

/** True when the forces of both plans are the same, so nothing has to move. */
export function isSamePlan(first: GraphPlan, second: GraphPlan): boolean {
  return JSON.stringify(first) === JSON.stringify(second);
}
