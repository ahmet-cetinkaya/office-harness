// SPDX-License-Identifier: AGPL-3.0-or-later

import type { Agent } from "../../../modules/agent";
import type { HierarchyTreeTeam } from "../../../modules/hierarchy";
import { CEO_PIN_MIN_HEIGHT } from "../../layout-mode";
import { buildBuilding, type Building } from "../building";
import { isometricLayout, type IsometricLayout } from "./isometric-layout";

/*
 * The test support of 0064/PB-2: a grid of buildings and sizes, and the part
 * of a layout that the props must leave as it was. `layout-baseline.json` holds
 * that part as the layout drew it with the frames and the raised back walls of
 * 0114, which moved floors apart and changed no place inside a room.
 */

export const BASELINE_WIDTHS = [336, 520, 791, 1128, 1152] as const;
export const BASELINE_AREAS = [CEO_PIN_MIN_HEIGHT - 1, CEO_PIN_MIN_HEIGHT];
/** Digits kept after the point, so that a last-bit difference of a sine does not matter. */
const KEPT_DIGITS = 4;

interface BaselineOffice {
  name: string;
  /** The members of each team, besides its lead. */
  teamMembers: number[];
  temps: number;
  looseAgents: number;
  hasCeo: boolean;
}

const BASELINE_OFFICES: BaselineOffice[] = [
  { name: "empty", teamMembers: [], temps: 0, looseAgents: 0, hasCeo: false },
  { name: "ceo", teamMembers: [], temps: 0, looseAgents: 0, hasCeo: true },
  { name: "lead", teamMembers: [0], temps: 0, looseAgents: 0, hasCeo: true },
  { name: "team", teamMembers: [7], temps: 0, looseAgents: 0, hasCeo: true },
  { name: "wide", teamMembers: [13], temps: 3, looseAgents: 2, hasCeo: true },
  {
    name: "teams",
    teamMembers: [3, 3, 2, 0],
    temps: 1,
    looseAgents: 5,
    hasCeo: true,
  },
];

function agentOf(id: string, extra: Partial<Agent> = {}): Agent {
  return {
    id,
    name: id,
    command: "sh",
    working_folder: null,
    project_id: null,
    machine_id: "m",
    status: "working",
    created_at: 0,
    last_line: null,
    ...extra,
  };
}

function idsOf(prefix: string, count: number): string[] {
  return Array.from({ length: count }, (_, index) => `${prefix}${index}`);
}

function teamOf(index: number, memberCount: number): HierarchyTreeTeam {
  const members = idsOf(`m${index}-`, memberCount);
  return {
    id: `team-${index}`,
    name: `team-${index}`,
    project_id: null,
    created_at: 0,
    lead: { id: `lead-${index}`, role: "lead" },
    members: members.map((member) => ({ id: member, role: "member" })),
  };
}

function buildingOf(office: BaselineOffice): Building {
  const teams = office.teamMembers.map(teamOf);
  const members = teams.flatMap((team) => team.members.map(({ id }) => id));
  const temps = idsOf("t", office.temps).map((id) =>
    agentOf(id, { temp: { objective: "job", creator: "ceo" } }),
  );
  return buildBuilding({
    agents: [
      ...(office.hasCeo ? [agentOf("ceo")] : []),
      ...teams.flatMap(({ lead }) => (lead === null ? [] : [agentOf(lead.id)])),
      ...members.map((id) => agentOf(id)),
      ...temps,
      ...idsOf("n", office.looseAgents).map((id) => agentOf(id)),
    ],
    tree: {
      ceo: office.hasCeo ? { id: "ceo", role: "ceo" } : null,
      teams,
      unassigned: [],
    },
    projects: [],
    projectChoice: null,
    search: "",
    needsYou: [],
  });
}

function roundedNumbers(value: unknown): unknown {
  if (typeof value === "number") return Number(value.toFixed(KEPT_DIGITS));
  if (Array.isArray(value)) return value.map(roundedNumbers);
  if (typeof value !== "object" || value === null) return value;
  return Object.fromEntries(
    Object.entries(value).map(([key, entry]) => [key, roundedNumbers(entry)]),
  );
}

/** What the props leave as it was: the geometry of floors and desks, the rows, and the heights. */
export function baselineOf(layout: IsometricLayout) {
  return roundedNumbers({
    floors: layout.floors.map(
      ({ floor, top, height, left, width, sign, groundTop, backLeft }) => ({
        id: floor.id,
        top,
        height,
        left,
        width,
        sign,
        groundTop,
        backLeft,
      }),
    ),
    desks: layout.desks.map(({ desk, artBox, home }) => ({
      agentId: desk.agentId,
      artBox,
      home,
    })),
    rows: layout.rows,
    height: layout.height,
    pinnedHeight: layout.pinnedHeight,
  });
}

/** The baseline of every office at every width and area, by a name that says which. */
export function baselineGrid(): Record<string, unknown> {
  const grid: Record<string, unknown> = {};
  for (const office of BASELINE_OFFICES) {
    const building = buildingOf(office);
    for (const width of BASELINE_WIDTHS) {
      for (const floorAreaHeight of BASELINE_AREAS) {
        const layout = isometricLayout({ building, width, floorAreaHeight });
        grid[`${office.name} ${width} ${floorAreaHeight}`] = baselineOf(layout);
      }
    }
  }
  return grid;
}
