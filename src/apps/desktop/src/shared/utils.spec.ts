// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";

import { capitalizeFirst } from "./utils";

describe("capitalizeFirst", () => {
  test("upper-cases only the first letter", () => {
    expect(capitalizeFirst("an agent needs a folder")).toBe(
      "An agent needs a folder",
    );
  });

  test("leaves an empty text and a capital start as they are", () => {
    expect(capitalizeFirst("")).toBe("");
    expect(capitalizeFirst("Already")).toBe("Already");
  });
});
