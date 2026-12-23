// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import { scrollsSideways } from "./column-scroll";

describe("scrollsSideways", () => {
  test("is false when the content fits", () => {
    expect(scrollsSideways({ scrollWidth: 1200, clientWidth: 1200 })).toBe(
      false,
    );
  });

  test("is false for the 1 px that rounding adds", () => {
    expect(scrollsSideways({ scrollWidth: 1201, clientWidth: 1200 })).toBe(
      false,
    );
  });

  test("is true when a column lies past the edge", () => {
    expect(scrollsSideways({ scrollWidth: 1144, clientWidth: 712 })).toBe(true);
  });
});
