// SPDX-License-Identifier: AGPL-3.0-or-later

import type { AgentTab } from "../../modules/notification";

/** The context key under which the window offers the top bar's part switch. */
export const AGENT_TABS_HOST = Symbol("agent tabs host");

/** The selected agent's part switch: the tab that shows and how to ask for one. */
export interface AgentTabsControl {
  readonly tab: AgentTab;
  /** The parts that the agent has. */
  readonly tabs: readonly AgentTab[];
  readonly onshow: (tab: AgentTab) => void;
}

/**
 * Where the selected agent's part switch shows: in the window's top bar,
 * above the agent region (0031 Design), or in the region itself when the
 * window shows one region at a time (0033/FR-004). The agent region owns the
 * tab state, so it hands the window a control instead of the markup.
 */
export interface AgentTabsHost {
  readonly isInTopBar: boolean;
  show: (control: AgentTabsControl) => void;
  /** Takes the switch away only if it is still the one that was shown. */
  hide: (control: AgentTabsControl) => void;
}
