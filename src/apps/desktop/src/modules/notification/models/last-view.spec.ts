// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import { currentSceneCheck, parseLastView, resolveLastView } from "./last-view";

describe("last view parse", () => {
  test("the texts of a list are kept as the tab order, anything but a list means none (0082/FR-007)", () => {
    const withOrder = (tab_order: unknown) =>
      parseLastView(
        JSON.stringify({
          project: null,
          agent: null,
          terminal_open: false,
          tab_order,
        }),
      )?.tab_order;
    expect(withOrder(["settings", "office"])).toEqual(["settings", "office"]);
    expect(withOrder("settings")).toBeNull();
    expect(withOrder(["settings", 3, null, "office"])).toEqual([
      "settings",
      "office",
    ]);
    expect(withOrder(undefined)).toBeNull();
  });

  test("the documented shape parses (D6)", () => {
    expect(
      parseLastView(
        JSON.stringify({ project: "p-site", agent: "a", terminal_open: true }),
      ),
    ).toEqual({
      project: "p-site",
      agent: "a",
      terminal_open: true,
      view: "office",
      agent_tab: "terminal",
      scene_check: null,
      tab_order: null,
    });
    expect(
      parseLastView(
        JSON.stringify({ project: null, agent: null, terminal_open: false }),
      ),
    ).toEqual({
      project: null,
      agent: null,
      terminal_open: false,
      view: "office",
      agent_tab: "terminal",
      scene_check: null,
      tab_order: null,
    });
  });

  test("the old words map to the new views, and an unknown word means Office", () => {
    const stored = (view: unknown) =>
      parseLastView(
        JSON.stringify({
          project: null,
          agent: null,
          terminal_open: false,
          view,
        }),
      )?.view;
    expect(stored("scene")).toBe("office");
    expect(stored("panel")).toBe("organization");
    expect(stored("office")).toBe("office");
    expect(stored("agents")).toBe("organization");
    expect(stored("team")).toBe("organization");
    expect(stored("organization")).toBe("organization");
    expect(stored("galaxy")).toBe("office");
    expect(stored(undefined)).toBe("office");
  });

  test("each agent tab parses, and a missing or unknown tab means the terminal", () => {
    const stored = (agentTab: unknown) =>
      parseLastView(
        JSON.stringify({
          project: null,
          agent: "a",
          terminal_open: false,
          agent_tab: agentTab,
        }),
      )?.agent_tab;
    expect(stored("terminal")).toBe("terminal");
    expect(stored("details")).toBe("details");
    expect(stored("settings")).toBe("settings");
    // The Files agent tab is gone (0091), so a stored one shows the terminal.
    expect(stored("files")).toBe("terminal");
    expect(stored("browser")).toBe("terminal");
    expect(stored(7)).toBe("terminal");
    expect(stored(undefined)).toBe("terminal");
  });

  test("absent or unreadable text is ignored, so the default view stands", () => {
    expect(parseLastView(undefined)).toBeNull();
    expect(parseLastView("")).toBeNull();
    expect(parseLastView(null)).toBeNull();
    expect(parseLastView("not json")).toBeNull();
    expect(parseLastView("42")).toBeNull();
    expect(parseLastView('{"project":"p"}')).toBeNull();
    expect(
      parseLastView('{"project":7,"agent":null,"terminal_open":true}'),
    ).toBeNull();
    expect(
      parseLastView('{"project":null,"agent":"a","terminal_open":"yes"}'),
    ).toBeNull();
  });
});

describe("scene check (0051) and the dropped style (0070)", () => {
  const stored = (extra: Record<string, unknown>) =>
    parseLastView(
      JSON.stringify({
        project: null,
        agent: null,
        terminal_open: false,
        ...extra,
      }),
    );
  const AVAILABLE = { result: "available", reason: null, app_version: "1.2.3" };

  test("a style that an earlier version stored is ignored, whatever its value (0070/FR-001)", () => {
    const withoutStyle = stored({ scene_check: AVAILABLE });
    expect(withoutStyle).not.toBeNull();
    expect(withoutStyle).not.toHaveProperty("office_style");
    for (const legacy of ["flat", "isometric", "3d", 1, {}, null]) {
      expect(stored({ office_style: legacy, scene_check: AVAILABLE })).toEqual(
        withoutStyle,
      );
    }
  });

  test("a well-formed check result parses", () => {
    expect(stored({ scene_check: AVAILABLE })?.scene_check).toEqual({
      result: "available",
      reason: null,
      app_version: "1.2.3",
    });
    expect(
      stored({
        scene_check: {
          result: "unavailable",
          reason: "too_slow",
          app_version: "1.2.3",
        },
      })?.scene_check,
    ).toEqual({
      result: "unavailable",
      reason: "too_slow",
      app_version: "1.2.3",
    });
  });

  test("a missing or malformed check result means not checked", () => {
    const check = (value: unknown) =>
      stored({ scene_check: value })?.scene_check;
    expect(stored({})?.scene_check).toBeNull();
    expect(check(null)).toBeNull();
    expect(check("available")).toBeNull();
    expect(check({ ...AVAILABLE, result: "maybe" })).toBeNull();
    expect(check({ ...AVAILABLE, reason: "lost" })).toBeNull();
    expect(check({ ...AVAILABLE, reason: "too_slow" })).toBeNull();
    expect(
      check({ result: "unavailable", reason: null, app_version: "1" }),
    ).toBeNull();
    expect(check({ ...AVAILABLE, app_version: 3 })).toBeNull();
    expect(check({ ...AVAILABLE, app_version: "" })).toBeNull();
    expect(check({ result: "available", reason: null })).toBeNull();
  });

  test("a check of another app version counts as not checked", () => {
    const check = stored({ scene_check: AVAILABLE })?.scene_check ?? null;
    expect(currentSceneCheck(check, "1.2.3")).toEqual(check);
    expect(currentSceneCheck(check, "1.2.4")).toBeNull();
    expect(currentSceneCheck(null, "1.2.3")).toBeNull();
  });

  test("a full value with both keys stays under the server limit of 1 KiB", () => {
    const text = JSON.stringify({
      project: "p".repeat(64),
      agent: "a".repeat(64),
      terminal_open: true,
      view: "agents",
      agent_tab: "settings",
      scene_check: {
        result: "unavailable",
        reason: "cannot_start",
        app_version: "10.20.30-beta.40",
      },
    });
    expect(new TextEncoder().encode(text).length).toBeLessThan(1024);
    expect(parseLastView(text)?.scene_check?.reason).toBe("cannot_start");
  });
});

describe("last view resolve", () => {
  const PROJECTS = ["p-site", "p-api"];
  const AGENTS = ["agent-ada"];

  test("a present project and agent restore as they were", () => {
    const plan = resolveLastView(
      {
        project: "p-site",
        agent: "agent-ada",
        terminal_open: true,
        view: "organization",
        agent_tab: "terminal",
        scene_check: null,
        tab_order: null,
      },
      PROJECTS,
      AGENTS,
    );
    expect(plan.choice).toBe("p-site");
    expect(plan.agent).toEqual({ kind: "present", agentId: "agent-ada" });
  });

  test("a missing project falls back to all projects", () => {
    const plan = resolveLastView(
      {
        project: "p-gone",
        agent: null,
        terminal_open: false,
        view: "organization",
        agent_tab: "terminal",
        scene_check: null,
        tab_order: null,
      },
      PROJECTS,
      AGENTS,
    );
    expect(plan.choice).toBeNull();
    expect(plan.agent).toEqual({ kind: "none" });
  });

  test("a deleted agent is named and restores no selection (US3)", () => {
    const plan = resolveLastView(
      {
        project: "p-site",
        agent: "agent-gone",
        terminal_open: true,
        view: "organization",
        agent_tab: "terminal",
        scene_check: null,
        tab_order: null,
      },
      PROJECTS,
      AGENTS,
    );
    expect(plan.choice).toBe("p-site");
    expect(plan.agent).toEqual({ kind: "missing" });
  });

  test("no stored agent restores the project alone", () => {
    const plan = resolveLastView(
      {
        project: "p-api",
        agent: null,
        terminal_open: false,
        view: "organization",
        agent_tab: "terminal",
        scene_check: null,
        tab_order: null,
      },
      PROJECTS,
      AGENTS,
    );
    expect(plan.choice).toBe("p-api");
    expect(plan.agent).toEqual({ kind: "none" });
  });
});
