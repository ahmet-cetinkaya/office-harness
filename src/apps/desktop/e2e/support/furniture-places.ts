// SPDX-License-Identifier: AGPL-3.0-or-later

// Run by `bun` from the furniture specs: Playwright's loader cannot read the
// Svelte files that the building module reaches, so the layout of an office
// is made here, with the code of the app, and handed back as JSON. It reads
// `{ office, width, search }` from stdin and writes each floor's reserved
// places, desk art boxes, `data-furniture` text, and the screen box of each
// placed prop to stdout.

import { readFileSync } from "node:fs";
import { buildBuilding } from "../../src/shell/building/building";
import {
  boxCorners,
  furnitureOf,
  isometricLayout,
  screenBoundsOf,
} from "../../src/shell/building/isometric/isometric-layout";
import { furnitureTextOf } from "../../src/shell/building/isometric/prop-placement";

/** Only decides which floor is pinned, not where any place lies. */
const FLOOR_AREA_HEIGHT = 900;
const STDIN = 0;

const { office, width, search } = JSON.parse(readFileSync(STDIN, "utf8"));
const layout = isometricLayout({
  building: buildBuilding({
    agents: office.agents,
    tree: office.hierarchy,
    projects: office.projects ?? [],
    projectChoice: null,
    search,
    needsYou: [],
  }),
  width,
  floorAreaHeight: FLOOR_AREA_HEIGHT,
});
const floors = layout.floors.map((floor) => ({
  id: floor.floor.id,
  reservedPlaces: floor.reservedPlaces,
  desks: floor.desks.map(({ desk, artBox }) => ({
    agentId: desk.agentId,
    artBox,
  })),
  text: furnitureTextOf(furnitureOf(floor)),
  props: furnitureOf(floor).flatMap(({ kind, slot, box, isVisible }) =>
    box === null
      ? []
      : [
          {
            kind,
            slot,
            isVisible,
            screen: screenBoundsOf(
              floor.view,
              boxCorners(box.center, box.size),
            ),
          },
        ],
  ),
}));
process.stdout.write(JSON.stringify(floors));
