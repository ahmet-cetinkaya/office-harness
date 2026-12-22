// SPDX-License-Identifier: AGPL-3.0-or-later

import type { Reference } from "../models/reference";

export interface SendConfirmationDeps {
  /** Checks the references and tells the ids that changed. */
  check: (
    agentId: string,
    references: readonly Reference[],
  ) => Promise<ReadonlySet<string>>;
  /** Puts the references of the agent's tray in the queue, as taken. */
  send: (agentId: string) => Promise<void>;
  /** Tells how many references wait for the person's answer, or null when none. */
  onchange: (agentId: string, staleCount: number | null) => void;
}

/**
 * Send with a check first: it sends at once when no reference changed, and
 * otherwise waits for Confirm, and sends nothing on Cancel (0091/FR-009).
 */
export function createSendConfirmation(deps: SendConfirmationDeps) {
  const checking = new Set<string>();
  const asking = new Set<string>();

  return {
    async request(
      agentId: string,
      references: readonly Reference[],
    ): Promise<void> {
      if (checking.has(agentId) || asking.has(agentId)) return;
      checking.add(agentId);
      try {
        const staleIds = await deps.check(agentId, references);
        if (staleIds.size === 0) {
          await deps.send(agentId);
          return;
        }
        asking.add(agentId);
        deps.onchange(agentId, staleIds.size);
      } finally {
        checking.delete(agentId);
      }
    },

    async confirm(agentId: string): Promise<void> {
      if (!asking.delete(agentId)) return;
      deps.onchange(agentId, null);
      await deps.send(agentId);
    },

    cancel(agentId: string): void {
      if (!asking.delete(agentId)) return;
      deps.onchange(agentId, null);
    },
  };
}
