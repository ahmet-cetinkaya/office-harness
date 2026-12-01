// SPDX-License-Identifier: AGPL-3.0-or-later

import { shownStatusText, type Agent } from "../modules/agent";

/** The status of each agent by id, to compare with the next snapshot. */
export type KnownStatuses = ReadonlyMap<string, string>;

export function statusesOf(agents: readonly Agent[]): KnownStatuses {
  return new Map(agents.map((agent) => [agent.id, agent.status]));
}

/**
 * One text for each agent whose status differs from the known one, in the
 * order of the agents. An agent the known statuses lack is new, not changed,
 * so it says nothing: the first load and a created agent stay quiet.
 */
export function statusChangeTexts(
  known: KnownStatuses,
  agents: readonly Agent[],
  stoppingAgentIds: ReadonlySet<string>,
): string[] {
  return agents
    .filter((agent) => {
      const before = known.get(agent.id);
      return before !== undefined && before !== agent.status;
    })
    .map(
      (agent) =>
        `${agent.name}, ${shownStatusText(agent, stoppingAgentIds.has(agent.id))}`,
    );
}
