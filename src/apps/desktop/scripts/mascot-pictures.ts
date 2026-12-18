// SPDX-License-Identifier: AGPL-3.0-or-later

// Makes the still pictures of the mascots (0076/D1, D2) from the solid figures
// of the Isometric scene and writes them to the characters folder. Run it
// after a change to a mascot, its colors, the light, or the list of chosen
// looks; a unit test fails while the files differ from this output.

import { mkdirSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import {
  mascotPictureFiles,
  mascotPicture,
} from "../src/shell/building/isometric/mascot-picture";

const picturesFolder = join(
  import.meta.dir,
  "..",
  "src",
  "shell",
  "assets",
  "characters",
  "mascots",
);

mkdirSync(picturesFolder, { recursive: true });
const files = mascotPictureFiles();
const wanted = new Set(files.map(({ name }) => name));

for (const name of readdirSync(picturesFolder)) {
  if (!wanted.has(name)) rmSync(join(picturesFolder, name));
}
for (const { name, kind, isFaded, partMakers } of files) {
  const { svg } = mascotPicture(kind, isFaded, partMakers);
  writeFileSync(join(picturesFolder, name), svg);
  console.log(`${name}: ${svg.length} bytes`);
}
