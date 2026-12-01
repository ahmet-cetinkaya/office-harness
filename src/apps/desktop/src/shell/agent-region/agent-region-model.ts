// SPDX-License-Identifier: AGPL-3.0-or-later

import type { Agent } from "../../modules/agent";
import { AGENT_TABS, type AgentTab } from "../../modules/notification";

/** What the agent region shows: nothing chosen, an agent, or a gone agent. */
export type RegionView =
  | { kind: "empty" }
  | { kind: "selected"; agent: Agent }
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

/**
 * The selected agent shows; a remembered agent that left the office was
 * deleted (the office only clears a selection when the agent is gone);
 * otherwise nothing is chosen.
 */
export function regionViewOf(
  agents: readonly Agent[],
  selectedAgentId: string | null,
  shown: ShownAgent | null,
): RegionView {
  const selected = agents.find((agent) => agent.id === selectedAgentId);
  if (selected !== undefined) return { kind: "selected", agent: selected };
  if (shown !== null && !agents.some((agent) => agent.id === shown.id)) {
    return { kind: "deleted", name: shown.name };
  }
  return { kind: "empty" };
}

/** The tab that an arrow, Home, or End key moves to, or null for other keys. */
export function tabAfterKey(tab: AgentTab, key: string): AgentTab | null {
  const index = AGENT_TABS.indexOf(tab);
  const last = AGENT_TABS.length - 1;
  const targets: Record<string, number> = {
    ArrowRight: index === last ? 0 : index + 1,
    ArrowLeft: index === 0 ? last : index - 1,
    Home: 0,
    End: last,
  };
  const target = targets[key];
  return target === undefined ? null : AGENT_TABS[target];
}

/** The program of a command line: its first word without the folder. */
export function programOf(command: string): string {
  const firstWord = command.trim().split(/\s+/)[0] ?? "";
  return firstWord.split(/[\\/]/).pop() ?? firstWord;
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
