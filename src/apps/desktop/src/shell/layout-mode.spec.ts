// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import {
  CARDS_FRAME,
  clampAgentWidth,
  DEFAULT_AGENT_WIDTH,
  maxAgentWidth,
} from "./agent-width";
import { layoutModeOf } from "./layout-mode";

describe("the layout mode", () => {
  test("1300 and more show three regions", () => {
    expect(layoutModeOf(1440)).toBe("three");
    expect(layoutModeOf(1300)).toBe("three");
  });

  test("960 to 1299 show the navigation as icons", () => {
    expect(layoutModeOf(1299)).toBe("icons");
    expect(layoutModeOf(960)).toBe("icons");
  });

  test("less than 960 shows one region", () => {
    expect(layoutModeOf(959)).toBe("one");
    expect(layoutModeOf(360)).toBe("one");
  });
});

describe("the agent region width", () => {
  test("the default fits both modes that show it beside the middle region", () => {
    expect(clampAgentWidth(DEFAULT_AGENT_WIDTH, 1300, "three")).toBe(500);
    expect(clampAgentWidth(DEFAULT_AGENT_WIDTH, 960, "icons")).toBe(500);
  });

  test("each region keeps at least 360", () => {
    expect(clampAgentWidth(100, 1440, "three")).toBe(360);
    expect(clampAgentWidth(5000, 1440, "three")).toBe(
      1440 - 224 - CARDS_FRAME - 360,
    );
    expect(maxAgentWidth(960, "icons")).toBe(960 - 80 - CARDS_FRAME - 360);
  });
});
