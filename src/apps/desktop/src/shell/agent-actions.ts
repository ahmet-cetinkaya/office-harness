// SPDX-License-Identifier: AGPL-3.0-or-later

import type { AgentTab } from "../modules/notification";
import type { Origin, WindowState } from "./window-state";

export interface AgentActionsHost {
  window: {
    readonly state: WindowState;
    openAgent: (agentId: string, origin: Origin | null) => void;
    selectAgent: (agentId: string) => void;
    showAgentTab: (tab: AgentTab) => void;
  };
  /**
   * Takes the agent at the top of Needs you, or null when there is none
   * (the list then says so). The item leaves the list at once.
   */
  takeNextThatNeedsYou: () => string | null;
  /** Loads the agent's details in the office store. */
  selectInOffice: (agentId: string) => void;
  /** Marks the agent's notifications read; the server then drops its item. */
  readNotifications: (agentId: string) => Promise<void>;
  /**
   * Runs once the agent region shows the opened agent: focuses its terminal
   * or heading, and shows its row or desk in the middle view.
   */
  showOpened: (agentId: string, wasTerminalShown: boolean) => Promise<void>;
}

/**
 * The ways to put an agent in the agent region (0031 D8). Opening reads the
 * agent's notifications, which removes its Needs you item; selecting and
 * leaving the item alone is the one difference.
 */
export function createAgentActions(host: AgentActionsHost) {
  /** Shows the agent's terminal with focus; the middle view stays. */
  function open(agentId: string, origin: Origin | null = null): void {
    const { selectedAgentId, agentTab } = host.window.state;
    const wasTerminalShown =
      selectedAgentId === agentId && agentTab === "terminal";
    host.window.openAgent(agentId, origin);
    host.selectInOffice(agentId);
    void host.readNotifications(agentId);
    void host.showOpened(agentId, wasTerminalShown);
  }

  /** The jump and "Next that needs you": opens the top agent, if any. */
  function openNextThatNeedsYou(): void {
    const agentId = host.takeNextThatNeedsYou();
    if (agentId !== null) open(agentId);
  }

  /** Shows the agent on the tab that shows; focus and its item stay. */
  function select(agentId: string): void {
    host.window.selectAgent(agentId);
    host.selectInOffice(agentId);
  }

  /** Shows a tab of the selected agent; the Terminal tab reads its item away. */
  function showTab(tab: AgentTab): void {
    host.window.showAgentTab(tab);
    const { selectedAgentId } = host.window.state;
    if (tab === "terminal" && selectedAgentId !== null) {
      void host.readNotifications(selectedAgentId);
    }
  }

  return { open, openNextThatNeedsYou, select, showTab };
}

export type AgentActions = ReturnType<typeof createAgentActions>;
