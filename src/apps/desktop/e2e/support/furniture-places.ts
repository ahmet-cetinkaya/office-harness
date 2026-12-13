// SPDX-License-Identifier: AGPL-3.0-or-later

// Run by `bun` from the furniture probe: Playwright's loader cannot read the
// Svelte files that the building module reaches, so the layout of an office
// is made here, with the code of the app, and handed back as JSON. It reads
// `{ office, width, search }` from stdin and writes each floor's reserved
// places and desk art boxes to stdout.

import { readFileSync } from "node:fs";
import { buildBuilding } from "../../src/shell/building/building";
import { isometricLayout } from "../../src/shell/building/isometric/isometric-layout";

/** Only decides which floor is pinned, not where any place lies. */
const FLOOR_AREA_HEIGHT = 900;
const STDIN = 0;

const { office, width, search } = JSON.parse(readFileSync(STDIN, "utf8"));
const layout = isometricLayout({
  building: buildBuilding({
    agents: office.agents,
    tree: office.hierarchy,
    projectChoice: null,
    search,
    needsYou: [],
  }),
  width,
  floorAreaHeight: FLOOR_AREA_HEIGHT,
});
const floors = layout.floors.map(({ floor, reservedPlaces, desks }) => ({
  id: floor.id,
  reservedPlaces,
  desks: desks.map(({ desk, artBox }) => ({ agentId: desk.agentId, artBox })),
}));
process.stdout.write(JSON.stringify(floors));
