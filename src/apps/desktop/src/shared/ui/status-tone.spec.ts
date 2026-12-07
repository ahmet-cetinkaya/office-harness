// SPDX-License-Identifier: AGPL-3.0-or-later
import { describe, expect, test } from "bun:test";
import { statusToneClass } from "./status-tone";

describe("statusToneClass", () => {
  test("colours the statuses that need a look", () => {
    expect(statusToneClass("working")).toBe("text-ok");
    expect(statusToneClass("waiting_for_input")).toBe("text-acc");
    expect(statusToneClass("failed")).toBe("text-bad");
    expect(statusToneClass("interrupted")).toBe("text-bad");
  });

  test("leaves every other status muted", () => {
    expect(statusToneClass("asleep")).toBe("text-mut");
    expect(statusToneClass("unknown")).toBe("text-mut");
  });
});
