<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script module lang="ts">
  import type { AgentTab } from "../../modules/notification";

  export const AGENT_TABPANEL_ID = "agent-tabpanel";
  export const agentTabId = (name: AgentTab): string => `agent-tab-${name}`;
</script>

<script lang="ts">
  import { AGENT_TABS } from "../../modules/notification";
  import { TAB_LABELS, tabAfterKey } from "./agent-region-model";

  interface Props {
    tab: AgentTab;
    /** The parts that the agent has; an archived agent has fewer (0044). */
    tabs?: readonly AgentTab[];
    /** The user asks for a part; the owner may ask before it shows. */
    onshow: (tab: AgentTab) => void;
  }

  let { tab, tabs = AGENT_TABS, onshow }: Props = $props();

  let list = $state<HTMLElement | null>(null);

  function onkeydown(event: KeyboardEvent): void {
    const next = tabAfterKey(tab, event.key, tabs);
    if (next === null) return;
    event.preventDefault();
    onshow(next);
    list?.querySelector<HTMLElement>(`#${agentTabId(next)}`)?.focus();
  }
</script>

<!-- The 22 px tabs of the mockup keep a 24 px target through the pseudo
  element (WCAG 2.5.8). -->
<div
  bind:this={list}
  role="tablist"
  aria-label="Agent parts"
  class="flex max-w-full gap-0.5 rounded-[7px] border border-hair bg-s1 p-0.5"
>
  {#each tabs as name (name)}
    <button
      type="button"
      role="tab"
      id={agentTabId(name)}
      aria-selected={tab === name}
      aria-controls={AGENT_TABPANEL_ID}
      tabindex={tab === name ? 0 : -1}
      class="relative h-[22px] rounded-[5px] px-2.5 text-[12.5px] text-mut after:absolute after:-inset-y-px after:inset-x-0 hover:text-fg aria-selected:bg-s2 aria-selected:text-fg"
      onclick={() => onshow(name)}
      {onkeydown}
    >
      {TAB_LABELS[name]}
    </button>
  {/each}
</div>
