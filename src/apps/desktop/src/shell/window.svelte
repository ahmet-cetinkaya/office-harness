<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { tick, untrack, type Snippet } from "svelte";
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
  import {
    clampAgentWidth,
    DEFAULT_AGENT_WIDTH,
    maxAgentWidth,
    NAVIGATION_WIDTH,
  } from "./agent-width";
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
  import { escapeToOpener } from "./focus/escape-to-opener";
  import { returnToMiddleRegion } from "./focus/return-to-middle";
  import {
    followLayoutMode,
    layoutModeNow,
    type LayoutMode,
  } from "./layout-mode";
  import LiveAnnouncer from "./live-announcer.svelte";
  import Navigation from "./navigation.svelte";
  import Separator from "./separator.svelte";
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
  // The layout follows the window's width; the shell tells the window store,
  // which the attention rule reads (D9).
  let layoutMode = $state<LayoutMode>(layoutModeNow(window));
  $effect(() => followLayoutMode(window, (next) => (layoutMode = next)));
  $effect(() => {
    const mode = layoutMode;
    untrack(() => windowStore.setLayoutMode(mode));
  });
  const isOneRegion = $derived(layoutMode === "one");
  const shownRegion = $derived(windowStore.state.shownRegion);

  // The agent region's width belongs to the window and is not stored (0033/A5).
  let windowWidth = $state(window.innerWidth);
  let requestedAgentWidth = $state(DEFAULT_AGENT_WIDTH);
  const sideBySideMode = $derived(layoutMode === "one" ? "icons" : layoutMode);
  const agentWidth = $derived(
    clampAgentWidth(requestedAgentWidth, windowWidth, sideBySideMode),
  );
  const columns = $derived(
    `${NAVIGATION_WIDTH[sideBySideMode]}px minmax(0, 1fr) ${agentWidth}px`,
  );

  // In the one-region layout the navigation is a drawer, closed at the start.
  let isDrawerOpen = $state(false);
  $effect(() => {
    if (!isOneRegion) isDrawerOpen = false;
  });
  const DRAWER_ID = "navigation-drawer";

  const hints = $derived(statusHints(APP_SHORTCUT_TABLE, isJumpOff));
  const shownView = $derived(windowStore.state.middleView);

  // Office and Agents keep the focus where it is; every other view takes it
  // at its heading, which is the first focus target of the view.
  const VIEWS_WITH_OWN_FOCUS: readonly MiddleView[] = ["office", "agents"];
  const VIEW_HEADING = "h2[tabindex='-1']";
  let main = $state<HTMLElement | null>(null);

  // A view chosen in the drawer closes it, and focus goes to the view's
  // heading, because the link that had focus is gone.
  async function showView(view: MiddleView): Promise<void> {
    const wasDrawerOpen = isDrawerOpen;
    isDrawerOpen = false;
    windowStore.openView(view);
    if (!wasDrawerOpen && VIEWS_WITH_OWN_FOCUS.includes(view)) return;
    await tick();
    if (wasDrawerOpen) focusMiddleHeading();
    else main?.querySelector<HTMLElement>(VIEW_HEADING)?.focus();
  }

  // The Floors list shows the Office view at a floor, whichever view shows.
  async function showOfficeFloor(floorId: string): Promise<void> {
    isDrawerOpen = false;
    windowStore.openView("office");
    await tick();
    if (main !== null) showFloor(main, floorId);
  }

  async function openDrawer(): Promise<void> {
    isDrawerOpen = true;
    await tick();
    document.querySelector<HTMLElement>(`#${DRAWER_ID} a`)?.focus();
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

{#snippet navigation(isCompact: boolean)}
  <Navigation
    {shownView}
    {counts}
    onshow={showView}
    floors={building.floors}
    onshowfloor={showOfficeFloor}
    {isCompact}
  >
    <ShortNeedsYou
      rows={needsYouRows}
      onopen={(agentId, control) =>
        actions.open(agentId, originOf(NEEDS_YOU_ITEM, agentId, control))}
    />
  </Navigation>
{/snippet}

<div
  bind:clientWidth={windowWidth}
  style:grid-template-columns={isOneRegion ? undefined : columns}
  class="grid bg-bg {isOneRegion
    ? 'min-h-dvh grid-cols-[minmax(0,1fr)] grid-rows-[minmax(0,1fr)_auto]'
    : 'h-dvh grid-rows-[minmax(0,1fr)_auto]'}"
>
  {#if !isOneRegion}
    {@render navigation(layoutMode === "icons")}
  {:else if isDrawerOpen}
    <div
      role="presentation"
      onclick={() => (isDrawerOpen = false)}
      class="fixed inset-0 z-20 bg-bg/60"
    ></div>
    <div
      id={DRAWER_ID}
      use:escapeToOpener={() => (isDrawerOpen = false)}
      class="fixed inset-y-0 left-0 z-30 flex w-62 max-w-[85vw] flex-col"
    >
      {@render navigation(false)}
    </div>
  {/if}
  <div
    data-scroll-area
    class="min-w-0 flex-col {isOneRegion
      ? shownRegion === 'agent'
        ? 'hidden'
        : 'flex'
      : 'col-start-2 row-start-1 flex overflow-y-auto'}"
  >
    <main
      bind:this={main}
      data-region="middle"
      tabindex="-1"
      aria-label={VIEW_NAMES[shownView]}
      class="min-w-0 flex-1"
    >
      {#if isOneRegion}
        <div class="border-b border-hair bg-s1 px-3 py-2">
          <button
            type="button"
            aria-expanded={isDrawerOpen}
            aria-controls={DRAWER_ID}
            onclick={openDrawer}
            class="min-h-11 rounded-md border border-line px-3 text-sm text-fg hover:bg-s2"
          >
            Navigation
          </button>
        </div>
      {/if}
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
    class="bg-s1 {isOneRegion
      ? shownRegion === 'middle'
        ? 'hidden'
        : ''
      : 'relative col-start-3 row-start-1 border-l border-hair'}"
  >
    {#if !isOneRegion}
      <Separator
        value={agentWidth}
        max={maxAgentWidth(windowWidth, sideBySideMode)}
        onchange={(width) => (requestedAgentWidth = width)}
      />
    {/if}
    <div class="p-4 {isOneRegion ? '' : 'h-full overflow-y-auto'}">
      {#if isOneRegion}
        <button
          type="button"
          onclick={() => void returnToMiddleRegion(windowStore)}
          class="mb-3 min-h-11 rounded-md border border-line px-3 text-sm text-fg hover:bg-s2"
        >
          Back
        </button>
      {/if}
      <AgentRegion
        {store}
        {hierarchy}
        {windowStore}
        {actions}
        {focusMiddleHeading}
      />
    </div>
  </aside>
  <div class={isOneRegion ? "" : "col-span-3"}>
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
