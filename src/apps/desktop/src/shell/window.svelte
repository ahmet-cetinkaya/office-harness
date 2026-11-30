<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import type { Snippet } from "svelte";
  import { INITIAL_HOLD, type HoldSnapshot } from "../modules/hold";
  import {
    INITIAL_NOTIFICATIONS,
    unreadCount,
    type NotificationSnapshot,
  } from "../modules/notification";
  import {
    effectiveChoice,
    visibleAgents,
    type PanelStore,
  } from "../modules/panel";
  import { INITIAL_SWEEP, SWEEP_RUNNING_TEXT } from "../modules/sweep";
  import Navigation from "./navigation.svelte";
  import PendingView from "./pending-view.svelte";
  import StatusBar from "./status-bar.svelte";
  import ViewTabs from "./view-tabs.svelte";
  import { VIEW_NAMES } from "./view-names";
  import type { WindowStore } from "./window-store.svelte";
  import type { MiddleView } from "./window-state";

  interface Props {
    store: PanelStore;
    windowStore: WindowStore;
    needsYouCount: number;
    /** The screen of a middle view that has one, or nothing for the rest. */
    middle: Snippet;
    /** Views that have a screen of their own. */
    hasScreen: (view: MiddleView) => boolean;
  }

  // One computer runs the office (0031/A8), and the server answers the
  // window only while it is connected.
  const MACHINE_NAME = "This computer";
  const SERVER_TEXT = "Server running";

  let { store, windowStore, needsYouCount, middle, hasScreen }: Props =
    $props();

  let notifications = $state<NotificationSnapshot>(INITIAL_NOTIFICATIONS);
  $effect(() =>
    store.notifications.subscribe((next) => (notifications = next)),
  );
  let hold = $state<HoldSnapshot>(INITIAL_HOLD);
  $effect(() => store.hold.subscribe((next) => (hold = next)));
  let sweepPhase = $state(INITIAL_SWEEP.phase);
  $effect(() => store.sweep.subscribe((next) => (sweepPhase = next.phase)));

  const office = $derived(store.office.snapshot);
  const choice = $derived(
    effectiveChoice(office.projects, store.projectChoice),
  );
  const counts = $derived({
    agents: visibleAgents(office.agents, choice).length,
    "needs-you": needsYouCount,
    notifications: unreadCount(notifications.rows),
  });
  const shownView = $derived(windowStore.state.middleView);
</script>

<div
  class="grid min-h-dvh grid-cols-1 bg-bg min-[960px]:grid-cols-[14rem_minmax(0,1fr)_minmax(0,31rem)]"
>
  <Navigation {shownView} {counts} onshow={windowStore.openView} />
  <div class="flex min-w-0 flex-col">
    <main aria-label={VIEW_NAMES[shownView]} class="min-w-0 flex-1">
      <ViewTabs
        openTabs={windowStore.state.openTabs}
        {shownView}
        onshow={windowStore.openView}
        onclose={windowStore.closeView}
      />
      {#if hasScreen(shownView)}
        {@render middle()}
      {:else}
        <PendingView name={VIEW_NAMES[shownView]} />
      {/if}
    </main>
  </div>
  <aside
    aria-label="Agent"
    class="border-t border-hair bg-s1 p-4 min-[960px]:border-t-0 min-[960px]:border-l"
  >
    <h2 class="text-lg font-medium text-fg">Agent</h2>
    <p class="text-sm text-mut">
      The agent region has no tabs yet. The selected agent still opens in the
      middle view.
    </p>
  </aside>
  <div class="min-[960px]:col-span-3">
    <StatusBar
      machineName={MACHINE_NAME}
      serverText={SERVER_TEXT}
      sweepText={sweepPhase === "running" ? SWEEP_RUNNING_TEXT : null}
      agentCount={office.agents.length}
      {needsYouCount}
      isOfficeHeld={hold.state.office !== null}
    />
  </div>
</div>
