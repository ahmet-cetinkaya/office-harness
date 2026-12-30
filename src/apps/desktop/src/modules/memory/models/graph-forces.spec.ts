// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import { boundsOf } from "./graph-camera";
import {
  GraphForces,
  HEAT,
  type GraphDot,
  type GraphPlan,
} from "./graph-forces";

import {
  DEFAULT_STRENGTHS,
  STRENGTH_NAMES,
  STRENGTH_RANGES,
  type GraphStrengths,
} from "./graph-strengths";

const HUBS = [
  { key: "project:shop", projectKey: null, halfWidth: 60 },
  { key: "team:web", projectKey: "project:shop", halfWidth: 45 },
  { key: "team:pay", projectKey: "project:shop", halfWidth: 45 },
  { key: "team:alone", projectKey: null, halfWidth: 45 },
];
const RADIUS = 6;
const DOTS = HUBS.flatMap((_, hub) =>
  Array.from({ length: 40 }, (_, index) => ({
    id: `entry-${hub}-${index}`,
    hub,
    radius: RADIUS,
  })),
);
const LINKED = HUBS.length;
const FAR = HUBS.length + DOTS.length - 1;

function planOf(
  dots: GraphDot[],
  strengths: GraphStrengths = DEFAULT_STRENGTHS,
): GraphPlan {
  const links = [[0, 1] as const, [1, 5] as const];
  return { hubs: HUBS, dots, links, aspect: 1.4, nameScale: 1, strengths };
}

function restingGraph(): GraphForces {
  const forces = new GraphForces(planOf(DOTS));
  forces.settle();
  return forces;
}

const pointOf = (forces: GraphForces, index: number) => {
  const places = forces.places();
  return { x: places[2 * index]!, y: places[2 * index + 1]! };
};

function wayBetween(
  first: { x: number; y: number },
  second: { x: number; y: number },
): number {
  return Math.hypot(first.x - second.x, first.y - second.y);
}

function widthOf(forces: GraphForces): number {
  const { left, right } = boundsOf(forces.places())!;
  return right - left;
}

describe("GraphForces", () => {
  test("rests within 5 seconds of steps", () => {
    const forces = new GraphForces(planOf(DOTS));
    expect(forces.isAtRest).toBe(false);
    forces.step(5 * 60);
    expect(forces.isAtRest).toBe(true);
  });

  test("rests as early when steps are missed, but not during a drag", () => {
    const forces = new GraphForces(planOf(DOTS));
    for (let turn = 0; turn < 60; turn += 1) {
      forces.step(3);
      forces.skip(2);
    }
    expect(forces.isAtRest).toBe(true);
    forces.drag(LINKED, { x: 0, y: 0 });
    forces.skip(1000);
    expect(forces.heat).toBe(HEAT.drag);
  });

  test("gives the same picture for the same office", () => {
    expect(restingGraph().places()).toEqual(restingGraph().places());
  });

  test("lets no dot stand over another one or behind a name", () => {
    const forces = restingGraph();
    const points = DOTS.map((_, index) => pointOf(forces, HUBS.length + index));
    const touching = points.flatMap((point, index) =>
      points
        .slice(index + 1)
        .filter((other) => wayBetween(point, other) < 2 * RADIUS),
    );
    expect(touching).toEqual([]);
    const behindNames = points.filter((point) =>
      HUBS.some((hub, index) => {
        const { x, y } = pointOf(forces, index);
        return (
          Math.abs(point.x - x) < hub.halfWidth && Math.abs(point.y - y) < 13
        );
      }),
    );
    expect(behindNames).toEqual([]);
  });

  test("keeps a dragged dot at its place, and a linked one follows", () => {
    const forces = restingGraph();
    const [dotBefore, linkedBefore] = [LINKED, LINKED + 1].map((index) =>
      pointOf(forces, index),
    );
    const goal = { x: dotBefore!.x + 300, y: dotBefore!.y };
    forces.drag(LINKED, goal);
    forces.step(60);
    expect(forces.isAtRest).toBe(false);
    expect(wayBetween(pointOf(forces, LINKED), goal)).toBeLessThan(0.01);
    expect(
      wayBetween(pointOf(forces, LINKED + 1), linkedBefore!),
    ).toBeGreaterThan(3);
    forces.letGo(LINKED);
    forces.settle();
    expect(wayBetween(pointOf(forces, LINKED), goal)).toBeGreaterThan(100);
  });

  test("a held dot stands still while the others move", () => {
    const forces = new GraphForces(planOf(DOTS));
    forces.step(10);
    const before = pointOf(forces, FAR);
    forces.hold(FAR);
    forces.step(30);
    expect(pointOf(forces, FAR)).toEqual(before);
  });

  test("one more dot starts at its hub, and no point jumps", () => {
    const before = restingGraph();
    const more = [...DOTS, { id: "new", hub: 1, radius: RADIUS }];
    const after = new GraphForces(planOf(more), before);
    expect(pointOf(after, FAR)).toEqual(pointOf(before, FAR));
    const newcomer = HUBS.length + more.length - 1;
    expect(
      wayBetween(pointOf(after, newcomer), pointOf(after, 1)),
    ).toBeLessThan(25);
    after.warm(HEAT.arrival);
    expect(after.isAtRest).toBe(false);
    after.step(5 * 60);
    expect(after.isAtRest).toBe(true);
  });

  test("rests and holds together at the ends of each strength (0119/SC-012)", () => {
    const usual = widthOf(restingGraph());
    for (const name of STRENGTH_NAMES)
      for (const end of ["least", "most"] as const) {
        const value = STRENGTH_RANGES[name][end];
        const plan = planOf(DOTS, { ...DEFAULT_STRENGTHS, [name]: value });
        const forces = new GraphForces(plan);
        forces.step(5 * 60);
        expect(forces.isAtRest).toBe(true);
        expect(widthOf(forces) / usual).toBeWithin(0.5, 2.2);
      }
  });

  test("works with hubs that have no dots, and with nothing at all", () => {
    const empty = { ...planOf([]), links: [] };
    const hubsAlone = new GraphForces(empty);
    hubsAlone.settle();
    expect([...hubsAlone.places()].every(Number.isFinite)).toBe(true);
    expect(new GraphForces({ ...empty, hubs: [] }).places()).toHaveLength(0);
  });
});
