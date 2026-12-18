// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";

import { svgImageSource } from "./svg-image-source";

const TAURI_CONFIG = join(
  import.meta.dir,
  "../../../../src-tauri/tauri.conf.json",
);
const SVG =
  '<svg xmlns="http://www.w3.org/2000/svg" width="2" height="2"><rect fill="#c0ffee" width="2" height="2"/></svg>';

/** The sources that a directive of the app's content security policy allows. */
function allowedSources(
  policyKey: "csp" | "devCsp",
  directive: string,
): string[] {
  const config = JSON.parse(readFileSync(TAURI_CONFIG, "utf8"));
  const policy: string = config.app.security[policyKey];
  const entry = policy
    .split(";")
    .map((part) => part.trim().split(/\s+/))
    .find(([name]) => name === directive);
  return entry?.slice(1) ?? [];
}

describe("svgImageSource (0051)", () => {
  test("gives back the SVG text unchanged", () => {
    const source = svgImageSource(SVG);
    const text = decodeURIComponent(source.slice(source.indexOf(",") + 1));
    expect(text).toBe(SVG);
  });

  test("uses a scheme that the image policy of the packaged app allows", () => {
    const scheme = new URL(svgImageSource(SVG)).protocol;
    for (const policyKey of ["csp", "devCsp"] as const) {
      expect(allowedSources(policyKey, "img-src")).toContain(scheme);
    }
  });
});
