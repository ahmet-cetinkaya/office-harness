<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<!--
  The agent region of an archived agent (0044/FR-005): the Terminal tab with
  the last stored output and no input, and the Details tab, read only, with
  Restore and Delete permanently. No Start, Wake, Stop, or Continue shows.
-->
<script lang="ts">
  import FailureMessage from "$shared/ui/failure-message.svelte";
  import type { ArchivedAgent } from "../../modules/agent";
  import {
    archivedSubjectOf,
    deletedText,
    SubtreeActionDialog,
    type HierarchyController,
    type SubtreeActionResult,
  } from "../../modules/hierarchy";
  import type { AgentTab } from "../../modules/notification";
  import { archivedPlaceText, RestoreDialog } from "../../modules/organization";
  import { projectNameOf, type PanelStore } from "../../modules/panel";
  import { TerminalView } from "../../modules/terminal";
  import { getContext } from "svelte";
  import { ARCHIVED_AGENT_TABS, archivedTabOf } from "./agent-region-model";
  import AgentTabs, {
    agentTabId,
    AGENT_TABPANEL_ID,
  } from "./agent-tabs.svelte";
  import {
    AGENT_TABS_HOST,
    type AgentTabsControl,
    type AgentTabsHost,
  } from "./agent-tabs-host";
  import { ARCHIVED_TERMINAL_NOTE } from "./archived-agent-text";
  import ArchivedDetails from "./archived-details.svelte";
  import ArchivedHeader from "./archived-header.svelte";

  interface Props {
    store: PanelStore;
    agent: ArchivedAgent;
    /** The tab that was asked for; a part that an archived agent lacks shows as Details. */
    tab: AgentTab;
    onshowtab: (tab: AgentTab) => void;
    hierarchyController: HierarchyController;
    /** Says a text for the window's live region to speak. */
    onannounce: (text: string) => void;
  }

  let { store, agent, tab, onshowtab, hierarchyController, onannounce }: Props =
    $props();

  const office = $derived(store.office.snapshot);
  const shownTab = $derived(archivedTabOf(tab));
  const placeText = $derived(
    archivedPlaceText(
      agent.archive.last_place,
      projectNameOf(agent, office.projects),
    ),
  );
  const setCount = $derived(
    office.archivedAgents.filter(
      (known) => known.archive.set_id === agent.archive.set_id,
    ).length,
  );

  const tabsHost = getContext<AgentTabsHost | undefined>(AGENT_TABS_HOST);
  // The getter keeps the top bar's switch on the tab that shows here.
  const tabsControl: AgentTabsControl = {
    get tab() {
      return shownTab;
    },
    tabs: ARCHIVED_AGENT_TABS,
    onshow: (next) => onshowtab(next),
  };
  $effect(() => {
    if (tabsHost?.isInTopBar !== true) return;
    tabsHost.show(tabsControl);
    return () => tabsHost.hide(tabsControl);
  });

  /** The restore question and the permanent delete question that are open. */
  let question = $state<"restore" | "delete" | null>(null);
  /** The server's refusal of the last permanent delete. */
  let failure = $state<string | null>(null);

  function finishRestore(text: string): void {
    question = null;
    store.office.controller.showNotice("The agent was restored.", text);
    onannounce(text);
  }

  function refuseRestore(message: string): void {
    question = null;
    failure = message;
  }

  function finishDelete(result: SubtreeActionResult): void {
    if (!result.asksAgain) question = null;
    if (result.refusal !== null) {
      failure = result.refusal;
      return;
    }
    const text = deletedText(agent.name, result.deletedAgentCount - 1);
    onannounce([text, result.deleteResult].filter(Boolean).join(" "));
  }
</script>

<div
  role="group"
  aria-label={`Archived agent ${agent.name}`}
  class="flex h-full min-h-0 flex-col"
>
  <ArchivedHeader {agent} {placeText} />
  {#if failure !== null}
    <div class="px-3 pt-2">
      <FailureMessage
        lead="The request did not go through."
        message={failure}
      />
    </div>
  {/if}

  {#if tabsHost?.isInTopBar !== true}
    <div class="self-start px-3 pt-3">
      <AgentTabs tab={shownTab} tabs={ARCHIVED_AGENT_TABS} onshow={onshowtab} />
    </div>
  {/if}

  <div
    role="tabpanel"
    id={AGENT_TABPANEL_ID}
    aria-labelledby={agentTabId(shownTab)}
    class={[
      "flex min-h-0 flex-1 flex-col gap-4 overflow-y-auto",
      shownTab !== "terminal" && "p-3",
    ]}
  >
    {#if shownTab === "terminal"}
      <p class="px-3 pt-2 text-ui text-mut">{ARCHIVED_TERMINAL_NOTE}</p>
      <TerminalView
        client={store.office.client}
        agentId={agent.id}
        agentName={agent.name}
        isRunning={false}
        status={agent.status}
        shouldFocus={false}
      />
    {:else if office.details !== null}
      <ArchivedDetails
        {agent}
        details={office.details}
        {placeText}
        {setCount}
        onrestore={() => (question = "restore")}
        ondelete={() => (question = "delete")}
        onretry={store.office.controller.retryDetails}
      />
    {/if}
  </div>
</div>

{#if question === "restore"}
  <RestoreDialog
    controller={hierarchyController}
    agents={office.agents}
    archivedAgents={office.archivedAgents}
    agentId={agent.id}
    agentName={agent.name}
    ondone={finishRestore}
    onrefused={refuseRestore}
    oncancel={() => (question = null)}
  />
{:else if question === "delete"}
  <SubtreeActionDialog
    controller={hierarchyController}
    agents={[...office.agents, ...office.archivedAgents]}
    kind="delete"
    agentId={agent.id}
    agentName={agent.name}
    archived={archivedSubjectOf(office.archivedAgents, agent.id)}
    onfinish={finishDelete}
    oncancel={() => (question = null)}
  />
{/if}
