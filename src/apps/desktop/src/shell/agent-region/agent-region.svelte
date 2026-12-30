<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { tick, untrack } from "svelte";
  import Button from "$shared/ui/button.svelte";
  import {
    descendantIdsOf,
    INITIAL_HIERARCHY,
    type HierarchyController,
  } from "../../modules/hierarchy";
  import { holdOfAgent, INITIAL_HOLD } from "../../modules/hold";
  import { INITIAL_NEEDS_YOU } from "../../modules/needs-you";
  import {
    agentHierarchy,
    needsYouRowsOf,
    type PanelStore,
  } from "../../modules/panel";
  import { PlaceDetail } from "../../modules/organization";
  import type { TrayStore } from "../../modules/references";
  import type { AgentActions } from "../agent-actions";
  import type { WindowStore } from "../window-store.svelte";
  import { regionViewOf, type ShownAgent } from "./agent-region-model";
  import ArchivedAgent from "./archived-agent.svelte";
  import SelectedAgent from "./selected-agent.svelte";

  interface Props {
    store: PanelStore;
    hierarchy: HierarchyController;
    windowStore: WindowStore;
    actions: AgentActions;
    /** The trays of the window, one store for every agent (0091/D9). */
    trays: TrayStore;
    /** Moves focus to the heading of the middle view that shows. */
    focusMiddleHeading: () => void;
    /** Says a text for the window's live region to speak. */
    onannounce: (text: string) => void;
  }

  const EMPTY_STATE_CLASS =
    "flex h-full flex-col items-center justify-center gap-2 p-6 text-center text-ui";
  const EMPTY_HEADING_CLASS = "text-[13px] font-semibold text-fg";

  let {
    store,
    hierarchy,
    windowStore,
    actions,
    trays,
    focusMiddleHeading,
    onannounce,
  }: Props = $props();

  let treeSnapshot = $state(INITIAL_HIERARCHY);
  $effect(() => hierarchy.subscribe((next) => (treeSnapshot = next)));
  let holdSnapshot = $state(INITIAL_HOLD);
  $effect(() => store.hold.subscribe((next) => (holdSnapshot = next)));
  let needsYouSnapshot = $state(INITIAL_NEEDS_YOU);
  $effect(() => store.needsYou.subscribe((next) => (needsYouSnapshot = next)));

  async function openMemoryView(): Promise<void> {
    windowStore.openView("memory");
    await tick();
    focusMiddleHeading();
  }

  const office = $derived(store.office.snapshot);
  let root = $state<HTMLElement | null>(null);

  // The office clears a selection only when its agent is gone, so a
  // remembered agent that left the list was deleted.
  let shownAgent = $state<ShownAgent | null>(null);
  const view = $derived(
    regionViewOf(
      office.agents,
      office.archivedAgents,
      office.selectedAgentId,
      shownAgent,
    ),
  );
  $effect(() => {
    if (view.kind !== "selected" && view.kind !== "archived") return;
    const { id, name } = view.agent;
    const current = untrack(() => shownAgent);
    if (current?.id !== id || current.name !== name) shownAgent = { id, name };
  });

  // The deleted agent's controls are gone, so focus would fall to the page.
  const isDeleted = $derived(view.kind === "deleted");
  $effect(() => {
    if (!isDeleted) return;
    void tick().then(() => {
      const active = document.activeElement;
      const hasLostFocus =
        active === document.body || (root?.contains(active) ?? false);
      if (hasLostFocus) focusMiddleHeading();
    });
  });

  // An archive or a restore swaps the region's controls (Stop, Start, Archive,
  // Restore). Focus stays where the person was, unless it was on a control that
  // is gone; then it goes to the region heading (0044 design). An open agent
  // that was archived says so.
  const currentAgentId = $derived(
    view.kind === "selected" || view.kind === "archived" ? view.agent.id : null,
  );
  const currentKind = $derived(
    view.kind === "selected" || view.kind === "archived" ? view.kind : null,
  );
  let previousAgentId: string | null = null;
  let previousKind: "selected" | "archived" | null = null;
  $effect(() => {
    const id = currentAgentId;
    const kind = currentKind;
    const prevId = previousAgentId;
    const prevKind = previousKind;
    previousAgentId = id;
    previousKind = kind;

    if (id === null || kind === null) return;
    if (
      prevId === id &&
      prevKind === "selected" &&
      kind === "archived" &&
      view.kind === "archived"
    ) {
      onannounce(`${view.agent.name} was archived.`);
    }
    if (prevKind !== null && (prevId !== id || prevKind !== kind)) {
      void tick().then(() => {
        if (document.activeElement !== document.body) return;
        root?.querySelector<HTMLElement>("#agent-heading")?.focus();
      });
    }
  });

  // In the one-region layout the agent region hides, so focus goes to the tab.
  async function showMiddleView(): Promise<void> {
    if (windowStore.state.layoutMode !== "one") return;
    await tick();
    focusMiddleHeading();
  }

  function openWorkspace(agentId: string): void {
    windowStore.openWorkspaceTab(agentId);
    void showMiddleView();
  }

  const needsYouRows = $derived(
    needsYouRowsOf(
      needsYouSnapshot.items,
      needsYouSnapshot.now,
      office.agents,
      office.projects,
    ),
  );
</script>

<div bind:this={root} class="flex h-full min-h-0 flex-1 flex-col">
  {#if windowStore.state.selectedPlace !== null}
    {@const place = windowStore.state.selectedPlace}
    {#key `${place.kind}:${place.id}`}
      <PlaceDetail
        {place}
        {store}
        {hierarchy}
        tree={treeSnapshot.tree}
        needsYouItems={needsYouSnapshot.items}
        isOneRegion={windowStore.state.layoutMode === "one"}
        onselectplace={(next) => windowStore.selectPlace(next)}
        onopenmemory={() => void openMemoryView()}
      />
    {/key}
  {:else if view.kind === "selected"}
    {@const { agent } = view}
    {#key agent.id}
      <SelectedAgent
        {store}
        {agent}
        tab={windowStore.state.agentTab}
        shouldFocusTerminal={windowStore.state.shouldFocusTerminal}
        onshowtab={actions.showTab}
        hold={holdOfAgent(holdSnapshot.state, agent.id)}
        hierarchy={agentHierarchy(treeSnapshot.tree, agent.id)}
        hierarchyController={hierarchy}
        hasDescendants={descendantIdsOf(treeSnapshot.tree, agent.id).length > 0}
        needsYouRow={needsYouRows.find((row) => row.agentId === agent.id) ??
          null}
        onopenworkspace={() => openWorkspace(agent.id)}
        {trays}
        onunsavedsettings={windowStore.setUnsavedSettings}
        {onannounce}
      />
    {/key}
  {:else if view.kind === "archived"}
    {@const { agent } = view}
    {#key agent.id}
      <ArchivedAgent
        {store}
        {agent}
        tab={windowStore.state.agentTab}
        onshowtab={actions.showTab}
        hierarchyController={hierarchy}
        {onannounce}
      />
    {/key}
  {:else if view.kind === "deleted"}
    <section class={EMPTY_STATE_CLASS}>
      <h2 id="agent-heading" tabindex="-1" class={EMPTY_HEADING_CLASS}>
        Agent deleted
      </h2>
      <p class="text-mut">{view.name} was deleted.</p>
    </section>
  {:else}
    <section class={EMPTY_STATE_CLASS}>
      <h2 id="agent-heading" tabindex="-1" class={EMPTY_HEADING_CLASS}>
        No agent selected
      </h2>
      <p class="text-mut">
        Select an agent to see its terminal, details, settings, and files.
      </p>
      {#if needsYouRows.length > 0}
        <Button
          size="compact"
          variant="secondary"
          onclick={actions.openNextThatNeedsYou}
        >
          Next that needs you
        </Button>
      {/if}
    </section>
  {/if}
</div>
