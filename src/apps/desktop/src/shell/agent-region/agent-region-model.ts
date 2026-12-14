// SPDX-License-Identifier: AGPL-3.0-or-later

import type { Agent, ArchivedAgent } from "../../modules/agent";
import { AGENT_TABS, type AgentTab } from "../../modules/notification";

/** What the agent region shows: nothing chosen, an active or an archived agent, or a gone agent. */
export type RegionView =
  | { kind: "empty" }
  | { kind: "selected"; agent: Agent }
  | { kind: "archived"; agent: ArchivedAgent }
  | { kind: "deleted"; name: string };

/** The agent the region showed last, kept so its deletion can be told. */
export interface ShownAgent {
  id: string;
  name: string;
}

export const TAB_LABELS: Record<AgentTab, string> = {
  terminal: "Terminal",
  details: "Details",
  settings: "Settings",
  files: "Files",
};

/** The parts of an archived agent: it has no settings and no files to edit (0044/FR-005). */
export const ARCHIVED_AGENT_TABS: readonly AgentTab[] = ["terminal", "details"];

/** The tab an archived agent shows for the tab that was open; Details when that part is gone. */
export function archivedTabOf(tab: AgentTab): AgentTab {
  return ARCHIVED_AGENT_TABS.includes(tab) ? tab : "details";
}

/**
 * The selected agent shows, active or archived; a remembered agent that left
 * the office was deleted (the office only clears a selection when the agent
 * is gone); otherwise nothing is chosen.
 */
export function regionViewOf(
  agents: readonly Agent[],
  archivedAgents: readonly ArchivedAgent[],
  selectedAgentId: string | null,
  shown: ShownAgent | null,
): RegionView {
  const selected = agents.find((agent) => agent.id === selectedAgentId);
  if (selected !== undefined) return { kind: "selected", agent: selected };
  const archived = archivedAgents.find((agent) => agent.id === selectedAgentId);
  if (archived !== undefined) return { kind: "archived", agent: archived };
  const isShownKnown = [...agents, ...archivedAgents].some(
    (agent) => agent.id === shown?.id,
  );
  if (shown !== null && !isShownKnown) {
    return { kind: "deleted", name: shown.name };
  }
  return { kind: "empty" };
}

/** The tab that an arrow, Home, or End key moves to, or null for other keys. */
export function tabAfterKey(
  tab: AgentTab,
  key: string,
  tabs: readonly AgentTab[] = AGENT_TABS,
): AgentTab | null {
  const index = tabs.indexOf(tab);
  const last = tabs.length - 1;
  const targets: Record<string, number> = {
    ArrowRight: index === last ? 0 : index + 1,
    ArrowLeft: index === 0 ? last : index - 1,
    Home: 0,
    End: last,
  };
  const target = targets[key];
  return target === undefined ? null : tabs[target];
}

const CUT_SIGN = "\u2026";

export const LINE_TEXT_LIMIT = 48;

/** A line item cut to the limit; the full text stays for assistive technology. */
export interface LineText {
  shown: string;
  full: string;
  isCut: boolean;
}

export function cutText(
  full: string,
  limit: number = LINE_TEXT_LIMIT,
): LineText {
  if (full.length <= limit) return { shown: full, full, isCut: false };
  return {
    shown: `${full.slice(0, limit - 1)}${CUT_SIGN}`,
    full,
    isCut: true,
  };
}
