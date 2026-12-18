// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import { Vector3 } from "three";

import type { Building } from "../building";
import { DECOR_COLORS } from "./art/decor-colors";
import { deskFurniture } from "./desk-furniture";
import { deskPropPartsOf, deskPropSetOf } from "./desk-props";
import { DESK_FOOTPRINTS, DESK_KINDS } from "./furniture-kinds";
import { furnishingCacheStats, resetFurnishingCache } from "./furnishing-cache";
import { CEO_PIN_MIN_HEIGHT } from "../../layout-mode";
import { officeOf, type OfficeSeed } from "./furniture-fixtures";
import {
  boxCorners,
  DESK_SIZE,
  isometricLayout,
  projectInFloor,
  screenBoundsOf,
  type IsometricDesk,
  type IsometricFloor,
  type IsometricLayout,
  type SceneBox,
  type ScreenBox,
} from "./isometric-layout";
import {
  screenBoxesOverlap,
  worldBoxesOverlap,
  type WorldBox,
} from "./prop-obstacles";
import { PROP_SIZES, type ScenePropPlacement } from "./room-furniture";
import { shadeOf } from "./light";

/*
 * The desk props on the real layout (0064/T11; FR-003, FR-005, 0051/FR-008).
 * The checks read the boxes of the layout and the places that it reserves, and
 * not the placement code, so a wrong place cannot pass by agreeing with itself.
 */

const AREA = CEO_PIN_MIN_HEIGHT - 1;
const WIDTHS = [336, 700, 1128] as const;
const TEAM_SIZES = [1, 2, 3, 5, 6, 8, 9, 11, 12, 14] as const;
/** The laptop of a desk in its largest state: 30 wide, 14 deep, 6 from the front. */
const LAPTOP = { halfWidth: 15, fromFront: 6, depth: 14, height: 12 };
const DESK_TOP_THICKNESS = 7;
/** From where the character stands to the middle of its desk: the desk's half depth, the gap, and the character's half depth. */
const CHARACTER_TO_DESK_CENTRE = DESK_SIZE.depth / 2 + 2 + 1;
/** A part that starts higher over the desk top than the tallest kind belongs to something above it. */
const TALLEST_KIND_HEIGHT = Math.max(
  ...DESK_KINDS.map((kind) => DESK_FOOTPRINTS[kind].height),
);
const TOLERANCE = 1e-6;
const MIN_SHADE_GAP = 0.1;
const MIN_SHOWN_SIZE = 1;
const MIN_CHANNEL_GAP = 5;
const TOP = new Vector3(0, 1, 0);
const FRONT = new Vector3(0, 0, 1);
const SIDE = new Vector3(1, 0, 0);

/** Twelve floors: ten team floors of the sizes above, the CEO floor with temps, and the No team floor. */
const OFFICE: OfficeSeed = {
  teams: TEAM_SIZES.map((size) => ({ id: `team-${size}`, size })),
  hasCeo: true,
  temps: 3,
  looseAgents: 6,
};

function layoutOf(
  building: Building,
  width: number,
  hasProps = true,
): IsometricLayout {
  return isometricLayout({ building, width, floorAreaHeight: AREA, hasProps });
}

/** A part of a desk prop, in units from the front middle of its desk top. */
interface LocalPart {
  center: { x: number; y: number; z: number };
  size: { x: number; y: number; z: number };
}

interface DeskPropView {
  agentId: string;
  floor: IsometricFloor;
  desk: IsometricDesk;
  deskTop: SceneBox;
  /** The boxes and the shapes that stand on the desk top beside the laptop. */
  parts: WorldBox[];
  /** The same parts, in units from the middle of the front edge of the desk top surface. */
  local: LocalPart[];
}

function isDeskTop({ tone, size }: SceneBox): boolean {
  return (
    tone === "desk" &&
    size.x === DESK_SIZE.width &&
    size.y === DESK_TOP_THICKNESS &&
    size.z === DESK_SIZE.depth
  );
}

function shapeBoxOf({ kind, base }: ScenePropPlacement): WorldBox {
  const size = PROP_SIZES[kind];
  return { center: { x: base.x, y: base.y + size.y / 2, z: base.z }, size };
}

function isOnDeskTop(part: WorldBox, deskTop: SceneBox): boolean {
  const surface = deskTop.center.y + deskTop.size.y / 2;
  const bottom = part.center.y - part.size.y / 2;
  const isAbove =
    bottom >= surface - TOLERANCE && bottom < surface + TALLEST_KIND_HEIGHT;
  const isNear =
    Math.abs(part.center.x - deskTop.center.x) <= deskTop.size.x / 2 &&
    Math.abs(part.center.z - deskTop.center.z) <= deskTop.size.z / 2;
  const isBesideLaptop =
    Math.abs(part.center.x - deskTop.center.x) > LAPTOP.halfWidth;
  return isAbove && isNear && isBesideLaptop;
}

function boundsOf(parts: readonly WorldBox[]): WorldBox {
  const lows = { x: Infinity, y: Infinity, z: Infinity };
  const highs = { x: -Infinity, y: -Infinity, z: -Infinity };
  for (const { center, size } of parts) {
    for (const axis of ["x", "y", "z"] as const) {
      lows[axis] = Math.min(lows[axis], center[axis] - size[axis] / 2);
      highs[axis] = Math.max(highs[axis], center[axis] + size[axis] / 2);
    }
  }
  return {
    center: {
      x: (lows.x + highs.x) / 2,
      y: (lows.y + highs.y) / 2,
      z: (lows.z + highs.z) / 2,
    },
    size: {
      x: highs.x - lows.x,
      y: highs.y - lows.y,
      z: highs.z - lows.z,
    },
  };
}

/** The props that every occupied desk of the layout shows, read from its boxes and shapes. */
function deskPropViews(layout: IsometricLayout): DeskPropView[] {
  const deskTops = layout.boxes.filter(isDeskTop);
  return layout.floors.flatMap((floor) =>
    floor.desks.map((desk) => {
      const deskTop = deskTops.find(
        ({ center }) =>
          center.x === desk.home.x &&
          center.z - desk.home.z === CHARACTER_TO_DESK_CENTRE &&
          center.y > desk.home.y &&
          center.y - desk.home.y < DESK_SIZE.height,
      );
      if (deskTop === undefined) throw new Error("A desk has no top");
      const surface = deskTop.center.y + deskTop.size.y / 2;
      const front = deskTop.center.z + deskTop.size.z / 2;
      const parts = [...layout.boxes, ...layout.props.map(shapeBoxOf)].filter(
        (part) => isOnDeskTop(part, deskTop),
      );
      const local = parts.map(({ center, size }) => ({
        size,
        center: {
          x: center.x - deskTop.center.x,
          y: center.y - surface,
          z: center.z - front,
        },
      }));
      return {
        agentId: desk.desk.agentId,
        floor,
        desk,
        deskTop,
        parts,
        local,
      };
    }),
  );
}

/** The part of the mascot's screen box that the desk does not hide (0064/OD-9). */
function mascotAboveDeskOf(
  floor: IsometricFloor,
  desk: IsometricDesk,
  deskTop: SceneBox,
): ScreenBox {
  const mascot = floor.reservedPlaces.find(
    ({ kind, agentId }) => kind === "mascot" && agentId === desk.desk.agentId,
  )!.box;
  const surface = deskTop.center.y + deskTop.size.y / 2;
  const back = deskTop.center.z - deskTop.size.z / 2;
  const edgeY = [-1, 1].map(
    (side) =>
      projectInFloor(floor.view, {
        x: deskTop.center.x + (side * deskTop.size.x) / 2,
        y: surface,
        z: back,
      }).y,
  );
  return { ...mascot, height: Math.max(...edgeY) - mascot.top };
}

function placesOf(floor: IsometricFloor, agentId: string): ScreenBox[] {
  return floor.reservedPlaces
    .filter((place) => place.agentId === agentId && place.kind !== "mascot")
    .map(({ box }) => box);
}

describe("the desk props of every desk (0064/T11, FR-003, FR-005)", () => {
  for (const width of WIDTHS) {
    const layout = layoutOf(officeOf(OFFICE), width);
    const views = deskPropViews(layout);

    test(`at ${width} units, 12 floors, every occupied desk shows a prop on its top`, () => {
      expect(layout.floors.length).toBe(TEAM_SIZES.length + 2);
      expect(views.length).toBeGreaterThan(0);
      for (const { parts, agentId } of views) {
        expect({ agentId, shown: parts.length > 0 }).toEqual({
          agentId,
          shown: true,
        });
      }
    });

    test(`at ${width} units, no prop crosses the desk edge, covers the laptop, or exceeds its kind`, () => {
      for (const { parts, deskTop, agentId } of views) {
        const surface = deskTop.center.y + deskTop.size.y / 2;
        const front = deskTop.center.z + deskTop.size.z / 2;
        const laptop: WorldBox = {
          center: {
            x: deskTop.center.x,
            y: surface + LAPTOP.height / 2,
            z: front - LAPTOP.fromFront - LAPTOP.depth / 2,
          },
          size: {
            x: 2 * LAPTOP.halfWidth,
            y: LAPTOP.height,
            z: LAPTOP.depth,
          },
        };
        for (const side of [-1, 1]) {
          const onSide = parts.filter(
            ({ center }) => Math.sign(center.x - deskTop.center.x) === side,
          );
          if (onSide.length === 0) continue;
          const bounds = boundsOf(onSide);
          const kindOfSide = deskPropSetOf(agentId).find(
            (prop) => prop.side === (side < 0 ? "left" : "right"),
          )!;
          const cap = DESK_FOOTPRINTS[kindOfSide.kind];
          expect(bounds.size.x).toBeLessThanOrEqual(cap.width + TOLERANCE);
          expect(bounds.size.z).toBeLessThanOrEqual(cap.depth + TOLERANCE);
          expect(bounds.size.y).toBeLessThanOrEqual(cap.height + TOLERANCE);
          expect(worldBoxesOverlap(bounds, laptop)).toBe(false);
          for (const axis of ["x", "z"] as const) {
            const half = deskTop.size[axis] / 2;
            expect(bounds.center[axis] - bounds.size[axis] / 2).toBeGreaterThan(
              deskTop.center[axis] - half,
            );
            expect(bounds.center[axis] + bounds.size[axis] / 2).toBeLessThan(
              deskTop.center[axis] + half,
            );
          }
        }
      }
    });

    test(`at ${width} units, no prop covers the mascot in any pose, the plate, the sleep sign, or the focus mark`, () => {
      for (const { parts, floor, desk, deskTop, agentId } of views) {
        const mascot = mascotAboveDeskOf(floor, desk, deskTop);
        const places = [mascot, ...placesOf(floor, agentId)];
        for (const side of [-1, 1]) {
          const onSide = parts.filter(
            ({ center }) => Math.sign(center.x - deskTop.center.x) === side,
          );
          if (onSide.length === 0) continue;
          const bounds = boundsOf(onSide);
          const shown = screenBoundsOf(
            floor.view,
            boxCorners(bounds.center, bounds.size),
          );
          for (const place of places) {
            expect(screenBoxesOverlap(shown, place)).toBe(false);
          }
        }
      }
    });
  }
});

describe("the desk props follow the agent and nothing else (0064/FR-003)", () => {
  const building = officeOf(OFFICE);

  function localPropsOf(layout: IsometricLayout): Map<string, LocalPart[]> {
    return new Map(deskPropViews(layout).map((v) => [v.agentId, v.local]));
  }

  function withAgents(
    source: Building,
    patch: { status: string; command: string },
  ): Building {
    const patched = (desk: Building["floors"][number]["others"][number]) => ({
      ...desk,
      agent: { ...desk.agent, ...patch },
    });
    return {
      ...source,
      floors: source.floors.map((floor) => ({
        ...floor,
        lead: floor.lead === null ? null : patched(floor.lead),
        others: floor.others.map(patched),
      })),
    };
  }

  test("a change of status and of command keeps the boxes of the props of each desk", () => {
    const before = localPropsOf(layoutOf(building, 1128));
    const after = localPropsOf(
      layoutOf(withAgents(building, { status: "idle", command: "zsh" }), 1128),
    );
    expect(before.size).toBeGreaterThan(0);
    expect(after).toEqual(before);
  });

  test("an agent that moves to another floor keeps its set", () => {
    const alone = officeOf({
      teams: [{ id: "first", agentPrefix: "agent", size: 6 }],
    });
    const moved = officeOf({
      teams: [
        { id: "other", size: 3 },
        { id: "second", agentPrefix: "agent", size: 6 },
      ],
      hasCeo: true,
    });
    const before = localPropsOf(layoutOf(alone, 700));
    const after = localPropsOf(layoutOf(moved, 1128));
    expect(before.size).toBe(6);
    for (const [agentId, parts] of before) {
      expect(after.get(agentId)).toEqual(parts);
    }
  });

  test("the cache of the room props never serves a stale set of desk props", () => {
    const team = (agentPrefix: string) =>
      officeOf({ teams: [{ id: "alpha", agentPrefix, size: 8 }] });
    resetFurnishingCache();
    layoutOf(team("one"), 1128);
    const missesBefore = furnishingCacheStats().misses;
    const second = layoutOf(team("two"), 1128);
    expect(furnishingCacheStats().misses).toBe(missesBefore);
    resetFurnishingCache();
    const fresh = layoutOf(team("two"), 1128);
    expect(second.boxes).toEqual(fresh.boxes);
    expect(second.props).toEqual(fresh.props);
  });

  test("a rebuild that changes no desk reuses the parts of each desk (OD-17)", () => {
    resetFurnishingCache();
    const first = layoutOf(building, 1128);
    const second = layoutOf(building, 1128);
    const firstDeskTops = new Set(first.boxes.filter(isDeskTop));
    const secondDeskTops = second.boxes.filter(isDeskTop);
    expect(secondDeskTops.length).toBeGreaterThan(0);
    expect(secondDeskTops.every((top) => firstDeskTops.has(top))).toBe(true);
    expect(second.boxes).toEqual(first.boxes);
    expect(second.props).toEqual(first.props);
  });

  test("a change of status or of width builds the desk parts again, equal to a fresh build (OD-17)", () => {
    const starting = withAgents(building, {
      status: "starting",
      command: "sh",
    });
    resetFurnishingCache();
    layoutOf(building, 1128);
    const cachedStatus = layoutOf(starting, 1128);
    const cachedWidth = layoutOf(starting, 900);
    resetFurnishingCache();
    const freshStatus = layoutOf(starting, 1128);
    resetFurnishingCache();
    const freshWidth = layoutOf(starting, 900);
    expect(cachedStatus.boxes).toEqual(freshStatus.boxes);
    expect(cachedStatus.props).toEqual(freshStatus.props);
    expect(cachedWidth.boxes).toEqual(freshWidth.boxes);
    expect(cachedWidth.props).toEqual(freshWidth.props);
    expect(cachedStatus.boxes).not.toEqual(layoutOf(building, 1128).boxes);
  });

  test("a desk with no agent shows no prop", () => {
    const hidingLead = officeOf({
      teams: [{ id: "alpha", size: 4 }],
      search: "member",
    });
    const layout = layoutOf(hidingLead, 1128);
    const occupied = new Set(layout.desks.map(({ home }) => home.x));
    const emptyTops = layout.boxes
      .filter(isDeskTop)
      .filter(({ center }) => !occupied.has(center.x));
    expect(emptyTops.length).toBeGreaterThan(0);
    const parts = [...layout.boxes, ...layout.props.map(shapeBoxOf)];
    for (const deskTop of emptyTops) {
      expect(parts.some((part) => isOnDeskTop(part, deskTop))).toBe(false);
    }
  });
});

describe("hidden props leave the desk as it was (0064/A14)", () => {
  test("a layout without props has no part on any desk top beside the laptop", () => {
    const layout = layoutOf(officeOf(OFFICE), 1128, false);
    const deskTops = layout.boxes.filter(isDeskTop);
    const parts = [...layout.boxes, ...layout.props.map(shapeBoxOf)];
    expect(deskTops.length).toBeGreaterThan(0);
    for (const deskTop of deskTops) {
      expect(parts.some((part) => isOnDeskTop(part, deskTop))).toBe(false);
    }
  });

  test("a desk furnished with props is the same desk with only their boxes added", () => {
    const deskBox = {
      center: { x: 100, y: 12, z: 60 },
      size: { x: DESK_SIZE.width, y: DESK_SIZE.height, z: DESK_SIZE.depth },
    };
    const propBoxes = deskPropPartsOf(
      deskPropSetOf("agent-ada"),
      deskBox,
    ).boxes;
    expect(propBoxes.length).toBeGreaterThan(0);
    for (const laptop of ["lit", "dim", "closed"] as const) {
      expect(deskFurniture(deskBox, laptop, propBoxes)).toEqual([
        ...deskFurniture(deskBox, laptop, []),
        ...propBoxes,
      ]);
    }
    expect(deskFurniture(deskBox, null, propBoxes)).toEqual(
      deskFurniture(deskBox, null, []),
    );
  });
});

describe("the text of the props that a desk reports (0064/FR-003)", () => {
  /** How many parts a text names: each prop is `side:kind:part+part`. */
  function partCountOf(propsKey: string): number {
    return propsKey
      .split("|")
      .reduce((count, prop) => count + prop.split(":")[2].split("+").length, 0);
  }

  test("names as many parts as the layout draws on the desk top beside the laptop", () => {
    for (const width of WIDTHS) {
      const views = deskPropViews(layoutOf(officeOf(OFFICE), width));
      expect(views.length, `${width}`).toBeGreaterThan(0);
      for (const view of views) {
        expect(partCountOf(view.desk.propsKey), view.agentId).toBe(
          view.parts.length,
        );
      }
    }
  });

  test("names the kind and the side of each prop of the set of the agent id, at every width", () => {
    for (const width of WIDTHS) {
      const views = deskPropViews(layoutOf(officeOf(OFFICE), width));
      expect(views.length, `${width}`).toBeGreaterThan(0);
      for (const { agentId, desk } of views) {
        const named = desk.propsKey
          .split("|")
          .map((prop) => prop.split(":").slice(0, 2).join(":"));
        const expected = deskPropSetOf(agentId).map(
          ({ side, kind }) => `${side}:${kind}`,
        );
        expect(named, agentId).toEqual(expected);
      }
    }
  });

  test("is empty for every desk when the props are hidden", () => {
    const layout = layoutOf(officeOf(OFFICE), 1128, false);
    const keys = layout.floors.flatMap(({ desks }) =>
      desks.map(({ propsKey }) => propsKey),
    );
    expect(keys.length).toBeGreaterThan(0);
    expect(keys.every((key) => key === "")).toBe(true);
  });
});

describe("the shapes of the desk kinds (0064/D5)", () => {
  const deskBox: WorldBox = {
    center: { x: 100, y: 12, z: 60 },
    size: { x: DESK_SIZE.width, y: DESK_SIZE.height, z: DESK_SIZE.depth },
  };

  function partsOfKind(kind: (typeof DESK_KINDS)[number]) {
    return deskPropPartsOf([{ kind, side: "left" }], deskBox);
  }

  test("every kind has parts and stays inside the cap of its kind, on the desk top", () => {
    for (const kind of DESK_KINDS) {
      const { boxes, shapes } = partsOfKind(kind);
      expect(boxes.length + shapes.length).toBeGreaterThan(0);
      const bounds = boundsOf([...boxes, ...shapes.map(shapeBoxOf)]);
      const cap = DESK_FOOTPRINTS[kind];
      expect(bounds.size.x).toBeLessThanOrEqual(cap.width + TOLERANCE);
      expect(bounds.size.z).toBeLessThanOrEqual(cap.depth + TOLERANCE);
      expect(bounds.size.y).toBeLessThanOrEqual(cap.height + TOLERANCE);
      expect(bounds.center.y - bounds.size.y / 2).toBeCloseTo(24);
    }
  });

  test("every kind is solid and shows a top, a front, and a side in three shades", () => {
    const shades = [TOP, FRONT, SIDE].map(shadeOf);
    const brightest = Math.max(...shades);
    for (const [index, shade] of shades.entries()) {
      for (const other of shades.slice(index + 1)) {
        expect(Math.abs(shade - other) / brightest).toBeGreaterThanOrEqual(
          MIN_SHADE_GAP,
        );
      }
    }
    for (const kind of DESK_KINDS) {
      const { boxes, shapes } = partsOfKind(kind);
      const isSolid = [...boxes, ...shapes.map(shapeBoxOf)].some(({ size }) =>
        [size.x, size.y, size.z].every((side) => side >= MIN_SHOWN_SIZE),
      );
      expect(isSolid).toBe(true);
    }
  });

  test("a part is a tone and a place only, so no text shows", () => {
    for (const kind of DESK_KINDS) {
      const { boxes, shapes } = partsOfKind(kind);
      for (const part of boxes) {
        expect(Object.keys(part).sort()).toEqual(["center", "size", "tone"]);
      }
      for (const shape of shapes) {
        expect(Object.keys(shape).sort()).toEqual(["base", "kind"]);
      }
    }
  });

  test("the top and the front of each fixed tone of a desk prop differ in shade", () => {
    const channelsOf = (hex: string, shade: number) =>
      [1, 3, 5].map((start) =>
        Math.min(
          255,
          Math.round(parseInt(hex.slice(start, start + 2), 16) * shade),
        ),
      );
    const tones = new Set(
      DESK_KINDS.flatMap((kind) =>
        partsOfKind(kind).boxes.map(({ tone }) => tone),
      ),
    );
    for (const tone of tones) {
      if (!(tone in DECOR_COLORS)) continue;
      const hex = DECOR_COLORS[tone as keyof typeof DECOR_COLORS];
      const top = channelsOf(hex, shadeOf(TOP));
      const front = channelsOf(hex, shadeOf(FRONT));
      const gap = Math.max(...top.map((c, i) => Math.abs(c - front[i])));
      expect(gap).toBeGreaterThanOrEqual(MIN_CHANNEL_GAP);
    }
  });
});
