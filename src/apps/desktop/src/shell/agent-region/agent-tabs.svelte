<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script module lang="ts">
  import type { AgentTab } from "../../modules/notification";

  export const AGENT_TABPANEL_ID = "agent-tabpanel";
  export const agentTabId = (name: AgentTab): string => `agent-tab-${name}`;
</script>

<script lang="ts">
  import TabStrip from "$shared/ui/tab-strip.svelte";
  import { AGENT_TABS } from "../../modules/notification";
  import { TAB_LABELS } from "./agent-region-model";

  interface Props {
    tab: AgentTab;
    /** The parts that the agent has; an archived agent has fewer (0044). */
    tabs?: readonly AgentTab[];
    /** The user asks for a part; the owner may ask before it shows. */
    onshow: (tab: AgentTab) => void;
  }

  let { tab, tabs = AGENT_TABS, onshow }: Props = $props();
</script>

<TabStrip
  label="Agent parts"
  {tab}
  {tabs}
  labels={TAB_LABELS}
  tabId={agentTabId}
  panelId={AGENT_TABPANEL_ID}
  {onshow}
/>
