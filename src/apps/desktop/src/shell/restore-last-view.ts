// SPDX-License-Identifier: AGPL-3.0-or-later

import {
  LAST_AGENT_GONE_LEAD,
  LAST_AGENT_GONE_MESSAGE,
} from "../modules/agent";
import { readLastView, resolveLastView } from "../modules/notification";
import type { PanelStore } from "../modules/panel";
import type { WindowStore } from "./window-store.svelte";
import { restoreWindowState } from "./window-state";

/**
 * Applies the stored last view (0003/FR-008, 0031/US4): the project choice,
 * the middle view, the selected agent, and its tab. The shell runs it once,
 * when the office's first load has brought its projects and agents. A stored
 * agent that is gone falls back to no selection and says so. The selected
 * agent's terminal shows at once on the Terminal tab, so only that tab reads
 * its notifications (0003/FR-009).
 */
export async function restoreLastView(
  panel: PanelStore,
  windowStore: WindowStore,
): Promise<void> {
  const stored = await readLastView(panel.client);
  if (stored === null) return;
  const projectIds = panel.office.snapshot.projects.map(({ id }) => id);
  // An archived agent can be the last one that was open (0044/FR-005).
  const { agents, archivedAgents } = panel.office.snapshot;
  const agentIds = [...agents, ...archivedAgents].map(({ id }) => id);
  const plan = resolveLastView(stored, projectIds, agentIds);
  panel.setProjectChoice(plan.choice);
  windowStore.restore(restoreWindowState(stored, projectIds, agentIds));
  if (plan.agent.kind === "missing") {
    panel.office.controller.showNotice(
      LAST_AGENT_GONE_LEAD,
      LAST_AGENT_GONE_MESSAGE,
    );
  } else if (plan.agent.kind === "present") {
    panel.office.controller.select(plan.agent.agentId);
    if (stored.agent_tab === "terminal") {
      void panel.notifications.readAgent(plan.agent.agentId, true);
    }
  }
}
