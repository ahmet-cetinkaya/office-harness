// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import { cargoTargetFolder } from "./cargo-target-folder";

describe("cargoTargetFolder", () => {
  test("uses the target folder of the workspace by default", () => {
    expect(cargoTargetFolder("/repo", {})).toBe("/repo/target");
  });

  test("ignores an empty CARGO_TARGET_DIR", () => {
    expect(cargoTargetFolder("/repo", { CARGO_TARGET_DIR: "" })).toBe(
      "/repo/target",
    );
  });

  test("follows an absolute CARGO_TARGET_DIR", () => {
    expect(cargoTargetFolder("/repo", { CARGO_TARGET_DIR: "/tmp/build" })).toBe(
      "/tmp/build",
    );
  });

  test("resolves a relative CARGO_TARGET_DIR from the workspace", () => {
    expect(cargoTargetFolder("/repo", { CARGO_TARGET_DIR: "out" })).toBe(
      "/repo/out",
    );
  });
});
