// SPDX-License-Identifier: AGPL-3.0-or-later

export const AGENT_TABS = ["terminal", "details", "settings", "files"] as const;
export type AgentTab = (typeof AGENT_TABS)[number];
export const DEFAULT_AGENT_TAB: AgentTab = "terminal";

/** The stored views that open the Organization view: it replaced the Agents
 * view (once called `panel`) and the Team view (0040 D10). */
const ORGANIZATION_ALIASES: readonly string[] = [
  "organization",
  "agents",
  "panel",
  "team",
];

export const SCENE_CHECK_RESULTS = ["available", "unavailable"] as const;
export type SceneCheckResult = (typeof SCENE_CHECK_RESULTS)[number];
export const SCENE_CHECK_FAILURES = ["cannot_start", "too_slow"] as const;
export type SceneCheckFailure = (typeof SCENE_CHECK_FAILURES)[number];

/** The stored result of the scene's speed check on this computer (0051/FR-006). */
export interface SceneCheck {
  result: SceneCheckResult;
  /** Why the check failed; null when it passed. */
  reason: SceneCheckFailure | null;
  /** The app version that ran the check; another version checks again. */
  app_version: string;
}

/** The last view the app restores from (FR-008, D6). */
export interface LastView {
  /** The chosen project id, or null for "All projects". */
  project: string | null;
  /** The selected agent id, or none. */
  agent: string | null;
  /** Whether that agent's terminal was open. */
  terminal_open: boolean;
  /** The last of Office and Organization that was shown (0031 D7). */
  view: "office" | "organization";
  /** The tab of the agent region. `terminal_open` is true when it is the terminal, so an older app still restores a terminal. */
  agent_tab: AgentTab;
  /** The speed check result, or null when the scene was never checked. */
  scene_check: SceneCheck | null;
  /** The order of the view tabs the person set, or null (0082/FR-007). */
  tab_order: string[] | null;
}

/** Parses the stored text. Anything that is not the documented shape is
 * ignored, so the app falls back to its default view (D6). A missing or
 * unknown `view` means Office, the old `scene` means Office, and the old
 * `panel`, `agents`, and `team` mean Organization (0040 D10). A missing or
 * unknown `agent_tab` means the terminal. A malformed `scene_check` means not
 * checked (0051 data model). An `office_style` that an earlier version stored
 * is ignored, so the next store drops it (0070/FR-001). A `tab_order` that is
 * not a list of texts means none (0082/FR-007). */
export function parseLastView(text: unknown): LastView | null {
  if (typeof text !== "string" || text === "") return null;
  let view: unknown;
  try {
    view = JSON.parse(text);
  } catch {
    return null;
  }
  if (typeof view !== "object" || view === null) return null;
  const fields = view as Record<string, unknown>;
  const project = fields.project;
  const agent = fields.agent;
  if (
    !(project === null || typeof project === "string") ||
    !(agent === null || typeof agent === "string") ||
    typeof fields.terminal_open !== "boolean"
  ) {
    return null;
  }
  return {
    project,
    agent,
    terminal_open: fields.terminal_open,
    view: ORGANIZATION_ALIASES.includes(String(fields.view))
      ? "organization"
      : "office",
    agent_tab:
      AGENT_TABS.find((tab) => tab === fields.agent_tab) ?? DEFAULT_AGENT_TAB,
    scene_check: parseSceneCheck(fields.scene_check),
    tab_order: parseTabOrder(fields.tab_order),
  };
}

// An entry that is not a text is skipped like an unknown name, so one bad
// entry does not lose the rest of the order (0082/FR-007).
function parseTabOrder(value: unknown): string[] | null {
  if (!Array.isArray(value)) return null;
  return value.filter((name): name is string => typeof name === "string");
}

function parseSceneCheck(value: unknown): SceneCheck | null {
  if (typeof value !== "object" || value === null) return null;
  const fields = value as Record<string, unknown>;
  const result = SCENE_CHECK_RESULTS.find((known) => known === fields.result);
  const reason =
    fields.reason === null
      ? null
      : SCENE_CHECK_FAILURES.find((known) => known === fields.reason);
  if (
    result === undefined ||
    reason === undefined ||
    typeof fields.app_version !== "string" ||
    fields.app_version === "" ||
    (result === "available") !== (reason === null)
  ) {
    return null;
  }
  return { result, reason, app_version: fields.app_version };
}

/** The stored check result when it was made by this app version, else null:
 * a check of another version, or none, means the scene is not checked yet. */
export function currentSceneCheck(
  check: SceneCheck | null,
  appVersion: string,
): SceneCheck | null {
  return check?.app_version === appVersion ? check : null;
}

/** How the restore treats the stored agent (US3 scenario 2, edge cases). */
export type AgentOutcome =
  { kind: "present"; agentId: string } | { kind: "missing" } | { kind: "none" };

/** The restore's plan for one stored view, against the office as it is now. */
export function resolveLastView(
  view: LastView,
  projectIds: readonly string[],
  agentIds: readonly string[],
): { choice: string | null; agent: AgentOutcome } {
  const projectExists =
    view.project !== null && projectIds.includes(view.project);
  const choice = projectExists ? view.project : null;
  if (view.agent === null) return { choice, agent: { kind: "none" } };
  return {
    choice,
    agent: agentIds.includes(view.agent)
      ? { kind: "present", agentId: view.agent }
      : { kind: "missing" },
  };
}
