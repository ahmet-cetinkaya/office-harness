// SPDX-License-Identifier: AGPL-3.0-or-later

import { tick } from "svelte";

const AGENT_HEADING = "#agent-heading";
const TERMINAL_INPUT = "textarea";
const MIDDLE_REGION = "main";

/**
 * What the user sees after opening an agent (0031/FR-004): the agent's row or
 * desk in the middle view comes into view, and keyboard focus goes to the
 * terminal. A terminal that mounts focuses itself once it is attached; one
 * that already shows needs the focus here. An agent that is not running has
 * no typing, so focus goes to the heading of the agent region, which names
 * the agent (0008 FR-007 note).
 */
export function createShowOpenedAgent(
  agentRegion: () => HTMLElement | null,
  isRunning: (agentId: string) => boolean,
) {
  return async function showOpened(
    agentId: string,
    wasTerminalShown: boolean,
  ): Promise<void> {
    await tick();
    document
      .querySelector(
        `${MIDDLE_REGION} [data-agent-id="${CSS.escape(agentId)}"]`,
      )
      ?.scrollIntoView({ block: "nearest" });
    if (!isRunning(agentId)) {
      agentRegion()?.querySelector<HTMLElement>(AGENT_HEADING)?.focus();
    } else if (wasTerminalShown) {
      agentRegion()?.querySelector<HTMLElement>(TERMINAL_INPUT)?.focus();
    }
  };
}
