<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { ConfirmDialog, isActive, type Agent } from "../../modules/agent";
  import { FileBrowser } from "../../modules/files";
  import type { FailureText, Hold } from "../../modules/hold";
  import type { NeedsYouRow } from "../../modules/needs-you";
  import { AGENT_TABS, type AgentTab } from "../../modules/notification";
  import {
    hierarchyText,
    projectNameOf,
    type AgentHierarchy,
    type PanelStore,
  } from "../../modules/panel";
  import { TerminalView } from "../../modules/terminal";
  import { programOf, TAB_LABELS, tabAfterKey } from "./agent-region-model";
  import AgentHeader from "./agent-header.svelte";
  import DetailsTab from "./details-tab.svelte";
  import NeedsYouBanner from "./needs-you-banner.svelte";
  import SettingsTab from "./settings-tab.svelte";

  interface Props {
    store: PanelStore;
    agent: Agent;
    tab: AgentTab;
    /** False after a selection without opening: focus stays where it is. */
    shouldFocusTerminal: boolean;
    onshowtab: (tab: AgentTab) => void;
    /** The hold on this agent, or null. */
    hold: Hold | null;
    hierarchy: AgentHierarchy;
    /** The agent's Needs you item as a row, or null. */
    needsYouRow: NeedsYouRow | null;
  }

  let {
    store,
    agent,
    tab,
    shouldFocusTerminal,
    onshowtab,
    hold,
    hierarchy,
    needsYouRow,
  }: Props = $props();

  const NO_PROJECT_TEXT = "none";
  const NO_ROLE_TEXT = "no role";
  const PROJECT_FOLDER_TEXT = "the project folder";
  /** Program, project, and role and parent: the line items before the folder. */
  const SUBLINE_ITEMS = 3;

  const office = $derived(store.office.snapshot);
  const isRunning = $derived(isActive(agent.status));
  const lineItems = $derived([
    { label: "Program", text: programOf(agent.command) },
    {
      label: "Project",
      text: projectNameOf(agent, office.projects) ?? NO_PROJECT_TEXT,
    },
    {
      label: "Role and parent",
      text: hierarchyText(hierarchy) || NO_ROLE_TEXT,
    },
    {
      label: "Working folder",
      text: agent.working_folder ?? PROJECT_FOLDER_TEXT,
    },
  ]);

  const subline = $derived(
    lineItems
      .slice(0, SUBLINE_ITEMS)
      .map((item) => item.text)
      .join(" · "),
  );

  let tabList = $state<HTMLElement | null>(null);
  let isSettingsDirty = $state(false);
  /** The tab the user asked for while the Settings changes wait on a answer. */
  let pendingTab = $state<AgentTab | null>(null);
  /** The server's refusal of the last hold or release, for this agent. */
  let holdFailure = $state<FailureText>(null);

  const tabId = (name: AgentTab) => `agent-tab-${name}`;
  const PANEL_ID = "agent-tabpanel";

  function showTab(next: AgentTab): void {
    if (next === tab) return;
    if (tab === "settings" && isSettingsDirty) {
      pendingTab = next;
      return;
    }
    onshowtab(next);
  }

  function discardChanges(): void {
    if (pendingTab === null) return;
    const next = pendingTab;
    pendingTab = null;
    isSettingsDirty = false;
    onshowtab(next);
  }

  function onkeydown(event: KeyboardEvent): void {
    const next = tabAfterKey(tab, event.key);
    if (next === null) return;
    event.preventDefault();
    showTab(next);
    tabList?.querySelector<HTMLElement>(`#${tabId(next)}`)?.focus();
  }

  async function showHoldResult(request: Promise<FailureText>): Promise<void> {
    holdFailure = await request;
  }
</script>

<div class="flex h-full min-h-0 flex-col gap-3">
  <AgentHeader
    {agent}
    isStopping={office.stoppingAgentIds.has(agent.id)}
    isBusy={office.isBusy}
    isOnHold={hold !== null}
    {holdFailure}
    {subline}
    onhold={() => void showHoldResult(store.hold.holdAgent(agent.id))}
    onrelease={() => void showHoldResult(store.hold.releaseAgent(agent.id))}
    onstop={() => void store.office.controller.stopAgent(agent.id)}
  />
  {#if needsYouRow !== null}
    <NeedsYouBanner row={needsYouRow} ondismiss={store.needsYou.dismiss} />
  {/if}

  <div
    bind:this={tabList}
    role="tablist"
    aria-label="Agent parts"
    class="flex max-w-full flex-wrap gap-0.5 self-start rounded-lg border border-hair bg-s1 p-0.5"
  >
    {#each AGENT_TABS as name (name)}
      <button
        type="button"
        role="tab"
        id={tabId(name)}
        aria-selected={tab === name}
        aria-controls={PANEL_ID}
        tabindex={tab === name ? 0 : -1}
        class="min-h-11 rounded-md px-4 text-sm font-medium text-mut hover:text-fg aria-selected:bg-s2 aria-selected:font-semibold aria-selected:text-fg aria-selected:ring-1 aria-selected:ring-line"
        onclick={() => showTab(name)}
        {onkeydown}
      >
        {TAB_LABELS[name]}
      </button>
    {/each}
  </div>

  <div
    role="tabpanel"
    id={PANEL_ID}
    aria-labelledby={tabId(tab)}
    class="flex min-h-0 flex-1 flex-col gap-4 overflow-y-auto"
  >
    {#if tab === "terminal"}
      {#key isRunning}
        <TerminalView
          client={store.office.client}
          agentId={agent.id}
          agentName={agent.name}
          {isRunning}
          status={agent.status}
          sleep={store.sleep}
          shouldFocus={shouldFocusTerminal}
        />
      {/key}
    {:else if tab === "details"}
      <DetailsTab {store} {agent} {hold} summary={lineItems} />
    {:else if tab === "settings"}
      <!-- Keyed so a switch to another agent starts the tab's state afresh. -->
      {#key agent.id}
        <SettingsTab {store} {agent} bind:isDirty={isSettingsDirty} />
      {/key}
    {:else}
      <FileBrowser client={store.office.client} agentId={agent.id} />
    {/if}
  </div>
</div>

{#if pendingTab !== null}
  <ConfirmDialog
    text={{
      title: "Discard changes?",
      body: `The settings of ${agent.name} have changes that are not saved.`,
      confirmLabel: "Discard changes",
      isDestructive: true,
    }}
    onconfirm={discardChanges}
    oncancel={() => (pendingTab = null)}
  />
{/if}
