<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { tick, untrack } from "svelte";
  import Button from "$shared/ui/button.svelte";
  import {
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
  import type { AgentActions } from "../agent-actions";
  import type { WindowStore } from "../window-store.svelte";
  import { regionViewOf, type ShownAgent } from "./agent-region-model";
  import SelectedAgent from "./selected-agent.svelte";

  interface Props {
    store: PanelStore;
    hierarchy: HierarchyController;
    windowStore: WindowStore;
    actions: AgentActions;
    /** Moves focus to the heading of the middle view that shows. */
    focusMiddleHeading: () => void;
  }

  let { store, hierarchy, windowStore, actions, focusMiddleHeading }: Props =
    $props();

  let treeSnapshot = $state(INITIAL_HIERARCHY);
  $effect(() => hierarchy.subscribe((next) => (treeSnapshot = next)));
  let holdSnapshot = $state(INITIAL_HOLD);
  $effect(() => store.hold.subscribe((next) => (holdSnapshot = next)));
  let needsYouSnapshot = $state(INITIAL_NEEDS_YOU);
  $effect(() => store.needsYou.subscribe((next) => (needsYouSnapshot = next)));

  const office = $derived(store.office.snapshot);
  let root = $state<HTMLElement | null>(null);

  // The office clears a selection only when its agent is gone, so a
  // remembered agent that left the list was deleted.
  let shownAgent = $state<ShownAgent | null>(null);
  const view = $derived(
    regionViewOf(office.agents, office.selectedAgentId, shownAgent),
  );
  $effect(() => {
    if (view.kind !== "selected") return;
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

  const needsYouRows = $derived(
    needsYouRowsOf(
      needsYouSnapshot.items,
      needsYouSnapshot.now,
      office.agents,
      office.projects,
    ),
  );
</script>

<div bind:this={root} class="h-full min-h-0">
  {#if view.kind === "selected"}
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
        needsYouRow={needsYouRows.find((row) => row.agentId === agent.id) ??
          null}
      />
    {/key}
  {:else if view.kind === "deleted"}
    <section class="flex flex-col gap-2">
      <h2
        id="agent-heading"
        tabindex="-1"
        class="text-xl font-semibold text-fg focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-foc"
      >
        Agent deleted
      </h2>
      <p class="text-mut">{view.name} was deleted.</p>
    </section>
  {:else}
    <section class="flex flex-col items-start gap-2">
      <h2
        id="agent-heading"
        tabindex="-1"
        class="text-xl font-semibold text-fg focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-foc"
      >
        No agent selected
      </h2>
      <p class="text-mut">
        Select an agent to see its terminal, details, settings, and files.
      </p>
      {#if needsYouRows.length > 0}
        <Button variant="secondary" onclick={actions.openNextThatNeedsYou}>
          Next that needs you
        </Button>
      {/if}
    </section>
  {/if}
</div>
