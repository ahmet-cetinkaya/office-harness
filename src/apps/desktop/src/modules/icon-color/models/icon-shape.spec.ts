// SPDX-License-Identifier: AGPL-3.0-or-later

import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { DEFAULT_PALETTE } from "./icon-palettes";
import { BUILDING_PARTS, ICON_VIEW_SIDE, TILE_RADIUS } from "./icon-shape";

const installedIcon = readFileSync(
  join(import.meta.dir, "../../../../src-tauri/icons/icon.svg"),
  "utf8",
);

test("the drawn icon is the installed icon in the default palette", () => {
  expect(installedIcon).toContain(
    `viewBox="0 0 ${ICON_VIEW_SIDE} ${ICON_VIEW_SIDE}"`,
  );
  expect(installedIcon).toContain(
    `rx="${TILE_RADIUS}" fill="${DEFAULT_PALETTE.tile}"`,
  );
  for (const part of BUILDING_PARTS) {
    expect(installedIcon).toContain(
      `fill="${DEFAULT_PALETTE[part.color]}" fill-rule="nonzero" d="${part.path}"`,
    );
  }
});
