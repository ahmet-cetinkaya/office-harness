// SPDX-License-Identifier: AGPL-3.0-or-later

import type { AgentTab } from "../modules/notification";
import type { Origin, WindowState } from "./window-state";

export interface AgentActionsHost {
  /** Runs `then` once the card page is closed, or at once when none shows. */
  leaveCardPage: (then: () => void) => void;
  window: {
    readonly state: WindowState;
    openAgent: (agentId: string, origin: Origin | null) => void;
    selectAgent: (agentId: string) => void;
    showAgentTab: (tab: AgentTab) => void;
  };
  /**
   * Runs `leave`, which takes the Settings tab away. With unsaved settings it
   * runs only once the person agrees to discard them.
   */
  leaveSettings: (leave: () => void) => void;
  /** Whether Needs you has an agent to take. */
  hasNextThatNeedsYou: () => boolean;
  /**
   * Takes the agent at the top of Needs you, or null when there is none
   * (the list then says so). The item leaves the list at once.
   */
  takeNextThatNeedsYou: () => string | null;
  /** Loads the agent's details in the office store. */
  selectInOffice: (agentId: string) => void;
  /**
   * Marks the agent's notifications read; the server then drops its item,
   * except one with a report when `keepItem` is true (0107).
   */
  readNotifications: (agentId: string, keepItem?: boolean) => Promise<void>;
  /** Runs `then` once the window has the focus, or at once when it has it. */
  whenWindowFocused: (then: () => void) => void;
  /**
   * Runs once the agent region shows the opened agent: focuses its terminal
   * or heading, and shows its row or desk in the middle view.
   */
  showOpened: (agentId: string, wasTerminalShown: boolean) => Promise<void>;
}

/**
 * The ways to put an agent in the agent region (0031 D8). Opening reads the
 * agent's notifications, which removes its Needs you item; selecting and
 * leaving the item alone is the one difference. Each of them is a person's
 * act, so it asks before unsaved settings go; a restore, a deletion, and an
 * archive change the window state themselves and never wait for an answer.
 */
export function createAgentActions(host: AgentActionsHost) {
  /** Shows the agent's terminal with focus; the middle view stays. */
  function open(agentId: string, origin: Origin | null = null): void {
    openAsking(agentId, origin, false);
  }

  /** "Open terminal" of a Needs you detail: a report item stays (0107). */
  function look(agentId: string, origin: Origin | null = null): void {
    openAsking(agentId, origin, true);
  }

  /**
   * A click on a system notification. The window may stay behind the others,
   * so the agent counts as seen only once the window has the focus (0111).
   */
  function openFromNotification(agentId: string): void {
    host.leaveCardPage(() =>
      host.leaveSettings(() => {
        showAgent(agentId, null);
        host.whenWindowFocused(() => {
          const { selectedAgentId, agentTab } = host.window.state;
          if (selectedAgentId === agentId && agentTab === "terminal") {
            void host.readNotifications(agentId);
          }
        });
      }),
    );
  }

  function openAsking(
    agentId: string,
    origin: Origin | null,
    keepItem: boolean,
  ): void {
    host.leaveCardPage(() =>
      host.leaveSettings(() => openNow(agentId, origin, keepItem)),
    );
  }

  function openNow(
    agentId: string,
    origin: Origin | null,
    keepItem = false,
  ): void {
    showAgent(agentId, origin);
    void host.readNotifications(agentId, keepItem);
  }

  function showAgent(agentId: string, origin: Origin | null): void {
    const { selectedAgentId, agentTab } = host.window.state;
    const wasTerminalShown =
      selectedAgentId === agentId && agentTab === "terminal";
    host.window.openAgent(agentId, origin);
    host.selectInOffice(agentId);
    void host.showOpened(agentId, wasTerminalShown);
  }

  /** The jump and "Next that needs you": opens the top agent, if any. */
  function openNextThatNeedsYou(): void {
    // With no item nothing opens, so nothing is left and nothing is asked.
    if (!host.hasNextThatNeedsYou()) return takeAndOpenNext();
    // The questions come before the take, so that keeping the text or the
    // settings keeps the item.
    host.leaveCardPage(() => host.leaveSettings(takeAndOpenNext));
  }

  function takeAndOpenNext(): void {
    const agentId = host.takeNextThatNeedsYou();
    if (agentId !== null) openNow(agentId, null);
  }

  /** Shows the agent on the tab that shows; focus and its item stay. */
  function select(agentId: string): void {
    if (agentId === host.window.state.selectedAgentId) selectNow(agentId);
    else host.leaveSettings(() => selectNow(agentId));
  }

  function selectNow(agentId: string): void {
    host.window.selectAgent(agentId);
    host.selectInOffice(agentId);
  }

  /** Shows a tab of the selected agent; the Terminal tab reads its notifications. */
  function showTab(tab: AgentTab): void {
    host.window.showAgentTab(tab);
    const { selectedAgentId } = host.window.state;
    if (tab === "terminal" && selectedAgentId !== null) {
      void host.readNotifications(selectedAgentId, true);
    }
  }

  return {
    open,
    look,
    openFromNotification,
    openNextThatNeedsYou,
    select,
    showTab,
  };
}

export type AgentActions = ReturnType<typeof createAgentActions>;
