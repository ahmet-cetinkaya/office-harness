// SPDX-License-Identifier: AGPL-3.0-or-later

import type { AppShortcut } from "../core/shortcuts";

export interface StatusHint {
  keys: string;
  action: string;
}

const ACTION_TEXT: Record<Exclude<AppShortcut["kind"], "agent">, string> = {
  switcher: "Switch agent",
  jump: "Next that needs you",
  office_hold: "Hold the office",
};

function agentHint(entries: readonly AppShortcut[]): StatusHint[] {
  const first = entries[0];
  const last = entries[entries.length - 1];
  if (first === undefined || last === undefined) return [];
  if (first === last) {
    return [{ keys: first.label, action: `Open agent ${first.position}` }];
  }
  return [
    {
      keys: `${first.label} to ${last.label}`,
      action: `Open agent ${first.position} to ${last.position}`,
    },
  ];
}

/**
 * The status bar's shortcut hints: one for each shortcut of the table that
 * exists and is bound, with the keys it has now (0031/FR-006). A key that is
 * not in the table gets no hint, and the jump has none while the focus
 * shortcut holds its key (0008 D6).
 */
export function statusHints(
  table: readonly AppShortcut[],
  isJumpUnbound: boolean,
): StatusHint[] {
  const others = table.flatMap((entry): StatusHint[] => {
    if (entry.kind === "agent") return [];
    if (entry.kind === "jump" && isJumpUnbound) return [];
    return [{ keys: entry.label, action: ACTION_TEXT[entry.kind] }];
  });
  const agents = agentHint(table.filter((entry) => entry.kind === "agent"));
  return [...agents, ...others];
}
