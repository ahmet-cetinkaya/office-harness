<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { tick, type Snippet } from "svelte";
  import {
    APP_SHORTCUT_TABLE,
    isJumpUnbound,
    sharedFocusShortcut,
  } from "../core/shortcuts";
  import { INITIAL_HOLD, type HoldSnapshot } from "../modules/hold";
  import { INITIAL_NEEDS_YOU } from "../modules/needs-you";
  import {
    INITIAL_NOTIFICATIONS,
    unreadCount,
    type NotificationSnapshot,
  } from "../modules/notification";
  import {
    effectiveChoice,
    needsYouRowsOf,
    visibleAgents,
    type PanelStore,
  } from "../modules/panel";
  import {
    INITIAL_HIERARCHY,
    type HierarchyController,
  } from "../modules/hierarchy";
  import { INITIAL_SWEEP, SWEEP_RUNNING_TEXT } from "../modules/sweep";
  import type { AgentActions } from "./agent-actions";
  import AgentRegion from "./agent-region/agent-region.svelte";
  import AgentShortcuts from "./agent-shortcuts.svelte";
  import FocusKeys from "./focus/focus-keys.svelte";
  import { middleHeading } from "./focus/focus-targets";
  import { buildBuilding, type Building } from "./building/building";
  import {
    followMotionSettings,
    REDUCED_MOTION_QUERY,
  } from "./building/motion";
  import { showFloor } from "./building/show-floor";
  import LiveAnnouncer from "./live-announcer.svelte";
  import Navigation from "./navigation.svelte";
  import ShortNeedsYou from "./short-needs-you.svelte";
  import StatusBar from "./status-bar.svelte";
  import { statusHints } from "./status-hints";
  import ViewTabs from "./view-tabs.svelte";
  import { VIEW_NAMES } from "./view-names";
  import type { WindowStore } from "./window-store.svelte";
  import { originOf, type MiddleView } from "./window-state";

  interface Props {
    store: PanelStore;
    hierarchy: HierarchyController;
    windowStore: WindowStore;
    actions: AgentActions;
    needsYouCount: number;
    /** The screen of the shown middle view, given the building it shows. */
    middle: Snippet<[Building]>;
    /** The agent region's element, for the views that open an agent in it. */
    agentRegion?: HTMLElement | null;
  }

  // One computer runs the office (0031/A8), and the server answers the
  // window only while it is connected.
  const MACHINE_NAME = "This computer";
  const SERVER_TEXT = "Server running";
  const NEEDS_YOU_ITEM = "needs-you-item";

  let {
    store,
    hierarchy,
    windowStore,
    actions,
    needsYouCount,
    middle,
    agentRegion = $bindable(null),
  }: Props = $props();

  let notifications = $state<NotificationSnapshot>(INITIAL_NOTIFICATIONS);
  $effect(() =>
    store.notifications.subscribe((next) => (notifications = next)),
  );
  let hold = $state<HoldSnapshot>(INITIAL_HOLD);
  $effect(() => store.hold.subscribe((next) => (hold = next)));
  let sweepPhase = $state(INITIAL_SWEEP.phase);
  $effect(() => store.sweep.subscribe((next) => (sweepPhase = next.phase)));
  let needsYouSnapshot = $state(INITIAL_NEEDS_YOU);
  $effect(() => store.needsYou.subscribe((next) => (needsYouSnapshot = next)));
  // The wait times of the short list and of the banner move with this clock.
  $effect(() => store.needsYou.startTicking());
  // The jump key has no hint while the focus shortcut holds it (0008 D6).
  let isJumpOff = $state(false);
  $effect(() => {
    void sharedFocusShortcut(store.office.client).then(
      () => (isJumpOff = isJumpUnbound()),
    );
  });

  const office = $derived(store.office.snapshot);
  const choice = $derived(
    effectiveChoice(office.projects, store.projectChoice),
  );
  const counts = $derived({
    agents: visibleAgents(office.agents, choice).length,
    "needs-you": needsYouCount,
    notifications: unreadCount(notifications.rows),
  });
  const needsYouRows = $derived(
    needsYouRowsOf(
      needsYouSnapshot.items,
      needsYouSnapshot.now,
      office.agents,
      office.projects,
    ),
  );
  // The characters move only while the system allows it and the window shows.
  $effect(() =>
    followMotionSettings(window.matchMedia(REDUCED_MOTION_QUERY), document),
  );

  // The building is built here, once, for the Floors list in the navigation
  // and for the Office view.
  let treeSnapshot = $state(INITIAL_HIERARCHY);
  $effect(() => hierarchy.subscribe((next) => (treeSnapshot = next)));
  const building = $derived(
    buildBuilding({
      agents: office.agents,
      tree: treeSnapshot.tree,
      projectChoice: choice,
      search: windowStore.state.search,
      needsYou: needsYouSnapshot.items,
    }),
  );
  const hints = $derived(statusHints(APP_SHORTCUT_TABLE, isJumpOff));
  const shownView = $derived(windowStore.state.middleView);

  // Office and Agents keep the focus where it is; every other view takes it
  // at its heading, which is the first focus target of the view.
  const VIEWS_WITH_OWN_FOCUS: readonly MiddleView[] = ["office", "agents"];
  const VIEW_HEADING = "h2[tabindex='-1']";
  let main = $state<HTMLElement | null>(null);

  async function showView(view: MiddleView): Promise<void> {
    windowStore.openView(view);
    if (VIEWS_WITH_OWN_FOCUS.includes(view)) return;
    await tick();
    main?.querySelector<HTMLElement>(VIEW_HEADING)?.focus();
  }

  // The Floors list shows the Office view at a floor, whichever view shows.
  async function showOfficeFloor(floorId: string): Promise<void> {
    windowStore.openView("office");
    await tick();
    if (main !== null) showFloor(main, floorId);
  }

  // The heading that names the view, for a focus that its place lost.
  function focusMiddleHeading(): void {
    middleHeading()?.focus();
  }

  // The closed tab's controls are gone, so focus moves to the tab that shows.
  async function closeView(view: MiddleView): Promise<void> {
    windowStore.closeView(view);
    await tick();
    main?.querySelector<HTMLElement>("[aria-current='page']")?.focus();
  }
</script>

<div
  class="grid min-h-dvh grid-cols-1 bg-bg min-[960px]:h-dvh min-[960px]:grid-cols-[14rem_minmax(0,1fr)_minmax(0,31rem)] min-[960px]:grid-rows-[minmax(0,1fr)_auto]"
>
  <Navigation
    {shownView}
    {counts}
    onshow={showView}
    floors={building.floors}
    onshowfloor={showOfficeFloor}
  >
    <ShortNeedsYou
      rows={needsYouRows}
      onopen={(agentId, control) =>
        actions.open(agentId, originOf(NEEDS_YOU_ITEM, agentId, control))}
    />
  </Navigation>
  <div
    data-scroll-area
    class="flex min-w-0 flex-col min-[960px]:overflow-y-auto"
  >
    <main
      bind:this={main}
      data-region="middle"
      tabindex="-1"
      aria-label={VIEW_NAMES[shownView]}
      class="min-w-0 flex-1"
    >
      <ViewTabs
        openTabs={windowStore.state.openTabs}
        {shownView}
        onshow={showView}
        onclose={closeView}
      />
      {@render middle(building)}
    </main>
  </div>
  <aside
    bind:this={agentRegion}
    data-region="agent"
    tabindex="-1"
    aria-label="Agent"
    class="border-t border-hair bg-s1 p-4 min-[960px]:overflow-y-auto min-[960px]:border-t-0 min-[960px]:border-l"
  >
    <AgentRegion
      {store}
      {hierarchy}
      {windowStore}
      {actions}
      {focusMiddleHeading}
    />
  </aside>
  <div class="min-[960px]:col-span-3">
    <AgentShortcuts {store} {actions} />
    <FocusKeys client={store.office.client} {windowStore} />
    <StatusBar
      machineName={MACHINE_NAME}
      serverText={SERVER_TEXT}
      sweepText={sweepPhase === "running" ? SWEEP_RUNNING_TEXT : null}
      agentCount={office.agents.length}
      {needsYouCount}
      isOfficeHeld={hold.state.office !== null}
      {hints}
    />
  </div>
</div>
<LiveAnnouncer {store} />
