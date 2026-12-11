// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import {
  compareVersions,
  parseVersion,
  versionText,
  type Version,
} from "./version";

function version(text: string): Version {
  const parsed = parseVersion(text);
  if (parsed === null) throw new Error(`not a version: ${text}`);
  return parsed;
}

describe("parseVersion", () => {
  test("reads a release, a pre-release, a tag with v, and drops build metadata", () => {
    expect(parseVersion("1.2.3")).toEqual({
      major: 1,
      minor: 2,
      patch: 3,
      preRelease: [],
    });
    expect(parseVersion("v0.2.0-rc.1")).toEqual({
      major: 0,
      minor: 2,
      patch: 0,
      preRelease: ["rc", "1"],
    });
    expect(parseVersion("1.0.0-beta+exp.sha.5114f85")?.preRelease).toEqual([
      "beta",
    ]);
  });

  test("refuses text that is not a semantic version", () => {
    for (const text of [
      "",
      "latest",
      "1.2",
      "1.2.3.4",
      "01.2.3",
      "1.2.3-",
      "1.2.3-01",
      "1.2.3-a..b",
      "V1.2.3",
      "release-1.2.3",
    ]) {
      expect(parseVersion(text)).toBeNull();
    }
  });
});

describe("compareVersions", () => {
  test("orders pre-releases below their release, as semver.org shows", () => {
    const ordered = [
      "1.0.0-alpha",
      "1.0.0-alpha.1",
      "1.0.0-alpha.beta",
      "1.0.0-beta",
      "1.0.0-beta.2",
      "1.0.0-beta.11",
      "1.0.0-rc.1",
      "1.0.0",
      "1.0.1",
      "1.1.0",
      "2.0.0",
    ].map(version);
    for (let index = 1; index < ordered.length; index++) {
      expect(compareVersions(ordered[index - 1], ordered[index])).toBe(-1);
      expect(compareVersions(ordered[index], ordered[index - 1])).toBe(1);
    }
  });

  test("compares numbers as numbers, not as text", () => {
    expect(compareVersions(version("0.10.0"), version("0.9.0"))).toBe(1);
    expect(compareVersions(version("1.0.0-rc.10"), version("1.0.0-rc.9"))).toBe(
      1,
    );
  });

  test("a leading v and build metadata change nothing", () => {
    expect(compareVersions(version("v0.2.0"), version("0.2.0"))).toBe(0);
    expect(compareVersions(version("0.2.0+build.7"), version("0.2.0"))).toBe(0);
  });
});

describe("versionText", () => {
  test("writes the version without v and without build metadata", () => {
    expect(versionText(version("v1.0.0-rc.1+build.2"))).toBe("1.0.0-rc.1");
    expect(versionText(version("0.1.0"))).toBe("0.1.0");
  });
});
