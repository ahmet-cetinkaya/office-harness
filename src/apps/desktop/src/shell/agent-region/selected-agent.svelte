<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import FailureMessage from "$shared/ui/failure-message.svelte";
  import { keepFocusFrom } from "$shared/ui/lost-focus";
  import {
    ConfirmDialog,
    isActive,
    programOf,
    type Agent,
  } from "../../modules/agent";
  import { failedStartReason } from "../../modules/audit";
  import { ArchiveDialog } from "../../modules/organization";
  import type { FailureText, Hold } from "../../modules/hold";
  import type { NeedsYouRow } from "../../modules/needs-you";
  import { AGENT_TABS, type AgentTab } from "../../modules/notification";
  import {
    roleText,
    SubtreeActionDialog,
    type HierarchyController,
    type SubtreeActionResult,
  } from "../../modules/hierarchy";
  import {
    hierarchyText,
    offersKeepAwakeSwitch,
    projectNameOf,
    type AgentHierarchy,
    type PanelStore,
  } from "../../modules/panel";
  import { TerminalView } from "../../modules/terminal";
  import { TrayBar, TrayList, type TrayStore } from "../../modules/references";
  import { getContext, tick, untrack } from "svelte";
  import AgentHeader from "./agent-header.svelte";
  import AgentTabs, {
    agentTabId,
    AGENT_TABPANEL_ID,
  } from "./agent-tabs.svelte";
  import {
    AGENT_TABS_HOST,
    type AgentTabsControl,
    type AgentTabsHost,
  } from "./agent-tabs-host";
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
    hierarchyController: HierarchyController;
    /** True while agents sit below this one: its stop and delete then ask
     * about them (0002/FR-006, FR-007). */
    hasDescendants: boolean;
    /** The agent's Needs you item as a row, or null. */
    needsYouRow: NeedsYouRow | null;
    /** Opens the workspace tab of this agent in the window (0091). */
    onopenworkspace: () => void;
    /** The trays of the window; this agent's tray shows while it holds a reference (0091/FR-006). */
    trays: TrayStore;
    /** Says whether the Settings tab has changes that are not saved. The
     * window state drops them when a team, a project, or a deletion takes
     * this agent's place, so leaving says nothing here. */
    onunsavedsettings: (hasUnsavedSettings: boolean) => void;
    /** Says a text for the window's live region to speak. */
    onannounce: (text: string) => void;
  }

  let {
    store,
    agent,
    tab,
    shouldFocusTerminal,
    onshowtab,
    hold,
    hierarchy,
    hierarchyController,
    hasDescendants,
    needsYouRow,
    onopenworkspace,
    trays,
    onunsavedsettings,
    onannounce,
  }: Props = $props();

  let needsYouBanner = $state<HTMLElement | null>(null);
  // The line goes with its item, also when the person dismisses it there.
  $effect.pre(() => {
    void needsYouRow;
    void keepFocusFrom(needsYouBanner, () =>
      document.querySelector<HTMLElement>("#agent-heading"),
    );
  });

  let isSettingsDirty = $state(false);
  $effect(() => {
    const isDirty = isSettingsDirty;
    untrack(() => onunsavedsettings(isDirty));
  });

  const TRAY_LIST_ID = "reference-tray-list";
  let isTrayOpen = $state(false);
  const referenceCount = $derived(trays.trayOf(agent.id).length);
  let tray = $state<HTMLElement | null>(null);

  // A sent message empties the tray, which then goes. The focus that was in it
  // moves to the agent's heading, not to the top of the window.
  $effect.pre(() => {
    if (referenceCount > 0) return;
    if (!untrack(() => tray)?.contains(document.activeElement)) return;
    void tick().then(() => {
      if (document.activeElement !== document.body) return;
      document.querySelector<HTMLElement>("#agent-heading")?.focus();
    });
  });

  const NO_PROJECT_TEXT = "none";
  const NO_ROLE_TEXT = "no role";
  const TEMP_ROLE_TEXT = "temp";
  const PROJECT_FOLDER_TEXT = "the project folder";

  const office = $derived(store.office.snapshot);
  const isRunning = $derived(isActive(agent.status));
  const roleName = $derived(
    agent.temp
      ? TEMP_ROLE_TEXT
      : hierarchy.role === null
        ? NO_ROLE_TEXT
        : roleText(hierarchy.role),
  );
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

  const tabsHost = getContext<AgentTabsHost | undefined>(AGENT_TABS_HOST);
  /** The tab the user asked for while the Settings changes wait on a answer. */
  let pendingTab = $state<AgentTab | null>(null);
  /** The server's refusal of the last hold or release, for this agent. */
  let holdFailure = $state<FailureText>(null);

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

  // The getter keeps the top bar's switch on the tab that shows here.
  const tabsControl: AgentTabsControl = {
    get tab() {
      return tab;
    },
    tabs: AGENT_TABS,
    onshow: showTab,
  };
  $effect(() => {
    if (tabsHost?.isInTopBar !== true) return;
    tabsHost.show(tabsControl);
    return () => tabsHost.hide(tabsControl);
  });

  async function showHoldResult(request: Promise<FailureText>): Promise<void> {
    holdFailure = await request;
  }

  /** The stop or delete question that counts the agents below this one. */
  let subtreeAction = $state<"delete" | "stop" | null>(null);
  /** The server's refusal of the last subtree stop or delete. */
  let subtreeFailure = $state<FailureText>(null);

  /**
   * True when the server holds agents below this one. The window's own tree
   * can lag behind it, so a plain stop or delete asks the server before it
   * goes ahead; a count that cannot be read counts as agents below, and the
   * subtree dialog then says why it could not be read.
   */
  async function hasDescendantsOnServer(): Promise<boolean> {
    try {
      return (await hierarchyController.countDescendants(agent.id)) > 0;
    } catch {
      return true;
    }
  }

  async function stopAgent(): Promise<void> {
    if (hasDescendants || (await hasDescendantsOnServer())) {
      subtreeAction = "stop";
      return;
    }
    await store.office.controller.stopAgent(agent.id);
  }

  function finishSubtreeAction(result: SubtreeActionResult): void {
    if (!result.asksAgain) subtreeAction = null;
    subtreeFailure = result.refusal;
  }

  /** The archive question of this agent, from the Details tab (0044/FR-001). */
  let isArchiving = $state(false);

  function finishArchive(text: string): void {
    isArchiving = false;
    onannounce(text);
  }

  function refuseArchive(message: string): void {
    isArchiving = false;
    subtreeFailure = message;
  }
</script>

<!-- The header and the terminal sit flush with the card's edges, as in the
  mockup; the other tabs keep a padding of their own. -->
<div class="flex min-h-0 flex-1 flex-col">
  <AgentHeader
    {agent}
    isStopping={office.stoppingAgentIds.has(agent.id)}
    isBusy={office.isBusy}
    isOnHold={hold !== null}
    {holdFailure}
    onhold={() => void showHoldResult(store.hold.holdAgent(agent.id))}
    onrelease={() => void showHoldResult(store.hold.releaseAgent(agent.id))}
    asksStopElsewhere={hasDescendants}
    onstop={() => void stopAgent()}
    onopenfiles={onopenworkspace}
  />
  {#if subtreeFailure !== null}
    <div class="px-3 pt-2">
      <FailureMessage
        lead="The request did not go through."
        message={subtreeFailure}
      />
    </div>
  {/if}
  {#if needsYouRow !== null}
    <div bind:this={needsYouBanner} class="contents">
      <NeedsYouBanner row={needsYouRow} ondismiss={store.needsYou.dismiss} />
    </div>
  {/if}
  {#if referenceCount > 0}
    {@const sendQuestion = trays.sendQuestionOf(agent.id)}
    <div bind:this={tray} class="contents">
      <TrayBar
        count={referenceCount}
        isOpen={isTrayOpen}
        listId={TRAY_LIST_ID}
        refusal={trays.refusalOf(agent.id)}
        bind:message={
          () => trays.sendOf(agent.id).message,
          (message) => trays.setMessage(agent.id, message)
        }
        sendBlock={trays.sendBlockOf(agent.id, agent.status)}
        waitingText={trays.waitingTextOf(agent.id)}
        outcome={trays.sendOf(agent.id).outcome}
        ontoggle={() => (isTrayOpen = !isTrayOpen)}
        onsend={() => void trays.send(agent.id)}
      />
      {#if sendQuestion !== null}
        <ConfirmDialog
          text={sendQuestion}
          onconfirm={() => void trays.confirmSend(agent.id)}
          oncancel={() => trays.cancelSend(agent.id)}
        />
      {/if}
      {#if isTrayOpen}
        <TrayList
          id={TRAY_LIST_ID}
          agentId={agent.id}
          agentName={agent.name}
          {trays}
          {onannounce}
        />
      {/if}
    </div>
  {/if}

  {#if tabsHost?.isInTopBar !== true}
    <div class="self-start px-3 pt-3">
      <AgentTabs {tab} onshow={showTab} />
    </div>
  {/if}

  <div
    role="tabpanel"
    id={AGENT_TABPANEL_ID}
    aria-labelledby={agentTabId(tab)}
    class={[
      "flex min-h-0 flex-1 flex-col gap-4 overflow-y-auto",
      tab !== "terminal" && "p-3",
    ]}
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
          failedStartReason={failedStartReason(office.details?.actions ?? [])}
          isBusy={office.isBusy}
          onstart={() => void store.office.controller.startAgent(agent.id)}
        />
      {/key}
    {:else if tab === "details"}
      <DetailsTab
        {store}
        {agent}
        {hold}
        summary={lineItems}
        asksDeleteElsewhere={hasDescendants}
        {hasDescendantsOnServer}
        onasksubtreedelete={() => (subtreeAction = "delete")}
        onarchive={() => (isArchiving = true)}
      />
    {:else if tab === "settings"}
      <!-- Keyed so a switch to another agent starts the tab's state afresh. -->
      {#key agent.id}
        <SettingsTab
          {store}
          {agent}
          hasKeepAwakeSwitch={offersKeepAwakeSwitch(hierarchy)}
          role={roleName}
          bind:isDirty={isSettingsDirty}
        />
      {/key}
    {/if}
  </div>
</div>

{#if subtreeAction !== null}
  <SubtreeActionDialog
    controller={hierarchyController}
    agents={office.agents}
    kind={subtreeAction}
    agentId={agent.id}
    agentName={agent.name}
    onfinish={finishSubtreeAction}
    oncancel={() => (subtreeAction = null)}
  />
{/if}

{#if isArchiving}
  <ArchiveDialog
    controller={hierarchyController}
    agents={office.agents}
    agentId={agent.id}
    agentName={agent.name}
    ondone={finishArchive}
    onrefused={refuseArchive}
    oncancel={() => (isArchiving = false)}
  />
{/if}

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
