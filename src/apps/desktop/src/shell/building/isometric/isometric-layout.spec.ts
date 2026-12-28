// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";

import type { Agent } from "../../../modules/agent";
import type { HierarchyTreeTeam } from "../../../modules/hierarchy";
import {
  CHARACTER_KINDS,
  PLACEHOLDER_KIND,
  type ArtKind,
} from "../../assets/characters/character-kind";
import { CEO_PIN_MIN_HEIGHT } from "../../layout-mode";
import { buildBuilding, type Building } from "../building";
import {
  BACK_WALL_SHRINK,
  boxCorners,
  BOB_LIFT_PX,
  BREATHE_SCALE,
  DRIFT_LIFT_PX,
  ISOMETRIC_COLUMN_WIDTH,
  characterBoxAt,
  floorViewAt,
  isometricLayout,
  liftToWorld,
  project,
  projectInFloor,
  sceneContentKey,
  sceneContentOf,
  screenBoundsOf,
  shrinkIn,
  sleepSignQuadAt,
  viewMatrix,
  type IsometricDesk,
  type IsometricFloor,
  type IsometricLayout,
  type ReservedPlace,
  type ReservedPlaceKind,
  type ScreenBox,
  type ScreenPoint,
  type SceneBox,
  type WorldPoint,
} from "./isometric-layout";
import { chairAt, deskFurniture } from "./desk-furniture";
import { furnishingCacheStats, resetFurnishingCache } from "./furnishing-cache";
import { officeOf, type OfficeSeed } from "./furniture-fixtures";
import { propGeometry } from "./furniture";
import { mascotGeometry } from "./mascots";
import { screenBoxesOverlap } from "./prop-obstacles";
import type { SceneTone } from "./scene-colors";
import { boxShapeOf, meshGroupsOf } from "./solid-shapes";

const WIDE = 1200;
/** The narrowest middle region, 360 CSS px, less the view's padding. */
const NARROW = 336;
/** The Office view beside the agent region in a window 1080 CSS px wide. */
const BESIDE_AGENT_REGION = 456;
const TALL_AREA = CEO_PIN_MIN_HEIGHT;
const SHORT_AREA = CEO_PIN_MIN_HEIGHT - 1;
const WIDEST_PLATE = 140;

function agent(id: string, extra: Partial<Agent> = {}): Agent {
  return {
    id,
    name: id,
    command: "claude",
    working_folder: null,
    project_id: null,
    machine_id: "m",
    status: "working",
    created_at: 0,
    last_line: null,
    ...extra,
  };
}

function team(id: string, lead: string, members: string[]): HierarchyTreeTeam {
  return {
    id,
    name: id,
    project_id: null,
    created_at: 0,
    lead: { id: lead, role: "lead" },
    members: members.map((member) => ({ id: member, role: "member" })),
  };
}

function idsOf(prefix: string, count: number): string[] {
  return Array.from({ length: count }, (_, index) => `${prefix}${index}`);
}

/** A CEO, one team of a lead and `memberCount` members, and `temps` temps of the CEO. */
function office(memberCount: number, temps = 0): Building {
  const members = idsOf("m", memberCount);
  const tempIds = idsOf("t", temps);
  return buildBuilding({
    agents: [
      agent("ceo"),
      agent("lead"),
      ...members.map((id) => agent(id)),
      ...tempIds.map((id) =>
        agent(id, { temp: { objective: "job", creator: "ceo" } }),
      ),
    ],
    tree: {
      ceo: { id: "ceo", role: "ceo" },
      teams: [team("team", "lead", members)],
      unassigned: [],
    },
    projects: [],
    projectChoice: null,
    search: "",
    needsYou: [],
  });
}

function layoutOf(
  building: Building,
  width = WIDE,
  floorAreaHeight = SHORT_AREA,
  hasProps = true,
): IsometricLayout {
  return isometricLayout({ building, width, floorAreaHeight, hasProps });
}

/** The corners of a part; a slope has none at the top of its front. */
function cornersOfBox(box: Omit<SceneBox, "tone">): WorldPoint[] {
  const { center, size, isSlope } = box;
  return boxCorners(center, size).filter(
    ({ y, z }) => !isSlope || y < center.y || z < center.z,
  );
}

function holds(outer: ScreenBox, inner: ScreenBox): boolean {
  const slack = 1e-6;
  return (
    inner.left >= outer.left - slack &&
    inner.top >= outer.top - slack &&
    inner.left + inner.width <= outer.left + outer.width + slack &&
    inner.top + inner.height <= outer.top + outer.height + slack
  );
}

function centerX(box: ScreenBox): number {
  return box.left + box.width / 2;
}

function floorOf(layout: IsometricLayout, floorId: string): IsometricFloor {
  return layout.floors.find(({ floor }) => floor.id === floorId)!;
}

describe("isometricLayout (0051/D4)", () => {
  test("the floors keep the building's order, from the top, without overlap", () => {
    const layout = layoutOf(office(3));
    expect(layout.floors.map(({ floor }) => floor.kind)).toEqual([
      "ceo",
      "team",
    ]);
    const [ceo, teamFloor] = layout.floors;
    expect(ceo.top).toBe(0);
    expect(teamFloor.top).toBeGreaterThan(ceo.top + ceo.height);
    expect(layout.projectFrames).toEqual([]);
    expect(layout.height).toBeCloseTo(teamFloor.top + teamFloor.height);
  });

  test("the keys follow the rows from the back: the lead first, then the members beside its room", () => {
    const layout = layoutOf(office(10));
    const teamRows = layout.rows[1];
    expect(teamRows[0][0]).toBe("lead");
    expect(teamRows[0].length).toBeGreaterThan(1);
    expect(teamRows.flat()).toEqual(["lead", ...idsOf("m", 10)]);
    expect(teamRows.length).toBeGreaterThan(1);
  });

  test("on a wide floor the lead room takes only the back left corner, and members sit beside it and in front of it", () => {
    const layout = layoutOf(office(10));
    const team = layout.desks.filter(({ floorId }) => floorId === "team");
    const lead = team.find(({ desk }) => desk.agentId === "lead")!;
    const members = team.filter(({ desk }) => desk.agentId !== "lead");
    expect(lead.row).toBe(0);
    expect(members[0].row).toBe(0);
    expect(centerX(members[0].artBox)).toBeGreaterThan(centerX(lead.artBox));
    const inFront = members.find(({ row }) => row === 1)!;
    expect(centerX(inFront.artBox)).toBeLessThan(centerX(members[0].artBox));
  });

  test("on a floor one column wide the lead room keeps its corner and the members sit in front of it", () => {
    const layout = layoutOf(office(10), NARROW);
    expect(layout.rows[1][0]).toEqual(["lead"]);
    const team = layout.desks.filter(({ floorId }) => floorId === "team");
    const lead = team.find(({ desk }) => desk.agentId === "lead")!;
    const members = team.filter(({ desk }) => desk.agentId !== "lead");
    expect(lead.row).toBe(0);
    expect(members.every(({ row }) => row >= 1)).toBe(true);
  });

  test("an office of 1000 agents has a layout", () => {
    const LARGE_OFFICE_MEMBERS = 1000;
    const layout = layoutOf(office(LARGE_OFFICE_MEMBERS));
    expect(layout.desks.length).toBeGreaterThan(LARGE_OFFICE_MEMBERS);
  });

  test("rows further back stand higher on screen", () => {
    const layout = layoutOf(office(10), NARROW);
    const members = layout.desks.filter(({ floorId }) => floorId === "team");
    let comparedPairs = 0;
    for (const [index, desk] of members.entries()) {
      const next = members[index + 1];
      if (next === undefined || next.row === desk.row) continue;
      expect(next.row).toBe(desk.row + 1);
      expect(next.artBox.top).toBeGreaterThan(desk.artBox.top);
      comparedPairs += 1;
    }
    expect(comparedPairs).toBeGreaterThan(0);
  });

  test("at 360 CSS px nothing reaches past the width, plates included", () => {
    const layout = layoutOf(office(12, 4), NARROW);
    for (const floor of layout.floors) {
      expect(floor.left).toBeGreaterThanOrEqual(0);
      expect(floor.left + floor.width).toBeLessThanOrEqual(NARROW);
    }
    for (const { artBox } of layout.desks) {
      expect(centerX(artBox) - WIDEST_PLATE / 2).toBeGreaterThanOrEqual(0);
      expect(centerX(artBox) + WIDEST_PLATE / 2).toBeLessThanOrEqual(NARROW);
    }
  });

  test("desks in one row do not share their plate's width", () => {
    const layout = layoutOf(office(12));
    const members = layout.desks.filter(
      ({ floorId, desk }) => floorId === "team" && desk.tag === null,
    );
    let comparedPairs = 0;
    for (const [index, desk] of members.entries()) {
      const next = members[index + 1];
      if (next === undefined || next.row !== desk.row) continue;
      expect(
        centerX(next.artBox) - centerX(desk.artBox),
      ).toBeGreaterThanOrEqual(WIDEST_PLATE);
      comparedPairs += 1;
    }
    expect(comparedPairs).toBeGreaterThan(0);
  });

  test("the CEO floor is pinned in a tall area while it has no temps", () => {
    const pinned = layoutOf(office(3), WIDE, TALL_AREA);
    expect(pinned.floors[0].isPinned).toBe(true);
    expect(pinned.pinnedHeight).toBe(pinned.floors[0].height);

    expect(layoutOf(office(3), WIDE, SHORT_AREA).pinnedHeight).toBe(0);
    expect(layoutOf(office(3, 1), WIDE, TALL_AREA).pinnedHeight).toBe(0);
  });

  test("a desk's box holds its drawn desk and its character at the highest pose", () => {
    const layout = layoutOf(office(5));
    const drawnDesks = layout.boxes.filter(({ tone }) => tone === "desk");
    for (const { home, artBox, floorId } of layout.desks) {
      const { view } = floorOf(layout, floorId);
      const ownDesk = drawnDesks.find(
        ({ center }) =>
          center.x === home.x && Math.abs(center.z - home.z) < 100,
      );
      expect(ownDesk).toBeDefined();
      expect(holds(artBox, screenBoundsOf(view, cornersOfBox(ownDesk!)))).toBe(
        true,
      );
      expect(
        holds(artBox, screenBoundsOf(view, cornersOfBox(characterBoxAt(home)))),
      ).toBe(true);
      const seat = projectInFloor(view, home);
      expect(
        holds(artBox, { left: seat.x, top: seat.y, width: 0, height: 0 }),
      ).toBe(true);
    }
  });
});

describe("the perspective of a floor (0051/A2, as changed)", () => {
  const SLACK = 1e-6;

  interface FloorPart {
    corners: WorldPoint[];
    floor: IsometricFloor;
  }

  /** Every drawn part of a layout, with the floor whose perspective draws it. */
  function partsOf(layout: IsometricLayout): FloorPart[] {
    const views = layout.floors.map(({ view }) => view);
    const parts = [
      ...layout.boxes,
      ...layout.desks.map(({ home }) => characterBoxAt(home)),
    ];
    return parts.map((part) => {
      const view = floorViewAt(views, part.center.y);
      const floor = layout.floors.find((each) => each.view === view);
      expect(floor).toBeDefined();
      return { corners: cornersOfBox(part), floor: floor! };
    });
  }

  /** The desks of the team floor in the column at `x`, from the back. */
  function columnAt(layout: IsometricLayout, x: number): IsometricDesk[] {
    return layout.desks.filter(
      ({ floorId, home }) => floorId === "team" && home.x === x,
    );
  }

  /** Where the line through `a` and `b` meets the line through `c` and `d`. */
  function meetingPoint(
    [a, b]: ScreenPoint[],
    [c, d]: ScreenPoint[],
  ): ScreenPoint {
    const denominator = (a.x - b.x) * (c.y - d.y) - (a.y - b.y) * (c.x - d.x);
    const first = a.x * b.y - a.y * b.x;
    const second = c.x * d.y - c.y * d.x;
    return {
      x: (first * (c.x - d.x) - (a.x - b.x) * second) / denominator,
      y: (first * (c.y - d.y) - (a.y - b.y) * second) / denominator,
    };
  }

  test("every part shrinks, a desk and its character no more than the back wall's foot", () => {
    const layout = layoutOf(office(12, 4));
    for (const { corners, floor } of partsOf(layout)) {
      for (const corner of corners) {
        expect(shrinkIn(floor.view, corner)).toBeLessThanOrEqual(1 + SLACK);
      }
    }
    for (const { home, floorId } of layout.desks) {
      const { view } = floorOf(layout, floorId);
      for (const corner of cornersOfBox(characterBoxAt(home))) {
        expect(shrinkIn(view, corner)).toBeGreaterThanOrEqual(BACK_WALL_SHRINK);
      }
    }
  });

  test("a floor's drawing stays inside the room's width and does not reach the floor above", () => {
    for (const width of [NARROW, WIDE]) {
      const layout = layoutOf(office(12, 4), width);
      for (const { corners, floor } of partsOf(layout)) {
        const index = layout.floors.indexOf(floor);
        const above = layout.floors[index - 1];
        for (const corner of corners) {
          const shown = projectInFloor(floor.view, corner);
          expect(shown.x).toBeGreaterThanOrEqual(floor.left - SLACK);
          expect(shown.x).toBeLessThanOrEqual(floor.left + floor.width + SLACK);
          expect(shown.y).toBeLessThanOrEqual(floor.top + floor.height);
          if (above !== undefined) {
            expect(shown.y).toBeGreaterThan(above.top + above.height);
          }
        }
      }
    }
  });

  test("the top of the back wall stays where its floor starts on screen", () => {
    const layout = layoutOf(office(12));
    const views = layout.floors.map(({ view }) => view);
    for (const floor of layout.floors) {
      const backWall = layout.boxes.find(
        ({ tone, center }) =>
          tone === "wall" && floorViewAt(views, center.y) === floor.view,
      )!;
      const wallTop = {
        x: floor.left,
        y: backWall.center.y + backWall.size.y / 2,
        z: 0,
      };
      expect(projectInFloor(floor.view, wallTop).y).toBeCloseTo(floor.top);
    }
  });

  test("the desk columns run toward one point above the middle of the back wall", () => {
    const layout = layoutOf(office(12));
    const teamFloor = floorOf(layout, "team");
    const members = layout.desks.filter(
      ({ floorId, desk }) => floorId === "team" && desk.tag === null,
    );
    const [first, last] = [members[0], members.at(-1)!].map(({ home }) =>
      columnAt(layout, home.x).map(({ home: seat }) =>
        projectInFloor(teamFloor.view, seat),
      ),
    );
    expect(first.length).toBeGreaterThan(1);
    expect(last.length).toBeGreaterThan(1);
    const meeting = meetingPoint(first, last);
    expect(meeting.x).toBeCloseTo(project(teamFloor.view.aim).x);
    expect(meeting.y).toBeLessThan(teamFloor.top);
  });

  test("a desk's plate stays above the desk in front, at any width", () => {
    /** Below a desk's art in the overlay: a 2 px gap, the 34 px plate, and the 4 px padding of the desk. */
    const PLATE_BELOW_ART = 40;
    /** The overlay of a desk starts this far above its art. */
    const DESK_PADDING = 4;
    for (const width of [NARROW, WIDE]) {
      const layout = layoutOf(office(12), width);
      let comparedPairs = 0;
      for (const desk of layout.desks) {
        const front = columnAt(layout, desk.home.x).find(
          ({ row }) => row === desk.row + 1,
        );
        if (front === undefined) continue;
        const plateBottom =
          desk.artBox.top + desk.artBox.height + PLATE_BELOW_ART;
        expect(plateBottom).toBeLessThanOrEqual(
          front.artBox.top - DESK_PADDING,
        );
        comparedPairs += 1;
      }
      expect(comparedPairs).toBeGreaterThan(0);
    }
  });

  test("a desk further back shows smaller", () => {
    const layout = layoutOf(office(12));
    const column = columnAt(layout, layout.desks.at(-1)!.home.x);
    const [back, front] = [column[0], column.at(-1)!];
    expect(back.row).toBeLessThan(front.row);
    expect(back.artBox.width).toBeLessThan(front.artBox.width);
  });
});

describe("the desks of the scene (0051/D16)", () => {
  /** No part of a laptop is wider than the laptop, and every part stands on the desk top. */
  const LAPTOP_WIDTH = 30;
  const LAPTOP_TONES = ["chair", "laptop", "screen-lit"];

  function topOf({ center, size }: SceneBox): number {
    return center.y + size.y / 2;
  }

  function laptopOf(status: string): SceneBox[] {
    const building = buildBuilding({
      agents: [agent("ceo", { status })],
      tree: { ceo: { id: "ceo", role: "ceo" }, teams: [], unassigned: [] },
      projects: [],
      projectChoice: null,
      search: "",
      needsYou: [],
    });
    // Props hidden: the marks of the room props are laptop-toned too.
    const { boxes } = layoutOf(building, WIDE, SHORT_AREA, false);
    const deskTop = Math.max(
      ...boxes.filter(({ tone }) => tone === "desk").map(topOf),
    );
    return boxes.filter(
      (part) =>
        LAPTOP_TONES.includes(part.tone) &&
        part.size.x <= LAPTOP_WIDTH &&
        part.center.y - part.size.y / 2 >= deskTop - 1e-9,
    );
  }

  const tonesOf = (parts: SceneBox[]) => parts.map(({ tone }) => tone);

  test("a working agent's laptop is open and glows; a waiting one's is open and dark", () => {
    const working = tonesOf(laptopOf("working"));
    const waiting = tonesOf(laptopOf("waiting_for_input"));
    expect(working.filter((tone) => tone === "laptop")).toHaveLength(1);
    expect(working.filter((tone) => tone === "screen-lit")).toHaveLength(2);
    expect(waiting).toEqual(working.filter((tone) => tone !== "screen-lit"));
  });

  test("an exited agent's laptop is closed: its lid lies flat, lower than an open lid, and hides the keys", () => {
    const closed = laptopOf("exited");
    const open = laptopOf("waiting_for_input");
    expect(tonesOf(closed)).toEqual(["chair", "chair"]);
    expect(Math.max(...closed.map(topOf))).toBeLessThan(
      Math.max(...open.map(topOf)),
    );
  });
});

describe("the laptop on a desk (0089)", () => {
  const DESK_BOX = {
    center: { x: 100, y: 12, z: 80 },
    size: { x: 84, y: 24, z: 40 },
  };
  const DESK_TOP = DESK_BOX.center.y + DESK_BOX.size.y / 2;
  /** The top of the open lid of the laptop before this change, which never hid a face. */
  const EARLIER_LID_TOP = DESK_TOP + 12;
  const span = ({ center, size }: SceneBox) => ({
    back: center.z - size.z / 2,
    front: center.z + size.z / 2,
    bottom: center.y - size.y / 2,
    top: center.y + size.y / 2,
  });

  function partsOf(laptop: "lit" | "dim") {
    const parts = deskFurniture(DESK_BOX, laptop).filter(
      ({ tone }) => tone !== "desk",
    );
    const [base, keyboard, ...rest] = parts;
    const lid = rest.filter(({ tone }) => tone === "chair");
    const glow = rest.filter(({ tone }) => tone === "screen-lit");
    return { base, lid, keyboard, glow };
  }

  test("the keyboard lies on the base, and the lid rises from the front of the base, toward the viewer", () => {
    const { base, lid, keyboard } = partsOf("dim");
    expect(base.tone).toBe("chair");
    expect(keyboard.tone).toBe("laptop");
    expect(span(keyboard).bottom).toBeCloseTo(span(base).top, 9);
    expect(lid.length).toBeGreaterThan(1);
    expect(span(lid[0]).bottom).toBeCloseTo(span(base).top, 9);
    expect(span(lid[0]).front).toBeGreaterThan(span(base).front);
    expect(span(lid[0]).back).toBeLessThan(span(base).front);
  });

  test("the lid leans toward the viewer as it rises, so its screen faces the character", () => {
    const { lid } = partsOf("dim");
    lid.slice(1).forEach((step, index) => {
      expect(span(step).bottom).toBeCloseTo(span(lid[index]).top, 6);
      expect(span(step).front).toBeGreaterThan(span(lid[index]).front);
    });
  });

  test("the open lid stays lower than the lid that never hid a face", () => {
    const { lid, glow } = partsOf("lit");
    for (const part of [...lid, ...glow]) {
      expect(span(part).top).toBeLessThanOrEqual(EARLIER_LID_TOP);
    }
  });

  test("a working laptop glows on the back of its lid and over its top edge, where the viewer sees it", () => {
    const { lid, glow } = partsOf("lit");
    const lidTop = Math.max(...lid.map((step) => span(step).top));
    const [logo, edge] = glow;
    const isOnLidBack = lid.some(
      (step) => Math.abs(span(logo).back - span(step).front) < 1e-9,
    );
    expect(isOnLidBack).toBe(true);
    expect(span(edge).bottom).toBeCloseTo(lidTop, 9);
    expect(partsOf("dim").glow).toEqual([]);
  });

  test("the laptop keeps the width and the depth that desk props stand beside", () => {
    const parts = deskFurniture(DESK_BOX, "lit").filter(
      ({ tone }) => tone !== "desk",
    );
    const left = Math.min(...parts.map((p) => p.center.x - p.size.x / 2));
    const right = Math.max(...parts.map((p) => p.center.x + p.size.x / 2));
    expect(right - left).toBe(30);
    for (const part of parts) {
      expect(span(part).front).toBeLessThanOrEqual(
        DESK_BOX.center.z + DESK_BOX.size.z / 2,
      );
    }
  });
});

describe("the solid scene (0051/FR-008, D18)", () => {
  const DESK_BOX = {
    center: { x: 100, y: 12, z: 80 },
    size: { x: 84, y: 24, z: 40 },
  };

  function isInside(inner: SceneBox, outer: Omit<SceneBox, "tone">): boolean {
    return (["x", "y", "z"] as const).every(
      (axis) =>
        inner.center[axis] - inner.size[axis] / 2 >=
          outer.center[axis] - outer.size[axis] / 2 &&
        inner.center[axis] + inner.size[axis] / 2 <=
          outer.center[axis] + outer.size[axis] / 2,
    );
  }

  test("glass is drawn see-through, a pane shows the sky, and every other part solid", () => {
    const { boxes } = sceneContentOf(layoutOf(office(6)));
    const shapeOfTone = (tone: string) => {
      if (tone === "glass") return "see-through";
      return tone === "pane" ? "sky" : "solid";
    };
    for (const box of boxes) {
      expect(boxShapeOf(box)).toBe(
        box.isSlope ? "slope" : shapeOfTone(box.tone),
      );
    }
  });

  test("a floor of 30 desks needs the same meshes as a floor of 1", () => {
    const meshesOf = (memberCount: number) => {
      const groups = meshGroupsOf(
        sceneContentOf(layoutOf(office(memberCount), WIDE, SHORT_AREA, false)),
      );
      return [...groups.boxes.keys(), ...groups.props.keys()].sort();
    };
    expect(meshesOf(30)).toEqual(meshesOf(1));
  });

  test("a desk's top and panels fill its box; its laptop stands on the top", () => {
    const parts = deskFurniture(DESK_BOX, "lit");
    const deskParts = parts.filter(({ tone }) => tone === "desk");
    expect(deskParts.length).toBeGreaterThan(1);
    for (const part of deskParts) expect(isInside(part, DESK_BOX)).toBe(true);
    const deskTop = DESK_BOX.center.y + DESK_BOX.size.y / 2;
    for (const part of parts.filter(({ tone }) => tone !== "desk")) {
      expect(part.center.y - part.size.y / 2).toBeGreaterThanOrEqual(deskTop);
    }
  });

  test("an empty desk has no laptop", () => {
    expect(
      deskFurniture(DESK_BOX, null).every(({ tone }) => tone === "desk"),
    ).toBe(true);
  });

  test("a chair stands on the floor behind the front of its seat", () => {
    const seat = { x: 100, y: 0, z: 50 };
    for (const part of chairAt(seat)) {
      expect(part.center.z + part.size.z / 2).toBeLessThanOrEqual(seat.z);
      expect(part.center.y - part.size.y / 2).toBeGreaterThanOrEqual(seat.y);
    }
  });

  test("every prop shape has a normal for each vertex, so the light shades it", () => {
    for (const kind of ["plant", "hill"] as const) {
      const geometry = propGeometry(kind);
      const count = geometry.getAttribute("position").count;
      expect(count).toBeGreaterThan(0);
      expect(geometry.getAttribute("normal").count).toBe(count);
      geometry.dispose();
    }
  });
});

describe("the floor of the scene (0051/D16)", () => {
  function spanOf(
    { center, size }: SceneBox,
    axis: "x" | "y" | "z",
  ): [number, number] {
    return [center[axis] - size[axis] / 2, center[axis] + size[axis] / 2];
  }

  /** Boxes that only touch share no space; this absorbs the rounding of their spans. */
  const TOUCH_SLACK = 1e-6;

  function overlaps([lowA, highA]: number[], [lowB, highB]: number[]) {
    return Math.min(highA, highB) - Math.max(lowA, lowB) > TOUCH_SLACK;
  }

  /** Team sizes 1 to 14 at widths from one desk column to many. */
  const TEAM_SIZES = Array.from({ length: 14 }, (_, index) => index + 1);
  const FLOOR_WIDTHS = [NARROW, 480, 700, WIDE, 1600];

  function teamFloorCases(): IsometricLayout[] {
    return FLOOR_WIDTHS.flatMap((width) =>
      TEAM_SIZES.map((teamSize) => layoutOf(office(teamSize - 1), width)),
    );
  }

  /** The parts of the team floor in `layout`: those below every carpet of the floors above. */
  function teamFloorBoxes(layout: IsometricLayout): SceneBox[] {
    const { carpet } = lowestFloorOf(layout.boxes);
    const upperFloorY = Math.min(
      ...layout.boxes
        .filter(
          ({ tone, center }) => tone === "carpet" && center.y > carpet.center.y,
        )
        .map(({ center }) => center.y),
    );
    return layout.boxes.filter(({ center }) => center.y < upperFloorY);
  }

  /** The sill of the lead room's own window: the one between the room's walls. */
  function roomSillsOf(layout: IsometricLayout): SceneBox[] {
    const [roomLeft, roomRight] = spanOf(
      lowestFloorOf(layout.boxes).carpet,
      "x",
    );
    return teamFloorBoxes(layout).filter((sill) => {
      if (sill.tone !== "sill") return false;
      const [sillLeft, sillRight] = spanOf(sill, "x");
      return sillLeft > roomLeft && sillRight < roomRight;
    });
  }

  /** The boxes of the lowest floor in `boxes`, the team floor of `office`. */
  function lowestFloorOf(boxes: SceneBox[]): {
    slab: SceneBox;
    carpet: SceneBox;
  } {
    const lowest = (tone: SceneTone) =>
      boxes
        .filter((box) => box.tone === tone)
        .reduce((low, box) => (box.center.y < low.center.y ? box : low));
    return { slab: lowest("floor"), carpet: lowest("carpet") };
  }

  test("the lead room has one footprint on every team floor, inside the floor, whatever its width and team size", () => {
    const footprints = new Set<string>();
    for (const { boxes } of teamFloorCases()) {
      const { slab, carpet } = lowestFloorOf(boxes);
      const [slabLeft] = spanOf(slab, "x");
      const [carpetLeft, carpetRight] = spanOf(carpet, "x");
      const [carpetBack, carpetFront] = spanOf(carpet, "z");
      footprints.add(
        [
          carpetLeft - slabLeft,
          carpetRight - carpetLeft,
          carpetBack,
          carpetFront,
        ]
          .map((value) => value.toFixed(6))
          .join(),
      );
      const [, slabFront] = spanOf(slab, "z");
      const glassFronts = boxes
        .filter(({ tone }) => tone === "glass")
        .map((glass) => spanOf(glass, "z")[1]);
      expect(glassFronts.length).toBeGreaterThan(0);
      expect(Math.max(...glassFronts)).toBeLessThan(slabFront);
    }
    expect(footprints.size).toBe(1);
    const [left, width] = [...footprints][0].split(",").map(Number);
    expect(width).toBeGreaterThanOrEqual(
      ISOMETRIC_COLUMN_WIDTH / BACK_WALL_SHRINK,
    );
    expect(left).toBeGreaterThan(0);
  });

  test("no window, sill, or shelf on the back wall crosses a wall of the lead room", () => {
    const wallPieces = new Set<SceneTone>([
      "pane",
      "sill",
      "book-red",
      "book-blue",
      "book-gold",
      "book-green",
      "book-plum",
    ]);
    for (const { boxes } of teamFloorCases()) {
      const glass = boxes.filter(({ tone }) => tone === "glass");
      const pieces = boxes.filter(({ tone }) => wallPieces.has(tone));
      expect(pieces.length).toBeGreaterThan(0);
      for (const piece of pieces) {
        for (const pane of glass) {
          const isCrossing = (["x", "y", "z"] as const).every((axis) =>
            overlaps(spanOf(piece, axis), spanOf(pane, axis)),
          );
          expect(isCrossing).toBe(false);
        }
      }
    }
  });

  test("the lead room has exactly one window of its own, right behind the lead, as far from both of its walls", () => {
    for (const layout of teamFloorCases()) {
      const sills = roomSillsOf(layout);
      expect(sills).toHaveLength(1);
      const [sill] = sills;
      const lead = layout.desks.find(({ desk }) => desk.agentId === "lead")!;
      expect(sill.center.x).toBeCloseTo(lead.home.x, 6);

      const { view } = floorOf(layout, "team");
      const onBackWall = (x: number) =>
        projectInFloor(view, { x, y: sill.center.y, z: 0 }).x;
      const [roomLeft] = spanOf(lowestFloorOf(layout.boxes).carpet, "x");
      const sideGlass = layout.boxes.find(
        ({ tone, size }) => tone === "glass" && size.z > size.x,
      )!;
      const [glassInside] = spanOf(sideGlass, "x");
      const [sillLeft, sillRight] = spanOf(sill, "x");
      const leftMargin = onBackWall(sillLeft) - onBackWall(roomLeft);
      const rightMargin = onBackWall(glassInside) - onBackWall(sillRight);
      expect(Math.abs(leftMargin - rightMargin)).toBeLessThan(1);
    }
  });

  test("the sign of a team floor covers no window and no board of the floor, and stands inside the floor's width", () => {
    for (const layout of teamFloorCases()) {
      const floor = floorOf(layout, "team");
      const { sign } = floor;
      expect(sign.isCentered).toBe(true);
      const signBox = {
        left: sign.x - sign.maxWidth / 2,
        top: floor.top + sign.top,
        width: sign.maxWidth,
        height: sign.height,
      };
      const boards = floor.wallBoard?.box ?? null;
      const wallPieces = [
        ...teamFloorBoxes(layout).filter(({ tone }) => tone === "pane"),
        ...(boards === null ? [] : [boards]),
      ].map((piece) =>
        screenBoundsOf(floor.view, boxCorners(piece.center, piece.size)),
      );
      expect(wallPieces.length).toBeGreaterThan(0);
      for (const piece of wallPieces) {
        expect(screenBoxesOverlap(signBox, piece)).toBe(false);
      }
      expect(sign.x - sign.maxWidth / 2).toBeGreaterThanOrEqual(floor.left);
      expect(sign.x + sign.maxWidth / 2).toBeLessThanOrEqual(
        floor.left + floor.width,
      );
    }
  });

  test("the CEO floor keeps its sign at the top left of the back wall", () => {
    const { sign, left } = floorOf(layoutOf(office(3)), "ceo");
    expect(sign.isCentered).toBe(false);
    expect(sign.top).toBeGreaterThan(0);
    expect(sign.x).toBeGreaterThan(left);
  });

  test("the rug never lies on the lead office's carpet, beside or in front", () => {
    for (const width of [NARROW, WIDE]) {
      const { boxes } = layoutOf(office(6), width);
      const rugs = boxes.filter(({ tone }) => tone === "rug");
      const carpets = boxes.filter(({ tone }) => tone === "carpet");
      expect(rugs.length).toBeGreaterThan(0);
      for (const rug of rugs) {
        for (const carpet of carpets) {
          const isSameFloor = rug.center.y === carpet.center.y;
          const isShared =
            overlaps(spanOf(rug, "x"), spanOf(carpet, "x")) &&
            overlaps(spanOf(rug, "z"), spanOf(carpet, "z"));
          expect(isSameFloor && isShared).toBe(false);
        }
      }
    }
  });
});

describe("viewMatrix (0051/D4)", () => {
  const view = { top: 300, width: 800, height: 500 };
  const depth = { near: 400, far: -900 };

  function clip(point: WorldPoint) {
    const rows = viewMatrix(view, depth);
    const [x, y, z] = rows.map(
      (row) => row[0] * point.x + row[1] * point.y + row[2] * point.z + row[3],
    );
    return { x, y, z };
  }

  test("the canvas puts a point where project puts it, less the scroll", () => {
    for (const point of [
      { x: 0, y: -400, z: 0 },
      { x: 640, y: -500, z: 250 },
      { x: 120, y: -700, z: 600 },
    ]) {
      const onScreen = project(point);
      const { x, y } = clip(point);
      expect(((x + 1) / 2) * view.width).toBeCloseTo(onScreen.x);
      expect(view.top + ((1 - y) / 2) * view.height).toBeCloseTo(onScreen.y);
    }
  });

  test("a nearer point wins the depth test", () => {
    const back = clip({ x: 100, y: -600, z: 10 });
    const front = clip({ x: 100, y: -600, z: 200 });
    expect(front.z).toBeLessThan(back.z);
    expect(front.z).toBeGreaterThanOrEqual(-1);
    expect(back.z).toBeLessThanOrEqual(1);
  });

  test("the whole building lies inside the depth range", () => {
    const layout = layoutOf(office(10));
    const rows = viewMatrix(view, layout.depth);
    for (const box of layout.boxes) {
      for (const corner of cornersOfBox(box)) {
        const z = rows[2][1] * corner.y + rows[2][2] * corner.z + rows[2][3];
        expect(Math.abs(z)).toBeLessThanOrEqual(1);
      }
    }
  });
});

describe("sceneContentKey (0051/FR-007)", () => {
  function keyOf(building: Building): string {
    return sceneContentKey(sceneContentOf(layoutOf(building)));
  }

  function withStatus(building: Building, agentId: string, status: string) {
    const floors = building.floors.map((floor) => ({
      ...floor,
      others: floor.others.map((desk) =>
        desk.agentId === agentId
          ? { ...desk, agent: { ...desk.agent, status } }
          : desk,
      ),
    }));
    return { ...building, floors };
  }

  test("a building built again the same way keeps the key", () => {
    expect(keyOf(office(6))).toBe(keyOf(office(6)));
  });

  test("a sign that only the plate shows keeps the key", () => {
    const building = office(6);
    const signed = {
      ...building,
      floors: building.floors.map((floor) => ({
        ...floor,
        others: floor.others.map((desk) => ({ ...desk, hasNeedsYou: true })),
      })),
    };
    expect(keyOf(signed)).toBe(keyOf(building));
  });

  test("a status, an agent, or the width changes the key", () => {
    const building = office(6);
    expect(keyOf(withStatus(building, "m2", "stopped"))).not.toBe(
      keyOf(building),
    );
    expect(keyOf(office(7))).not.toBe(keyOf(building));
    expect(
      sceneContentKey(sceneContentOf(layoutOf(building, NARROW))),
    ).not.toBe(keyOf(building));
  });
});

describe("the reserved places of a floor (0064/D3, FR-005)", () => {
  const DESK_PLACE_KINDS: ReservedPlaceKind[] = [
    "plate",
    "needs-you-sign",
    "selected-mark",
    "focus-mark",
    "sleep-sign",
    "mascot",
  ];
  /** Measured from the real overlay (0064/research.md R1), in CSS px. */
  const PLATE_WIDTHS = [91, 100, 132];
  const BUTTON_WIDTHS = [96, 110, 140];
  const PLATE_HEIGHT = 34;
  const ART_PLATE_GAP = 2;
  const RING_OUTSET = 4;
  const NEEDS_YOU_SIGN_SIZE = 20;
  const NEEDS_YOU_SIGN_OUTSET = 12;
  const SELECTED_MARK_SIZE = 12;
  const SELECTED_MARK_LEFT_INSET = 9;
  const SELECTED_MARK_TOP_INSET = 3;
  const BUTTON_PADDING = 4;
  const FOCUS_OFFSET = 2;
  const FOCUS_WIDTH = 2;
  const NOTE_INSET = 12;
  const LONGEST_NOTE = { width: 318.41, height: 20.13 };
  const MASCOT_KINDS: readonly ArtKind[] = [
    ...CHARACTER_KINDS,
    PLACEHOLDER_KIND,
  ];
  const WIDTHS = [NARROW, 520, WIDE];

  function officeWithLooseAgent(): Building {
    return buildBuilding({
      agents: [agent("ceo"), agent("lead"), agent("m0"), agent("loose")],
      tree: {
        ceo: { id: "ceo", role: "ceo" },
        teams: [team("team", "lead", ["m0"])],
        unassigned: [],
      },
      projects: [],
      projectChoice: null,
      search: "",
      needsYou: [],
    });
  }

  function placesOf(
    floor: IsometricFloor,
    kind: ReservedPlaceKind,
    agentId: string | null = null,
  ): ReservedPlace[] {
    return floor.reservedPlaces.filter(
      (place) =>
        place.kind === kind && (agentId === null || place.agentId === agentId),
    );
  }

  function isHeldByOne(places: ReservedPlace[], inner: ScreenBox): boolean {
    return places.some(({ box }) => holds(box, inner));
  }

  function plateAt(desk: IsometricDesk, width: number): ScreenBox {
    const { artBox } = desk;
    return {
      left: centerX(artBox) - width / 2,
      top: artBox.top + artBox.height + ART_PLATE_GAP,
      width,
      height: PLATE_HEIGHT,
    };
  }

  function grown(box: ScreenBox, outset: number): ScreenBox {
    return {
      left: box.left - outset,
      top: box.top - outset,
      width: box.width + 2 * outset,
      height: box.height + 2 * outset,
    };
  }

  /** The four bands of a mark of `FOCUS_WIDTH` around `button`, set off by `FOCUS_OFFSET`. */
  function focusBandsAround(button: ScreenBox): ScreenBox[] {
    const outer = grown(button, FOCUS_OFFSET + FOCUS_WIDTH);
    return [
      { ...outer, height: FOCUS_WIDTH },
      {
        ...outer,
        top: outer.top + outer.height - FOCUS_WIDTH,
        height: FOCUS_WIDTH,
      },
      { ...outer, width: FOCUS_WIDTH },
      {
        ...outer,
        left: outer.left + outer.width - FOCUS_WIDTH,
        width: FOCUS_WIDTH,
      },
    ];
  }

  function withEveryState(building: Building): Building {
    return {
      ...building,
      floors: building.floors.map((floor) => ({
        ...floor,
        others: floor.others.map((desk) => ({
          ...desk,
          hasNeedsYou: true,
          agent: { ...desk.agent, status: "asleep" },
        })),
      })),
    };
  }

  test("every desk has each of its places", () => {
    for (const width of WIDTHS) {
      for (const floor of layoutOf(office(9, 2), width).floors) {
        for (const { desk } of floor.desks) {
          const kinds = floor.reservedPlaces
            .filter(({ agentId }) => agentId === desk.agentId)
            .map(({ kind }) => kind);
          expect(new Set(kinds)).toEqual(new Set(DESK_PLACE_KINDS));
        }
      }
    }
  });

  test("the places do not change with a status or a Needs you sign", () => {
    const building = office(6);
    const placesOfLayout = (source: Building) =>
      layoutOf(source).floors.map(({ reservedPlaces }) => reservedPlaces);
    expect(placesOfLayout(withEveryState(building))).toEqual(
      placesOfLayout(building),
    );
  });

  test("the plate place holds the plate at every width, and its Needs you ring", () => {
    for (const width of WIDTHS) {
      for (const floor of layoutOf(office(9), width).floors) {
        for (const desk of floor.desks) {
          const places = placesOf(floor, "plate", desk.desk.agentId);
          for (const plateWidth of PLATE_WIDTHS) {
            const plate = plateAt(desk, plateWidth);
            expect(isHeldByOne(places, plate)).toBe(true);
            expect(isHeldByOne(places, grown(plate, RING_OUTSET))).toBe(true);
          }
        }
      }
    }
  });

  test("the Needs you place holds the sign at the right end of the art", () => {
    for (const floor of layoutOf(office(9)).floors) {
      for (const { desk, artBox } of floor.desks) {
        const sign: ScreenBox = {
          left:
            artBox.left +
            artBox.width +
            NEEDS_YOU_SIGN_OUTSET -
            NEEDS_YOU_SIGN_SIZE,
          top: artBox.top,
          width: NEEDS_YOU_SIGN_SIZE,
          height: NEEDS_YOU_SIGN_SIZE,
        };
        expect(
          isHeldByOne(placesOf(floor, "needs-you-sign", desk.agentId), sign),
        ).toBe(true);
      }
    }
  });

  test("the selected place holds the mark in a plate of any width", () => {
    for (const floor of layoutOf(office(9)).floors) {
      for (const desk of floor.desks) {
        const places = placesOf(floor, "selected-mark", desk.desk.agentId);
        for (const plateWidth of PLATE_WIDTHS) {
          const plate = plateAt(desk, plateWidth);
          const mark: ScreenBox = {
            left: plate.left + SELECTED_MARK_LEFT_INSET,
            top: plate.top + SELECTED_MARK_TOP_INSET,
            width: SELECTED_MARK_SIZE,
            height: SELECTED_MARK_SIZE,
          };
          expect(isHeldByOne(places, mark)).toBe(true);
        }
      }
    }
  });

  test("the focus places hold the focus mark around a desk button of any width", () => {
    for (const floor of layoutOf(office(9)).floors) {
      for (const desk of floor.desks) {
        const places = placesOf(floor, "focus-mark", desk.desk.agentId);
        const { artBox } = desk;
        for (const buttonWidth of BUTTON_WIDTHS) {
          const button: ScreenBox = {
            left: centerX(artBox) - buttonWidth / 2,
            top: artBox.top - BUTTON_PADDING,
            width: buttonWidth,
            height:
              2 * BUTTON_PADDING + artBox.height + ART_PLATE_GAP + PLATE_HEIGHT,
          };
          for (const band of focusBandsAround(button)) {
            expect(isHeldByOne(places, band)).toBe(true);
          }
        }
      }
    }
  });

  test("the sleep sign place holds the sign at every height of the bob and the drift, on a desk that is not asleep too", () => {
    for (const floor of layoutOf(office(5)).floors) {
      for (const { desk, home } of floor.desks) {
        const places = placesOf(floor, "sleep-sign", desk.agentId);
        expect(places).toHaveLength(1);
        for (const lift of [0, BOB_LIFT_PX]) {
          for (const signLift of [0, DRIFT_LIFT_PX]) {
            const quad = sleepSignQuadAt(home, lift, signLift);
            const bounds = screenBoundsOf(floor.view, cornersOfBox(quad));
            expect(isHeldByOne(places, bounds)).toBe(true);
          }
        }
      }
    }
  });

  test("the mascot place holds the mascot of every kind, resting, at the top of its bob, and breathing in", () => {
    const floor = floorOf(layoutOf(office(2)), "team");
    for (const { desk, home } of floor.desks) {
      const places = placesOf(floor, "mascot", desk.agentId);
      expect(places).toHaveLength(1);
      for (const kind of MASCOT_KINDS) {
        const geometry = mascotGeometry(kind, false);
        const positions = geometry.getAttribute("position");
        for (const lift of [0, liftToWorld(BOB_LIFT_PX)]) {
          for (const scale of [1, BREATHE_SCALE]) {
            const points = Array.from(
              { length: positions.count },
              (_, index) => ({
                x: home.x + positions.getX(index) * scale,
                y: home.y + lift + positions.getY(index) * scale,
                z: home.z + positions.getZ(index) * scale,
              }),
            );
            const bounds = screenBoundsOf(floor.view, points);
            expect(isHeldByOne(places, bounds)).toBe(true);
          }
        }
        geometry.dispose();
      }
    }
  });

  test("the mascot place holds the character's box, which the pointer reaches", () => {
    const floor = floorOf(layoutOf(office(3)), "team");
    for (const { desk, home } of floor.desks) {
      const box = screenBoundsOf(
        floor.view,
        cornersOfBox(characterBoxAt(home)),
      );
      expect(isHeldByOne(placesOf(floor, "mascot", desk.agentId), box)).toBe(
        true,
      );
    }
  });

  test("the floor sign place is the sign at its longest name, centred over a lead room or at the left", () => {
    const layout = layoutOf(office(4));
    for (const floor of layout.floors) {
      const [place] = placesOf(floor, "floor-sign");
      const { sign } = floor;
      const left = sign.isCentered ? sign.x - sign.maxWidth / 2 : sign.x;
      expect(place.box.left).toBeCloseTo(left, 6);
      expect(place.box.top).toBeCloseTo(floor.top + sign.top, 6);
      expect(place.box.width).toBeCloseTo(sign.maxWidth, 6);
      expect(place.box.height).toBeCloseTo(sign.height, 6);
    }
    expect(floorOf(layout, "ceo").sign.isCentered).toBe(false);
    expect(floorOf(layout, "team").sign.isCentered).toBe(true);
  });

  test("a floor that can show a note keeps the place of its longest text", () => {
    for (const width of WIDTHS) {
      for (const floor of layoutOf(officeWithLooseAgent(), width).floors) {
        const places = placesOf(floor, "floor-note");
        if (floor.floor.kind === "no-team") {
          expect(places).toHaveLength(0);
          continue;
        }
        expect(places).toHaveLength(1);
        const longest: ScreenBox = {
          left: floor.backLeft + NOTE_INSET,
          top: floor.groundTop + NOTE_INSET,
          width: LONGEST_NOTE.width,
          height: LONGEST_NOTE.height,
        };
        expect(holds(places[0].box, longest)).toBe(true);
      }
    }
  });
});

describe("the placement cache of the room props (0064/D8)", () => {
  const SEED: OfficeSeed = {
    teams: [
      { id: "alpha", size: 8 },
      { id: "beta", size: 5 },
    ],
    hasCeo: true,
    looseAgents: 3,
  };
  /** Builds with a cold cache: the answer that no cache can have changed. */
  function uncachedLayoutOf(building: Building, width = WIDE) {
    resetFurnishingCache();
    return layoutOf(building, width);
  }

  function misses(): number {
    return furnishingCacheStats().misses;
  }

  function hits(): number {
    return furnishingCacheStats().hits;
  }

  function withStatus(building: Building, status: string): Building {
    return {
      ...building,
      floors: building.floors.map((floor) => ({
        ...floor,
        others: floor.others.map((desk, index) =>
          index === 0 ? { ...desk, agent: { ...desk.agent, status } } : desk,
        ),
      })),
    };
  }

  test("a second build with the same input reuses every floor and equals the first", () => {
    const building = officeOf(SEED);
    const first = uncachedLayoutOf(building);
    const floorCount = first.floors.length;
    expect(misses()).toBe(floorCount);
    const second = layoutOf(building);
    expect(misses()).toBe(floorCount);
    expect(hits()).toBe(floorCount);
    expect(second).toEqual(first);
  });

  const MOVE_SEEDS: OfficeSeed[] = [
    SEED,
    {
      teams: [
        { id: "gamma", size: 3 },
        { id: "delta", size: 14 },
        { id: "epsilon", size: 6 },
      ],
      hasCeo: true,
    },
    {
      teams: [
        { id: "zeta", size: 5 },
        { id: "eta", size: 2 },
      ],
      hasCeo: true,
      looseAgents: 1,
    },
  ];

  for (const [index, seed] of MOVE_SEEDS.entries()) {
    test(`a floor that only moves down keeps its props, shifted, equal to a build with no cache (office ${index + 1})`, () => {
      const small = officeOf(seed);
      const [, above, below] = layoutOf(small).floors;
      const grown = officeOf({
        ...seed,
        teams: seed.teams!.map((team) =>
          team.id === above.floor.id ? { ...team, size: 20 } : team,
        ),
      });
      const missesBefore = misses();
      const hitsBefore = hits();
      const moved = layoutOf(grown);
      expect(floorOf(moved, below.floor.id).top).toBeGreaterThan(below.top);
      // Only the grown floor is placed again; the others are hits at a new height.
      expect(misses() - missesBefore).toBe(1);
      expect(hits() - hitsBefore).toBe(moved.floors.length - 1);
      expect(moved).toEqual(uncachedLayoutOf(grown));
    });
  }

  test("a different width across a column step is placed again and equals a build with no cache", () => {
    const building = officeOf(SEED);
    const COLUMN_STEP = [599, 600];
    layoutOf(building, COLUMN_STEP[0]);
    const missesBefore = misses();
    const stepped = layoutOf(building, COLUMN_STEP[1]);
    expect(misses()).toBeGreaterThan(missesBefore);
    expect(stepped).toEqual(uncachedLayoutOf(building, COLUMN_STEP[1]));
  });

  test("another desk count or another floor id is placed again and equals a build with no cache", () => {
    layoutOf(officeOf(SEED));
    for (const changed of [
      {
        ...SEED,
        teams: [{ id: "alpha", size: 9 }, ...SEED.teams!.slice(1)],
      },
      {
        ...SEED,
        teams: [{ id: "gamma", size: 8 }, ...SEED.teams!.slice(1)],
      },
    ]) {
      const missesBefore = misses();
      const building = officeOf(changed);
      const cached = layoutOf(building);
      expect(misses() - missesBefore).toBe(1);
      expect(cached).toEqual(uncachedLayoutOf(building));
      layoutOf(officeOf(SEED));
    }
  });

  test("a status change that changes the laptop leaves every prop and board as they were, and every floor is a hit (0051/FR-008)", () => {
    const building = officeOf(SEED);
    const before = uncachedLayoutOf(building);
    const hitsBefore = hits();
    const exited = withStatus(building, "exited");
    const after = layoutOf(exited);
    expect(after.boxes).not.toEqual(before.boxes);
    expect(hits() - hitsBefore).toBe(after.floors.length);
    expect(after.floors.map(({ roomProps }) => roomProps)).toEqual(
      before.floors.map(({ roomProps }) => roomProps),
    );
    expect(after.floors.map(({ wallBoard }) => wallBoard)).toEqual(
      before.floors.map(({ wallBoard }) => wallBoard),
    );
    expect(after.floors.map(({ roomProps }) => roomProps)).toEqual(
      uncachedLayoutOf(exited).floors.map(({ roomProps }) => roomProps),
    );
  });

  test("a team name changes no place, so every floor is a hit equal to a build with no cache", () => {
    layoutOf(officeOf(SEED));
    const hitsBefore = hits();
    const renamed = officeOf({
      ...SEED,
      teams: [
        { id: "alpha", size: 8, name: "A team with another and longer name" },
        ...SEED.teams!.slice(1),
      ],
    });
    const cached = layoutOf(renamed);
    expect(hits() - hitsBefore).toBe(cached.floors.length);
    expect(cached.floors).toEqual(uncachedLayoutOf(renamed).floors);
  });

  test("holds only the floors of the last build", () => {
    resetFurnishingCache();
    const widths = [400, 500, 600, 700, 800, 900];
    for (const width of widths) layoutOf(officeOf(SEED), width);
    const floorCount = layoutOf(officeOf(SEED)).floors.length;
    expect(furnishingCacheStats().size).toBe(floorCount);
  });
});

describe("the project frames and the name boards (0114)", () => {
  const PROJECTS = [
    { id: "p-shop", name: "Shop" },
    { id: "p-garden", name: "Garden" },
  ];

  /** Two teams of Garden, one of Shop, and one without a project. */
  function projectOffice(): Building {
    const teams = [
      { ...team("web", "web-lead", ["web-1"]), project_id: "p-garden" },
      { ...team("pay", "pay-lead", idsOf("pay-", 7)), project_id: "p-shop" },
      { ...team("ops", "ops-lead", []), project_id: "p-garden" },
      team("tools", "tools-lead", ["tools-1"]),
    ].map((each, index) => ({ ...each, created_at: index }));
    return buildBuilding({
      agents: [
        agent("ceo"),
        agent("loose"),
        ...teams.flatMap(({ lead, members }) =>
          [lead!, ...members].map(({ id }) => agent(id)),
        ),
      ],
      tree: { ceo: { id: "ceo", role: "ceo" }, teams, unassigned: [] },
      projects: PROJECTS,
      projectChoice: null,
      search: "",
      needsYou: [],
    });
  }

  function floorBoxOf({ left, top, width, height }: IsometricFloor): ScreenBox {
    return { left, top, width, height };
  }

  test("one frame holds the floors of each project and no other floor, not that of a team without a project", () => {
    for (const width of [NARROW, WIDE]) {
      const layout = layoutOf(projectOffice(), width);
      expect(layout.projectFrames.map(({ label }) => label)).toEqual([
        "Garden",
        "Shop",
      ]);
      const heldFloors = layout.projectFrames.map(({ box }) =>
        layout.floors
          .filter((floor) => screenBoxesOverlap(box, floorBoxOf(floor)))
          .map(({ floor }) => floor.id),
      );
      expect(heldFloors).toEqual([["ops", "web"], ["pay"]]);
      for (const { box, header } of layout.projectFrames) {
        expect(holds(box, header)).toBe(true);
        for (const floor of layout.floors) {
          const { top, left, width: floorWidth, height, sign } = floor;
          if (!screenBoxesOverlap(box, floorBoxOf(floor))) continue;
          const signTop = top + Math.min(0, sign.top);
          expect(signTop).toBeGreaterThan(header.top + header.height);
          expect(holds(box, { left, top, width: floorWidth, height })).toBe(
            true,
          );
        }
      }
    }
  });

  test("the frames do not touch each other", () => {
    const frames = layoutOf(projectOffice()).projectFrames;
    for (const [index, { box }] of frames.entries()) {
      if (index === 0) continue;
      const above = frames[index - 1].box;
      expect(box.top).toBeGreaterThan(above.top + above.height);
    }
  });

  test("each team floor of a wide building names its team and its project, and a team without a project has one line", () => {
    const { nameBoards } = sceneContentOf(layoutOf(projectOffice()));
    expect(nameBoards.map(({ team: name, project: of }) => [name, of])).toEqual(
      [
        ["ops", "Garden"],
        ["web", "Garden"],
        ["pay", "Shop"],
        ["tools", null],
      ],
    );
  });

  test("the side walls of a raised room rise to the top of its back wall at the corner", () => {
    const layout = layoutOf(projectOffice());
    const slopes = layout.boxes.filter(({ isSlope }) => isSlope);
    expect(slopes).toHaveLength(2 * 4);
    const topOf = ({ center, size }: SceneBox) => center.y + size.y / 2;
    const footOf = ({ center, size }: SceneBox) => center.y - size.y / 2;
    const walls = layout.boxes.filter(
      ({ tone, isSlope }) => tone === "wall" && !isSlope,
    );
    for (const slope of slopes) {
      expect(slope.center.z - slope.size.z / 2).toBeCloseTo(0);
      const isLevelWith = (y: number) => (wall: SceneBox) =>
        Math.abs(topOf(wall) - y) < 1e-6;
      expect(walls.some(isLevelWith(topOf(slope)))).toBe(true);
      expect(walls.some(isLevelWith(footOf(slope)))).toBe(true);
    }
  });

  test("a narrow building has no name board", () => {
    const content = sceneContentOf(layoutOf(projectOffice(), NARROW));
    expect(content.nameBoards).toEqual([]);
  });

  test("each team floor has a cork board with the tasks of its team, also in a narrow building", () => {
    const building = projectOffice();
    const tasks = { todo: ["a", "b"], doing: ["c"], blocked: [], done: [] };
    const withTasks: Building = {
      ...building,
      floors: building.floors.map((floor) =>
        floor.id === "web" ? { ...floor, tasks } : floor,
      ),
    };
    for (const width of [BESIDE_AGENT_REGION, WIDE]) {
      const { corkBoards } = sceneContentOf(layoutOf(withTasks, width));
      expect(corkBoards.map((board) => board.tasks)).toEqual([
        null,
        tasks,
        null,
        null,
      ]);
    }
  });

  test("a renamed team changes what the scene draws", () => {
    const building = projectOffice();
    const renamed: Building = {
      ...building,
      floors: building.floors.map((floor) =>
        floor.id === "web" ? { ...floor, teamName: "Website" } : floor,
      ),
    };
    const keyOf = (each: Building) =>
      sceneContentKey(sceneContentOf(layoutOf(each)));
    expect(keyOf(renamed)).not.toBe(keyOf(building));
  });
});
