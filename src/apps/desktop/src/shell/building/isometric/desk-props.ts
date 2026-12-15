// SPDX-License-Identifier: AGPL-3.0-or-later

import { DESK_FOOTPRINTS, DESK_KINDS, type DeskKind } from "./furniture-kinds";
import { hashText, seededPicker } from "./prop-identity";
import type { WorldBox } from "./prop-obstacles";
import {
  mark,
  roundPart,
  solid,
  type Origin,
  type PropParts,
} from "./room-props";

/*
 * The desk props of one desk (0064/D1, D4; FR-003). Each side of the laptop
 * holds one desk kind or none, and at least one side holds a prop. Behind and
 * in front of the laptop there is no room for a prop (research R4). The set
 * comes only from the agent id, so it stays the same through a rename, a
 * move, a change of command, a restart, and in every window.
 *
 * The shapes of the kinds follow form A of `design/furniture.html`: solid
 * boxes, and round parts for the cup, the lamp shade, and the pot. A form
 * stands on x = 0, z = 0 at y = 0 in world units, inside the cap of its kind.
 * A part is only a tone and a place, never text.
 */

export const DESK_SIDES = ["left", "right"] as const;

export type DeskSide = (typeof DESK_SIDES)[number];

/** One desk prop: its kind and the side of the laptop it stands on. */
export interface DeskProp {
  kind: DeskKind;
  side: DeskSide;
}

/** What one side can hold: no prop, or one of the desk kinds. */
const SIDE_CHOICES: readonly (DeskKind | null)[] = [null, ...DESK_KINDS];
/** Every pair of side choices but the one with both sides empty. */
const SET_COUNT = SIDE_CHOICES.length ** 2 - 1;

/** The desk props of the agent with `agentId`, the left side first. */
export function deskPropSetOf(agentId: string): readonly DeskProp[] {
  const pick = seededPicker(hashText(agentId));
  // 1 to SET_COUNT, so the pair (no prop, no prop) at 0 never comes.
  const pair = 1 + Math.floor(pick() * SET_COUNT);
  const sideChoices = [
    SIDE_CHOICES[Math.floor(pair / SIDE_CHOICES.length)],
    SIDE_CHOICES[pair % SIDE_CHOICES.length],
  ];
  return DESK_SIDES.flatMap((side, index) => {
    const kind = sideChoices[index];
    return kind === null ? [] : [{ kind, side }];
  });
}

/** A text that two desk prop sets share only when no prop differs in kind or side. */
export function deskPropSetKey(set: readonly DeskProp[]): string {
  return DESK_SIDES.map(
    (side) => set.find((prop) => prop.side === side)?.kind ?? "",
  ).join("|");
}

/** The gap between a desk prop and the desk edge it stands near. */
const DESK_EDGE_MARGIN = 1;

function cupOf(origin: Origin): PropParts {
  return { boxes: [], shapes: [roundPart(origin, "cup-body", 0)] };
}

function deskLampOf(origin: Origin): PropParts {
  const baseHeight = 2;
  const neckHeight = 7;
  return {
    boxes: [
      solid(origin, "frame", [-0.8, -0.8, 1.6, 1.6], [baseHeight, neckHeight]),
    ],
    shapes: [
      roundPart(origin, "lamp-base", 0),
      roundPart(origin, "desk-lamp-shade", baseHeight + neckHeight),
    ],
  };
}

function paperStackOf(origin: Origin): PropParts {
  return {
    boxes: [
      solid(origin, "paper", [-8, -6, 16, 12], [0, 2]),
      solid(origin, "paper", [-8.5, -6, 16, 12], [2, 2]),
      solid(origin, "paper", [-7.5, -6, 16, 12], [4, 2]),
    ],
    shapes: [],
  };
}

/** The leaves are narrow boxes, since a box is what the scene draws without a new shape. */
function smallPlantOf(origin: Origin): PropParts {
  const potHeight = 5;
  return {
    boxes: [
      solid(origin, "leaf-dark", [-4.75, -1.25, 3.5, 3.5], [potHeight, 7]),
      solid(origin, "leaf-light", [1.25, -2.25, 3.5, 3.5], [potHeight, 7]),
      solid(origin, "leaf-mid", [-1.75, -1.75, 3.5, 3.5], [potHeight, 9]),
    ],
    shapes: [roundPart(origin, "plant-pot", 0)],
  };
}

function bookOf(origin: Origin): PropParts {
  const markZ = -2;
  return {
    boxes: [
      solid(origin, "book-red", [-9, -6.5, 18, 13], [0, 1]),
      solid(origin, "paper", [-8, -6, 16.8, 12], [1, 2]),
      solid(origin, "book-red", [-9, -6.5, 18, 13], [2.7, 1]),
      mark(origin, "laptop", [-5, 3.7, 9, 0.3], markZ),
      mark(origin, "laptop", [5, 3.7, 1.2, 0.3], markZ),
    ],
    shapes: [],
  };
}

const FORMS: Record<DeskKind, (origin: Origin) => PropParts> = {
  cup: cupOf,
  "desk-lamp": deskLampOf,
  "paper-stack": paperStackOf,
  "small-plant": smallPlantOf,
  book: bookOf,
};

/**
 * Where the form of a prop stands: on the desk top, at the outer end of its
 * side of the laptop and at the front edge, each a margin from the edge. The
 * outer end keeps it away from the laptop, and the front keeps it low on
 * screen, below the mascot behind the desk (research R4).
 */
function originOf(prop: DeskProp, desk: WorldBox): Origin {
  const { width, depth } = DESK_FOOTPRINTS[prop.kind];
  const outward = prop.side === "left" ? -1 : 1;
  const reachX = (desk.size.x - width) / 2 - DESK_EDGE_MARGIN;
  return {
    x: desk.center.x + outward * reachX,
    y: desk.center.y + desk.size.y / 2,
    z: desk.center.z + desk.size.z / 2 - DESK_EDGE_MARGIN - depth / 2,
  };
}

/** The parts of the props of a desk, and a text that names what was built. */
export interface DeskPropParts extends PropParts {
  /** Side, kind, and the tone of each built part: a part that goes missing or changes tone changes it. */
  builtKey: string;
}

/** The parts of the props of a desk, on the top of `desk`. */
export function deskPropPartsOf(
  props: readonly DeskProp[],
  desk: WorldBox,
): DeskPropParts {
  const parts: DeskPropParts = { boxes: [], shapes: [], builtKey: "" };
  const built: string[] = [];
  for (const prop of props) {
    const form = FORMS[prop.kind](originOf(prop, desk));
    parts.boxes.push(...form.boxes);
    parts.shapes.push(...form.shapes);
    const partNames = [
      ...form.boxes.map(({ tone }) => tone),
      ...form.shapes.map(({ kind }) => kind),
    ];
    built.push(`${prop.side}:${prop.kind}:${partNames.join("+")}`);
  }
  parts.builtKey = built.join("|");
  return parts;
}
