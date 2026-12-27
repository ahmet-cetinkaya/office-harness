// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import { tabAfterKey } from "./tab-keys";

const TABS = ["terminal", "details", "settings"] as const;

describe("tabAfterKey", () => {
  test("arrows wrap around and Home and End go to the ends", () => {
    expect(tabAfterKey("terminal", "ArrowRight", TABS)).toBe("details");
    expect(tabAfterKey("terminal", "ArrowLeft", TABS)).toBe("settings");
    expect(tabAfterKey("settings", "ArrowRight", TABS)).toBe("terminal");
    expect(tabAfterKey("details", "Home", TABS)).toBe("terminal");
    expect(tabAfterKey("details", "End", TABS)).toBe("settings");
  });

  test("other keys move nothing", () => {
    expect(tabAfterKey("details", "a", TABS)).toBeNull();
  });

  test("the keys wrap inside the tabs that are given", () => {
    const tabs = ["terminal", "details"] as const;
    expect(tabAfterKey("details", "ArrowRight", tabs)).toBe("terminal");
    expect(tabAfterKey("terminal", "ArrowLeft", tabs)).toBe("details");
  });
});
