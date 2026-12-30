// SPDX-License-Identifier: AGPL-3.0-or-later

import {
  forceCollide,
  forceLink,
  forceManyBody,
  forceSimulation,
  forceX,
  forceY,
  type Simulation,
  type SimulationLinkDatum,
  type SimulationNodeDatum,
} from "d3-force";
import { boundsOf, type GraphBounds } from "./graph-camera";
import type { GraphStrengths } from "./graph-strengths";
import { hubPlaces, shareOf, type Point } from "./hub-places";

/** The point of a project or a team. */
export interface GraphHub {
  key: string;
  /** The project of a team; null for a project and for a team without one. */
  projectKey: string | null;
  /** Half the width that its name takes on the screen. */
  halfWidth: number;
}

/** The point of one entry. */
export interface GraphDot {
  id: string;
  /** The place of its hub in `hubs`. */
  hub: number;
  radius: number;
}

export interface GraphPlan {
  hubs: readonly GraphHub[];
  dots: readonly GraphDot[];
  /** Two places in `dots` for each line between entries. */
  links: readonly (readonly [number, number])[];
  /** The width of the picture for each unit of its height. */
  aspect: number;
  /** How much larger than on the screen a name is in the graph. */
  nameScale: number;
  strengths: GraphStrengths;
}

/** A point that the forces move; it has a place from the start. */
interface MovingPoint extends Omit<SimulationNodeDatum, "x" | "y">, Point {
  id: string;
}

interface MovingHub extends MovingPoint {
  hub: null;
  halfWidth: number;
  halfHeight: number;
  reach: number;
  groupKey: string;
  isMiddle: boolean;
  crowd: MovingPoint[];
}

interface MovingDot extends MovingPoint {
  hub: MovingHub;
  radius: number;
  /** How far out in its cluster the dot likes to be, from 0 to 1. */
  share: number;
}

interface Spring extends SimulationLinkDatum<MovingPoint> {
  length: number;
  strength: number;
}

/** How warm the graph is after each cause; it cools down until it rests. */
export const HEAT = { open: 1, arrival: 0.4, drag: 0.32 } as const;

/** The ring around a hub that its name keeps free. */
const INNER_RADIUS = 46;
/** The share of the square of the outer radius that one dot takes. */
const ROOM_OF_DOT = 210;
const REST_HEAT = 0.004;
const COOLING = 0.021;
const FRICTION = 0.3;
const HUB_PUSH = -150;
const DOT_PUSH = -26;
const PUSH_REACH = 190;
const PUSH_COARSENESS = 1.1;
const HUB_SPRING = 0.16;
const TEAM_SPRING = 0.3;
const TEAM_GAP = 8;
const LINK_SPRING = 0.07;
const FAR_LINK_SPRING = 0.02;
const LINK_LENGTH = 40;
const DOT_GAP = 2.6;
const DOT_ROOM_STRENGTH = 0.75;
const MIDDLE_PULL = 0.014;
const CLUSTER_PUSH = 0.22;
const CLUSTER_GAP = 4;
const PROJECT_GAP = 64;
/** The longest way of one step, so that no point jumps (0119/SC-009). */
const MOST_SPEED = 8;
const NAME_HALF_HEIGHT = 17;
const NAME_PUSH = 0.35;
/** A new graph starts with its hubs near the middle and swims out. */
const START_SPREAD = 0.45;
const GOLDEN_ANGLE = Math.PI * (3 - Math.sqrt(5));

function outerRadius(dotCount: number): number {
  return Math.sqrt(INNER_RADIUS ** 2 + dotCount * ROOM_OF_DOT);
}

function reachesOf(plan: GraphPlan): number[] {
  const counts = plan.hubs.map(() => 0);
  for (const dot of plan.dots) counts[dot.hub]! += 1;
  return counts.map(outerRadius);
}

/** About the bounds that the graph has at rest, so that the picture can open
 * at its last size; null without any hub. */
export function openingBounds(plan: GraphPlan): GraphBounds | null {
  const reaches = reachesOf(plan);
  const corners = hubPlaces(plan.hubs, reaches, plan.aspect).flatMap(
    ({ x, y }, index) => {
      const reach = reaches[index]! * plan.strengths.distance;
      return [x - reach, y - reach, x + reach, y + reach];
    },
  );
  return boundsOf(Float32Array.from(corners));
}

function hubsOf(plan: GraphPlan): MovingHub[] {
  const reaches = reachesOf(plan);
  const places = hubPlaces(plan.hubs, reaches, plan.aspect);
  return plan.hubs.map((hub, index) => ({
    id: hub.key,
    hub: null,
    halfWidth: hub.halfWidth * plan.nameScale,
    halfHeight: NAME_HALF_HEIGHT * plan.nameScale,
    reach: reaches[index]!,
    groupKey: hub.projectKey ?? hub.key,
    isMiddle: hub.projectKey === null,
    crowd: [],
    x: places[index]!.x * START_SPREAD,
    y: places[index]!.y * START_SPREAD,
  }));
}

/** A new dot starts close to its hub, each one at another side of it. */
function dotsOf(plan: GraphPlan, hubs: readonly MovingHub[]): MovingDot[] {
  return plan.dots.map((dot, index) => {
    const hub = hubs[dot.hub]!;
    const share = shareOf(dot.id);
    const angle = index * GOLDEN_ANGLE;
    const way = 6 + 14 * share;
    return {
      id: dot.id,
      hub,
      radius: dot.radius,
      share,
      x: hub.x + Math.cos(angle) * way,
      y: hub.y + Math.sin(angle) * way,
    };
  });
}

function springsOf(
  plan: GraphPlan,
  hubs: readonly MovingHub[],
  dots: readonly MovingDot[],
): Spring[] {
  const inner = INNER_RADIUS ** 2;
  const toHubs = dots.map((dot) => ({
    source: dot,
    target: dot.hub,
    length: Math.sqrt(inner + dot.share * (dot.hub.reach ** 2 - inner)),
    strength: HUB_SPRING,
  }));
  const projects = new Map(
    hubs.filter((hub) => hub.isMiddle).map((hub) => [hub.id, hub]),
  );
  const toProjects = hubs.flatMap((team) => {
    const project = projects.get(team.groupKey);
    if (team.isMiddle || project === undefined) return [];
    const length = team.reach + project.reach + TEAM_GAP;
    return [{ source: team, target: project, length, strength: TEAM_SPRING }];
  });
  const between = plan.links.map(([first, second]) => {
    const source = dots[first]!;
    const target = dots[second]!;
    const strength = source.hub === target.hub ? LINK_SPRING : FAR_LINK_SPRING;
    return { source, target, length: LINK_LENGTH, strength };
  });
  return [...toHubs, ...toProjects, ...between];
}

/** Pushes two clusters apart as long as they stand in each other. */
function keepApart(
  first: MovingHub,
  second: MovingHub,
  distance: number,
  heat: number,
): void {
  const isOneGroup = first.groupKey === second.groupKey;
  const room =
    (first.reach + second.reach) * distance +
    (isOneGroup ? CLUSTER_GAP : PROJECT_GAP);
  const x = second.x - first.x || 0.1;
  const y = second.y - first.y;
  const way = Math.hypot(x, y);
  if (way >= room) return;
  const push =
    (((room - way) / way) * CLUSTER_PUSH * Math.min(1, heat * 3)) / 2;
  for (const point of first.crowd) nudge(point, -x * push, -y * push);
  for (const point of second.crowd) nudge(point, x * push, y * push);
}

/** No dot stands behind a name: it slides out over the nearest edge. */
function slideOutOfName(dot: MovingDot, hub: MovingHub): void {
  const x = dot.x - hub.x;
  const y = dot.y - hub.y;
  const insideX = hub.halfWidth + dot.radius - Math.abs(x);
  const insideY = hub.halfHeight + dot.radius - Math.abs(y);
  if (insideX <= 0 || insideY <= 0) return;
  if (insideX < insideY) nudge(dot, Math.sign(x || 1) * insideX * NAME_PUSH, 0);
  else nudge(dot, 0, Math.sign(y || dot.share - 0.5) * insideY * NAME_PUSH);
}

function limitSpeed(point: MovingPoint): void {
  const speed = Math.hypot(point.vx ?? 0, point.vy ?? 0);
  if (speed <= MOST_SPEED) return;
  point.vx = ((point.vx ?? 0) * MOST_SPEED) / speed;
  point.vy = ((point.vy ?? 0) * MOST_SPEED) / speed;
}

function nudge(point: MovingPoint, x: number, y: number): void {
  point.vx = (point.vx ?? 0) + x;
  point.vy = (point.vy ?? 0) + y;
}

/**
 * The living graph: all points push each other away, and lines pull like
 * springs, until the graph rests (0119/FR-012). Points count the hubs first
 * and then the dots, in the order of the plan.
 */
export class GraphForces {
  readonly #points: MovingPoint[];
  readonly #simulation: Simulation<MovingPoint, Spring>;

  /** The points that `before` has too stay where they are. */
  constructor(plan: GraphPlan, before: GraphForces | null = null) {
    const { strengths } = plan;
    const hubs = hubsOf(plan);
    if (before) before.#handOver(hubs);
    const dots = dotsOf(plan, hubs);
    if (before) before.#handOver(dots);
    for (const hub of hubs) hub.crowd.push(hub);
    for (const dot of dots) dot.hub.crowd.push(dot);
    this.#points = [...hubs, ...dots];
    const isHub = (point: MovingPoint) => "crowd" in point;
    const middlePull = (point: MovingPoint) =>
      "isMiddle" in point && point.isMiddle ? MIDDLE_PULL : 0;
    // A wide picture has room at its sides, so the pull to its middle is weaker there.
    const aspect = Math.min(2.2, Math.max(0.5, plan.aspect));
    this.#simulation = forceSimulation<MovingPoint, Spring>(this.#points)
      .stop()
      .alpha(before ? before.#simulation.alpha() : HEAT.open)
      .alphaMin(REST_HEAT)
      .alphaDecay(COOLING)
      .velocityDecay(FRICTION)
      .force(
        "push",
        forceManyBody<MovingPoint>()
          .strength(
            (point) => strengths.push * (isHub(point) ? HUB_PUSH : DOT_PUSH),
          )
          .distanceMax(PUSH_REACH)
          .theta(PUSH_COARSENESS),
      )
      .force(
        "springs",
        forceLink<MovingPoint, Spring>(springsOf(plan, hubs, dots))
          .distance((spring) => spring.length * strengths.distance)
          .strength((spring) => spring.strength * strengths.pull),
      )
      .force(
        "room",
        forceCollide<MovingPoint>((point) =>
          "radius" in point ? (point as MovingDot).radius + DOT_GAP : 0,
        ).strength(DOT_ROOM_STRENGTH),
      )
      .force("middleX", forceX<MovingPoint>(0).strength(middlePull))
      .force(
        "middleY",
        forceY<MovingPoint>(0).strength(
          (point) => middlePull(point) * aspect ** 2,
        ),
      )
      .force("clusters", (heat: number) => {
        hubs.forEach((first, index) => {
          for (const second of hubs.slice(index + 1))
            keepApart(first, second, strengths.distance, heat);
        });
      })
      .force("names", () => {
        for (const dot of dots)
          for (const hub of hubs) slideOutOfName(dot, hub);
      })
      // The last force, so that it sees what all others came to.
      .force("speed", () => this.#points.forEach(limitSpeed));
  }

  #handOver(points: readonly MovingPoint[]): void {
    const known = new Map(this.#points.map((point) => [point.id, point]));
    for (const point of points) {
      const { x, y, vx, vy, fx, fy } = known.get(point.id) ?? point;
      Object.assign(point, { x, y, vx, vy, fx, fy });
    }
  }

  /** Falls from 1 to 0 while the graph comes to rest. */
  get heat(): number {
    return this.#simulation.alpha();
  }

  get isAtRest(): boolean {
    return (
      this.#simulation.alpha() <= REST_HEAT &&
      this.#simulation.alphaTarget() === 0
    );
  }

  step(count: number): void {
    this.#simulation.tick(count);
  }

  /** Cools as if this many more steps had been made, so that a slow computer
   * needs no more time until the graph rests. A drag keeps it warm. */
  skip(count: number): void {
    if (this.#simulation.alphaTarget() > 0) return;
    this.#simulation.alpha(this.heat * (1 - COOLING) ** count);
  }

  /** Goes to the end at once, for a person who asks for less motion. */
  settle(): void {
    while (!this.isAtRest) this.#simulation.tick();
  }

  warm(heat: number): void {
    this.#simulation.alpha(Math.max(this.#simulation.alpha(), heat));
  }

  /** Keeps a point at a place, as under the pointer, and the graph warm. */
  drag(index: number, { x, y }: Point): void {
    Object.assign(this.#points[index]!, { x, y, fx: x, fy: y });
    this.#simulation.alphaTarget(HEAT.drag);
    this.warm(HEAT.drag);
  }

  /** Lets a point stand still where it is, while the others move. */
  hold(index: number): void {
    const point = this.#points[index]!;
    point.fx = point.x;
    point.fy = point.y;
  }

  letGo(index: number): void {
    const point = this.#points[index]!;
    point.fx = point.fy = null;
    this.#simulation.alphaTarget(0);
  }

  /** x and y by turns. */
  places(): Float32Array<ArrayBuffer> {
    const places = new Float32Array(2 * this.#points.length);
    this.#points.forEach(({ x, y }, index) => {
      places[2 * index] = x;
      places[2 * index + 1] = y;
    });
    return places;
  }
}
