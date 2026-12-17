// SPDX-License-Identifier: AGPL-3.0-or-later

import { afterAll, beforeAll, expect, test } from "bun:test";
import { DEFAULT_PALETTE } from "../models/icon-palettes";
import { iconPngOf } from "./icon-drawing";

// The core takes only a 512 x 512 PNG and the webview drops its refusal, so
// a size change would turn the running icons off without a sign (0071/D5).
const CORE_ICON_SIDE = 512;
const PNG_SIGNATURE = [0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a];
const IHDR_WIDTH_OFFSET = 16;
const IHDR_HEIGHT_OFFSET = 20;
const HIGH_DENSITY_PIXEL_RATIO = 2;

/** A PNG signature and IHDR start that carry the canvas size, as toBlob would. */
function pngHeaderOf(width: number, height: number): Blob {
  const header = new DataView(new ArrayBuffer(IHDR_HEIGHT_OFFSET + 4));
  PNG_SIGNATURE.forEach((byte, index) => header.setUint8(index, byte));
  header.setUint32(IHDR_WIDTH_OFFSET, width);
  header.setUint32(IHDR_HEIGHT_OFFSET, height);
  return new Blob([header.buffer], { type: "image/png" });
}

/** A canvas whose 2D context accepts every call and whose PNG has its size. */
function fakeCanvas(): object {
  const context = new Proxy(
    {},
    { get: () => () => undefined, set: () => true },
  );
  const canvas = {
    width: 0,
    height: 0,
    getContext: () => context,
    toBlob: (done: (blob: Blob | null) => void) =>
      done(pngHeaderOf(canvas.width, canvas.height)),
  };
  return canvas;
}

const globals = globalThis as Record<string, unknown>;
const saved = {
  document: globals.document,
  Path2D: globals.Path2D,
  devicePixelRatio: globals.devicePixelRatio,
};

beforeAll(() => {
  globals.document = { createElement: () => fakeCanvas() };
  globals.Path2D = class {};
  globals.devicePixelRatio = HIGH_DENSITY_PIXEL_RATIO;
});

afterAll(() => Object.assign(globals, saved));

test("the drawn icon is a 512 x 512 PNG on a high-density screen too", async () => {
  const png = new DataView((await iconPngOf(DEFAULT_PALETTE)).buffer);
  expect(png.getUint32(IHDR_WIDTH_OFFSET)).toBe(CORE_ICON_SIDE);
  expect(png.getUint32(IHDR_HEIGHT_OFFSET)).toBe(CORE_ICON_SIDE);
});
