// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import { buildIssue } from "./issue-text";
import type { ReportRequest } from "$shared/ui/report-request.svelte";
import type { Redactions, SystemValues } from "./system-values";

const REQUEST: ReportRequest = { name: "Could not load the office" };
const SCENE_REQUEST: ReportRequest = {
  name: "The 3D office is unavailable",
  reason: "too slow",
};

const KNOWN: SystemValues = {
  appVersion: "1.4.2",
  operatingSystem: "Fedora Linux 41",
  architecture: "x86_64",
  graphicsRenderer: "Mesa Intel(R) UHD Graphics 620",
  graphicsAvailable: true,
  displayServer: "Wayland",
  agentKinds: ["claude", "codex", "other"],
};

const NO_REDACTIONS: Redactions = {
  computerName: "",
  accountName: "",
  homeFolder: "",
};

const REDACTIONS: Redactions = {
  computerName: "workstation-seven",
  accountName: "zelda",
  homeFolder: "/home/zelda",
};

function withValues(overrides: Partial<SystemValues>): SystemValues {
  return { ...KNOWN, ...overrides };
}

function detailLine(body: string, name: string): string {
  const line = body.split("\n").find((entry) => entry.startsWith(`- ${name}:`));
  return line ?? "";
}

describe("buildIssue structure", () => {
  test("a plain error has the fixed name as title and three sections", () => {
    const issue = buildIssue(REQUEST, KNOWN, NO_REDACTIONS);
    expect(issue.title).toBe("Could not load the office");
    expect(issue.body).toBe(
      [
        "### Context",
        "Error: Could not load the office",
        "",
        "---",
        "",
        "### Details",
        "- App version: 1.4.2",
        "- Operating system: Fedora Linux 41",
        "- Architecture: x86_64",
        "- Graphics renderer: Mesa Intel(R) UHD Graphics 620",
        "- Display server: Wayland",
        "- Agent kinds: claude, codex, other",
        "",
        "---",
        "",
        "### Checklist",
        "- [ ] Steps tried",
        "- [ ] Expected result",
        "- [ ] Actual result",
      ].join("\n"),
    );
  });

  test("the text is the title, one empty line, then the body", () => {
    const issue = buildIssue(REQUEST, KNOWN, NO_REDACTIONS);
    expect(issue.text).toBe(`${issue.title}\n\n${issue.body}`);
  });

  test("the Unavailable scene puts the reason in the title and the context", () => {
    const issue = buildIssue(SCENE_REQUEST, KNOWN, NO_REDACTIONS);
    expect(issue.title).toBe("The 3D office is unavailable: too slow");
    expect(issue.body).toContain("Error: The 3D office is unavailable\n");
    expect(issue.body).toContain("Reason: too slow");
  });

  test("the address names the template and round-trips the title and body", () => {
    const issue = buildIssue(SCENE_REQUEST, KNOWN, REDACTIONS);
    const address = new URL(issue.address);
    expect(address.origin + address.pathname).toBe(
      "https://github.com/ahmet-cetinkaya/office-harness/issues/new",
    );
    expect(address.searchParams.get("template")).toBe("bug_report.md");
    expect(address.searchParams.get("title")).toBe(issue.title);
    expect(address.searchParams.get("body")).toBe(issue.body);
    expect(issue.address).toContain(
      `&title=${encodeURIComponent(issue.title)}&body=${encodeURIComponent(issue.body)}`,
    );
  });
});

describe("System line states (SC-006)", () => {
  test("all values known", () => {
    const { body } = buildIssue(REQUEST, KNOWN, NO_REDACTIONS);
    expect(detailLine(body, "App version")).toBe("- App version: 1.4.2");
    expect(detailLine(body, "Display server")).toBe(
      "- Display server: Wayland",
    );
    expect(detailLine(body, "Agent kinds")).toBe(
      "- Agent kinds: claude, codex, other",
    );
  });

  test("every value unknown", () => {
    const { body } = buildIssue(
      REQUEST,
      {
        appVersion: null,
        operatingSystem: null,
        architecture: null,
        graphicsRenderer: null,
        graphicsAvailable: true,
        displayServer: null,
        agentKinds: ["claude"],
      },
      NO_REDACTIONS,
    );
    for (const name of [
      "App version",
      "Operating system",
      "Architecture",
      "Graphics renderer",
      "Display server",
    ]) {
      expect(detailLine(body, name)).toBe(`- ${name}: unknown`);
    }
  });

  test("no 3D drawing says not available for the renderer", () => {
    const { body } = buildIssue(
      REQUEST,
      withValues({ graphicsAvailable: false, graphicsRenderer: "Mesa" }),
      NO_REDACTIONS,
    );
    expect(detailLine(body, "Graphics renderer")).toBe(
      "- Graphics renderer: not available",
    );
    expect(body).not.toContain("Mesa");
  });

  test("a display server that does not apply says not available", () => {
    const { body } = buildIssue(
      REQUEST,
      withValues({
        operatingSystem: "Windows 11",
        displayServer: "not available",
      }),
      NO_REDACTIONS,
    );
    expect(detailLine(body, "Display server")).toBe(
      "- Display server: not available",
    );
  });

  test("no agents says none, and a disconnected app says not available", () => {
    const none = buildIssue(
      REQUEST,
      withValues({ agentKinds: [] }),
      NO_REDACTIONS,
    );
    expect(detailLine(none.body, "Agent kinds")).toBe("- Agent kinds: none");
    const offline = buildIssue(
      REQUEST,
      withValues({ agentKinds: null }),
      NO_REDACTIONS,
    );
    expect(detailLine(offline.body, "Agent kinds")).toBe(
      "- Agent kinds: not available",
    );
  });

  test("no System line is ever empty", () => {
    const { body } = buildIssue(REQUEST, KNOWN, NO_REDACTIONS);
    for (const line of body
      .split("\n")
      .filter((l) => l.startsWith("- ") && !l.startsWith("- ["))) {
      expect(line.split(": ")[1]?.length).toBeGreaterThan(0);
    }
  });
});

describe("removal of personal values (SC-004)", () => {
  const markers = [
    "workstation-seven",
    "zelda",
    "/home/zelda",
    "\\\\server\\share",
    "C:/folder",
  ];

  test("a renderer with every marker holds none of them afterwards", () => {
    const renderer =
      "Mesa on workstation-seven for zelda at /home/zelda/.cache and /opt/driver/lib with \\\\server\\share and C:/folder here";
    const issue = buildIssue(
      REQUEST,
      withValues({ graphicsRenderer: renderer }),
      REDACTIONS,
    );
    for (const marker of markers) {
      expect(issue.text).not.toContain(marker);
      expect(issue.address).not.toContain(encodeURIComponent(marker));
    }
    expect(detailLine(issue.body, "Graphics renderer")).toBe(
      "- Graphics renderer: Mesa on removed for removed at removed and removed with removed and removed here",
    );
  });

  test("a path word is replaced whole, with a backslash or a tilde start", () => {
    const { body } = buildIssue(
      REQUEST,
      withValues({
        graphicsRenderer: "a ~/x b \\temp\\y c D:\\data d (/usr/lib) e",
      }),
      NO_REDACTIONS,
    );
    expect(detailLine(body, "Graphics renderer")).toBe(
      "- Graphics renderer: a removed b removed c removed d (removed e",
    );
  });

  test("a slash inside a word is not a path word", () => {
    const { body } = buildIssue(
      REQUEST,
      withValues({ graphicsRenderer: "OpenGL/ES x86/64" }),
      NO_REDACTIONS,
    );
    expect(detailLine(body, "Graphics renderer")).toBe(
      "- Graphics renderer: OpenGL/ES x86/64",
    );
  });

  test("the home folder is replaced in its slash and backslash variants", () => {
    const redactions: Redactions = {
      computerName: "",
      accountName: "",
      homeFolder: "C:\\Users\\Zelda\\",
    };
    const { body } = buildIssue(
      REQUEST,
      withValues({ operatingSystem: "x=C:/Users/Zelda y=C:\\Users\\zelda" }),
      redactions,
    );
    expect(detailLine(body, "Operating system")).toBe(
      "- Operating system: x=removed y=removed",
    );
  });

  test("the account name and computer name are replaced in every System value", () => {
    const { body } = buildIssue(
      REQUEST,
      withValues({
        appVersion: "1.0 ZELDA",
        operatingSystem: "Host WORKSTATION-SEVEN",
        agentKinds: ["zelda-agent", "other"],
      }),
      REDACTIONS,
    );
    expect(detailLine(body, "App version")).toBe("- App version: 1.0 removed");
    expect(detailLine(body, "Operating system")).toBe(
      "- Operating system: Host removed",
    );
    expect(detailLine(body, "Agent kinds")).toBe(
      "- Agent kinds: removed-agent, other",
    );
  });

  test("a 3-character computer name that is an ordinary word stays", () => {
    const redactions: Redactions = { ...NO_REDACTIONS, computerName: "can" };
    const { body } = buildIssue(
      REQUEST,
      withValues({ graphicsRenderer: "The renderer can draw" }),
      redactions,
    );
    expect(detailLine(body, "Graphics renderer")).toBe(
      "- Graphics renderer: The renderer can draw",
    );
  });

  test("a 4-character computer name is removed as a whole word only", () => {
    const redactions: Redactions = { ...NO_REDACTIONS, computerName: "Mesa" };
    const { body } = buildIssue(
      REQUEST,
      withValues({ graphicsRenderer: "mesa and Mesa, Mesas, XMesa, mesa_1" }),
      redactions,
    );
    expect(detailLine(body, "Graphics renderer")).toBe(
      "- Graphics renderer: removed and removed, Mesas, XMesa, mesa_1",
    );
  });

  test("empty redaction values change nothing", () => {
    const { body } = buildIssue(REQUEST, KNOWN, NO_REDACTIONS);
    expect(detailLine(body, "Graphics renderer")).toBe(
      "- Graphics renderer: Mesa Intel(R) UHD Graphics 620",
    );
  });

  test("replacing one value never changes the word removed", () => {
    const redactions: Redactions = { ...NO_REDACTIONS, accountName: "move" };
    const { body } = buildIssue(
      REQUEST,
      withValues({ graphicsRenderer: "/a/b and move" }),
      redactions,
    );
    expect(detailLine(body, "Graphics renderer")).toBe(
      "- Graphics renderer: removed and removed",
    );
  });

  test("the fixed name and reason are never changed by removal", () => {
    const redactions: Redactions = { ...NO_REDACTIONS, accountName: "office" };
    const issue = buildIssue(SCENE_REQUEST, KNOWN, redactions);
    expect(issue.title).toBe("The 3D office is unavailable: too slow");
  });
});

describe("a folder name with a space and office content (SC-004)", () => {
  test("a home folder with a space is removed with the rest of its path", () => {
    const issue = buildIssue(
      REQUEST,
      withValues({
        graphicsRenderer: String.raw`C:\Users\John Smith\AppData\x`,
      }),
      {
        computerName: "",
        accountName: "John Smith",
        homeFolder: String.raw`C:\Users\John Smith`,
      },
    );
    const line = detailLine(issue.body, "Graphics renderer");
    expect(line).toBe("- Graphics renderer: removed");
    expect(issue.text).not.toContain("Smith");
  });

  test("a name with a space in the home folder is removed in a sentence too", () => {
    const issue = buildIssue(
      REQUEST,
      withValues({
        graphicsRenderer: "driver at /Users/John Smith/lib failed",
      }),
      { computerName: "", accountName: "", homeFolder: "/Users/John Smith" },
    );
    expect(detailLine(issue.body, "Graphics renderer")).toBe(
      "- Graphics renderer: driver at removed failed",
    );
  });

  test("the text holds nothing of the office: only the fixed parts and the System lines", () => {
    const issue = buildIssue(SCENE_REQUEST, KNOWN, NO_REDACTIONS);
    for (const marker of [
      "Ada",
      "Storefront",
      "token",
      "prompt",
      "directive",
      "/work/site",
    ]) {
      expect(issue.text).not.toContain(marker);
    }
  });
});

describe("a cut never splits a character", () => {
  test("a renderer of emoji cut at 200 keeps whole characters and a valid address", () => {
    const issue = buildIssue(
      REQUEST,
      withValues({ graphicsRenderer: "\u{1F600}".repeat(300) }),
      NO_REDACTIONS,
    );
    const line = detailLine(issue.body, "Graphics renderer");
    expect(Array.from(line.replace("- Graphics renderer: ", ""))).toHaveLength(
      200,
    );
    expect(() => decodeURIComponent(issue.address)).not.toThrow();
  });
});

describe("limits and cut order", () => {
  function kinds(count: number): string[] {
    return Array.from({ length: count }, (_, index) => `kind-${index}`);
  }

  test("a 500 character renderer is cut to 200 even under the limits", () => {
    const issue = buildIssue(
      REQUEST,
      withValues({ graphicsRenderer: "g".repeat(500) }),
      NO_REDACTIONS,
    );
    expect(detailLine(issue.body, "Graphics renderer")).toBe(
      `- Graphics renderer: ${"g".repeat(200)}`,
    );
    expect(issue.text.length).toBeLessThanOrEqual(2000);
    expect(issue.address.length).toBeLessThanOrEqual(8000);
  });

  test("the operating system stays whole while the limits hold", () => {
    const system = "o".repeat(300);
    const { body } = buildIssue(
      REQUEST,
      withValues({ operatingSystem: system }),
      NO_REDACTIONS,
    );
    expect(detailLine(body, "Operating system")).toBe(
      `- Operating system: ${system}`,
    );
  });

  test("the operating system is cut to 100 only after the renderer, while a limit is passed", () => {
    const issue = buildIssue(
      REQUEST,
      withValues({
        graphicsRenderer: "g".repeat(500),
        operatingSystem: "o".repeat(2500),
        agentKinds: ["claude"],
      }),
      NO_REDACTIONS,
    );
    expect(detailLine(issue.body, "Graphics renderer")).toBe(
      `- Graphics renderer: ${"g".repeat(200)}`,
    );
    expect(detailLine(issue.body, "Operating system")).toBe(
      `- Operating system: ${"o".repeat(100)}`,
    );
    expect(detailLine(issue.body, "Agent kinds")).toBe("- Agent kinds: claude");
    expect(issue.text.length).toBeLessThanOrEqual(2000);
  });

  test("agent kinds are cut from the end, one whole kind at a time, last", () => {
    const issue = buildIssue(
      REQUEST,
      withValues({
        graphicsRenderer: "g".repeat(500),
        operatingSystem: "o".repeat(500),
        agentKinds: kinds(400),
      }),
      NO_REDACTIONS,
    );
    const line = detailLine(issue.body, "Agent kinds");
    const kept = line.slice("- Agent kinds: ".length).split(", ");
    expect(kept.length).toBeGreaterThan(0);
    expect(kept.length).toBeLessThan(400);
    expect(kept).toEqual(kinds(kept.length));
    expect(detailLine(issue.body, "Graphics renderer").length).toBe(
      "- Graphics renderer: ".length + 200,
    );
    expect(detailLine(issue.body, "Operating system").length).toBe(
      "- Operating system: ".length + 100,
    );
    expect(issue.text.length).toBeLessThanOrEqual(2000);
    expect(issue.address.length).toBeLessThanOrEqual(8000);
  });

  test("one more kind would pass a limit", () => {
    const issue = buildIssue(
      REQUEST,
      withValues({ agentKinds: kinds(400) }),
      NO_REDACTIONS,
    );
    const kept = detailLine(issue.body, "Agent kinds")
      .slice("- Agent kinds: ".length)
      .split(", ").length;
    const longer = buildIssue(
      REQUEST,
      withValues({ agentKinds: kinds(kept + 1) }),
      NO_REDACTIONS,
    );
    expect(longer.text.length).toBeLessThanOrEqual(2000);
    const tooLong = buildIssue(
      REQUEST,
      withValues({ agentKinds: kinds(kept) }),
      NO_REDACTIONS,
    );
    expect(tooLong.text).toBe(issue.text);
  });

  test("the address limit also cuts, when the text limit holds", () => {
    const encodedHeavy = Array.from({ length: 80 }, (_, index) => `é${index}é`);
    const issue = buildIssue(
      REQUEST,
      withValues({ agentKinds: encodedHeavy }),
      NO_REDACTIONS,
    );
    expect(issue.text.length).toBeLessThanOrEqual(2000);
    expect(issue.address.length).toBeLessThanOrEqual(8000);
  });

  test("the fixed parts survive the hardest cut", () => {
    const issue = buildIssue(
      SCENE_REQUEST,
      withValues({ agentKinds: kinds(1000) }),
      NO_REDACTIONS,
    );
    for (const fixed of [
      "### Context",
      "### Details",
      "### Checklist",
      "Reason: too slow",
      "- [ ] Steps tried",
      "- [ ] Expected result",
      "- [ ] Actual result",
    ]) {
      expect(issue.body).toContain(fixed);
    }
  });
});
