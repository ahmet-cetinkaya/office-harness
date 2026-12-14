// SPDX-License-Identifier: AGPL-3.0-or-later

/*
 * Makes `src/shell/building/isometric/fit-table.ts` (0064/T12a): for each
 * floor type, column count, row count, slot, and sub-position, the kinds of
 * the slot capacity that the real placement keeps, at the widest width of the
 * column count and at every team size of 1 to 14. A kind is listed only when
 * it fits for every desk count that gives the same key, so the draw never
 * picks a kind that placement leaves out.
 *
 * Run from `src/apps/desktop`:
 *   bun run scripts/generate-fit-table.ts && bunx prettier --write src/shell/building/isometric/fit-table.ts
 */

import { writeFileSync } from "node:fs";
import { fileURLToPath } from "node:url";

import { fitKeyOf } from "../src/shell/building/isometric/arrangement";
import type { RoomKind } from "../src/shell/building/isometric/furniture-kinds";
import {
  FLOOR_TYPES,
  TEAM_SIZES,
  WIDEST_WIDTH_PER_COLUMNS,
  capacitySpotsOf,
  columnsOf,
  floorOfKind,
  layoutOf,
  placementOf,
  seedOfType,
} from "../src/shell/building/isometric/placement-measure";
import { placeRoomProps } from "../src/shell/building/isometric/prop-placement";

const TABLE_FILE = new URL(
  "../src/shell/building/isometric/fit-table.ts",
  import.meta.url,
);

/** Whether each kind fit in every measurement of a key; one left-out measurement makes it false. */
function measuredFits(): Map<string, Map<RoomKind, boolean>> {
  const fits = new Map<string, Map<RoomKind, boolean>>();
  for (const type of FLOOR_TYPES) {
    WIDEST_WIDTH_PER_COLUMNS.forEach((width, index) => {
      for (const deskCount of TEAM_SIZES) {
        const layout = layoutOf(seedOfType(type, deskCount), width, false);
        const floor = floorOfKind(layout, type);
        const columns = columnsOf(floor, index + 1);
        const { frame, obstacles } = placementOf(layout, floor, columns);
        const input = {
          floorKey: floor.floor.id,
          columns,
          deskCount: floor.desks.length,
        };
        for (const { kind, spot } of capacitySpotsOf(floor, columns)) {
          const [placed] = placeRoomProps(
            [{ kind, slot: spot }],
            frame,
            obstacles,
          );
          const key = fitKeyOf(input, spot);
          const byKind = fits.get(key) ?? new Map<RoomKind, boolean>();
          fits.set(key, byKind);
          byKind.set(kind, (byKind.get(kind) ?? true) && placed.box !== null);
        }
      }
    });
  }
  return fits;
}

function sourceOf(fits: Map<string, Map<RoomKind, boolean>>): string {
  const rows = [...fits]
    .map(([key, byKind]) => ({
      key,
      kinds: [...byKind].filter(([, fitsEverywhere]) => fitsEverywhere),
    }))
    .filter(({ kinds }) => kinds.length > 0)
    .sort((first, second) => first.key.localeCompare(second.key))
    .map(
      ({ key, kinds }) =>
        `  "${key}": ${JSON.stringify(kinds.map(([kind]) => kind))},`,
    );
  return [
    "// SPDX-License-Identifier: AGPL-3.0-or-later",
    "",
    'import type { RoomKind } from "./furniture-kinds";',
    "",
    "/*",
    " * Made by `scripts/generate-fit-table.ts`; do not edit by hand. The check",
    " * of 0064/OD-18 in `furniture-sweep.spec.ts` fails when placement drifts",
    " * from it: make the table again then.",
    " */",
    "",
    "/** The team sizes the table was measured at; larger floors use its last row count. */",
    "export const FIT_TABLE_MAX_DESKS = 14;",
    "",
    "/** The kinds that fit, by `floor type|columns|rows|spot`; a spot not listed holds none. */",
    "export const FIT_TABLE: Readonly<Record<string, readonly RoomKind[]>> = {",
    ...rows,
    "};",
    "",
  ].join("\n");
}

writeFileSync(fileURLToPath(TABLE_FILE), sourceOf(measuredFits()));
