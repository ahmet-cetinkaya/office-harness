<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { setContext, tick, untrack, type Snippet } from "svelte";
  import { openInEditor, readMachineName } from "../core/api";
  import {
    createFileTabPreview,
    createFileViewService,
    createFileViewState,
    FileBrowser,
    FilePreview,
    visibleFileName,
    type FilePreviewState,
    type FileViewState,
    type ReferenceDraft,
  } from "../modules/files";
  import { shortcutState } from "../core/shortcuts";
  import { startsInProjectFolder, type Agent } from "../modules/agent";
  import { INITIAL_BOARD } from "../modules/board";
  import { INITIAL_HOLD, type HoldSnapshot } from "../modules/hold";
  import { INITIAL_NEEDS_YOU } from "../modules/needs-you";
  import type { TrayStore } from "../modules/references";
  import type { MenuAnchor } from "../modules/organization";
  import {
    INITIAL_NOTIFICATIONS,
    unreadCount,
    type NotificationSnapshot,
  } from "../modules/notification";
  import {
    effectiveChoice,
    needsYouRowsOf,
    projectNameOf,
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
    DEFAULT_MEMORY_WIDTH,
    maxAgentWidth,
    MIN_GRAPH_WIDTH,
    NAVIGATION_WIDTH,
  } from "./agent-width";
  import {
    AGENT_TABS_HOST,
    type AgentTabsControl,
    type AgentTabsHost,
  } from "./agent-region/agent-tabs-host";
  import AgentTabs from "./agent-region/agent-tabs.svelte";
  import AgentRegion from "./agent-region/agent-region.svelte";
  import AgentShortcuts from "./agent-shortcuts.svelte";
  import FocusKeys from "./focus/focus-keys.svelte";
  import { middleHeading } from "./focus/focus-targets";
  import { buildBuilding, type Building } from "./building/building";
  import { followMotionSettings } from "./building/motion";
  import { showFloor } from "./building/show-floor";
  import { escapeToOpener } from "./focus/escape-to-opener";
  import { returnToMiddleRegion } from "./focus/return-to-middle";
  import {
    CARD_PANEL_MIN_WINDOW,
    followLayoutMode,
    layoutModeNow,
    MIN_REGION,
    type LayoutMode,
  } from "./layout-mode";
  import LiveAnnouncer from "./live-announcer.svelte";
  import Navigation from "./navigation.svelte";
  import Separator from "./separator.svelte";
  import ShortNeedsYou from "./short-needs-you.svelte";
  import { serverStatusOf } from "./server-status";
  import StatusBar from "./status-bar.svelte";
  import { statusHints } from "./status-hints";
  import ViewTabs, { type FileTabItem } from "./view-tabs.svelte";
  import { VIEW_NAMES } from "./view-names";
  import type { WindowStore } from "./window-store.svelte";
  import {
    isDetailShown,
    fileTabKey,
    isSameFileTab,
    originOf,
    type FileOfAgentTab,
    type FileTab,
    type MiddleView,
    type WorkspaceTab,
  } from "./window-state";

  interface Props {
    store: PanelStore;
    hierarchy: HierarchyController;
    windowStore: WindowStore;
    /** The reference trays, which outlive this component: it goes while the connection is lost. */
    trays: TrayStore;
    actions: AgentActions;
    needsYouCount: number;
    /** The memory proposals that wait for the person. */
    memoryCount: number;
    /** The screen of the shown middle view, given the building it shows. */
    middle: Snippet<[Building]>;
    /** The open card page, which takes the agent region's place (0104). */
    cardPage?: Snippet | null;
    /** The detail of the middle view, or null while it has none. */
    detail?: Snippet | null;
    /** A notice above every middle view, inside the main region. */
    banner?: Snippet;
    /** A text from a middle view for the window's live region to speak. */
    announcement?: string | null;
    /** Changes with each text, so the same text is spoken again. */
    announcementCount?: number;
    /** Says a text for the window's live region to speak. */
    onannounce: (text: string) => void;
    /** The agent region's element, for the views that open an agent in it. */
    agentRegion?: HTMLElement | null;
    /** Says the Preparing text or the error of the Office view, or null while it shows the scene (0070/D10, 0072/FR-001). */
    announceOfficeText: (() => void) | null;
    /** Opens the menu of a floor from the Floors list; the Office view answers it when it shows. */
    onfloormenu: (floorId: string, anchor: MenuAnchor) => void;
  }

  // The name shows until the core answers, and when it cannot.
  const MACHINE_NAME_FALLBACK = "This computer";
  const NO_PROJECT_TEXT = "no project";
  const DETAIL_NAMES: Partial<Record<MiddleView, string>> = {
    "needs-you": "Item detail",
    memory: "Memory detail",
  };
  const NEEDS_YOU_ITEM = "needs-you-item";
  const TRAYS_REMOVED_TEXT =
    "The reference tray of a deleted or archived agent was removed.";

  let {
    store,
    hierarchy,
    windowStore,
    trays,
    actions,
    needsYouCount,
    memoryCount,
    middle,
    cardPage = null,
    detail = null,
    banner,
    announcement = null,
    announcementCount = 0,
    onannounce,
    agentRegion = $bindable(null),
    announceOfficeText,
    onfloormenu,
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

  // One computer runs the office (0031/A8), so the core reads its name once.
  let machineName = $state(MACHINE_NAME_FALLBACK);
  $effect(() => {
    void readMachineName()
      .then((name) => (machineName = name))
      .catch(() => undefined);
  });

  const office = $derived(store.office.snapshot);
  const serverStatus = $derived(serverStatusOf(office.phase));
  const choice = $derived(
    effectiveChoice(office.projects, store.projectChoice),
  );
  const counts = $derived({
    organization: visibleAgents(office.agents, choice).length,
    agents: visibleAgents(office.agents, choice).length,
    "needs-you": needsYouCount,
    ...(memoryCount > 0 ? { memory: memoryCount } : {}),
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
  $effect(() => followMotionSettings(window, document));

  let board = $state(INITIAL_BOARD);
  $effect(() => store.board.subscribe((next) => (board = next)));
  // The building is built here, once, for the Floors list in the navigation
  // and for the Office view.
  let treeSnapshot = $state(INITIAL_HIERARCHY);
  $effect(() => hierarchy.subscribe((next) => (treeSnapshot = next)));
  const building = $derived(
    buildBuilding({
      agents: office.agents,
      tree: treeSnapshot.tree,
      projects: office.projects,
      projectChoice: choice,
      search: windowStore.state.search,
      needsYou: needsYouSnapshot.items,
      cards: board.phase === "ready" ? board.cards : null,
      stoppingAgentIds: office.stoppingAgentIds,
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

  // The detail of the middle view covers the agent region, which stays
  // mounted under it, with its terminal and unsaved settings (0107/FR-009).
  const isDetailCovering = $derived(
    detail !== null &&
      isDetailShown(windowStore.state) &&
      (!isOneRegion || shownRegion === "agent"),
  );
  // The agent region's width belongs to the window and is not stored (0033/A5).
  let windowWidth = $state(window.innerWidth);
  let requestedAgentWidth = $state(DEFAULT_AGENT_WIDTH);
  let requestedMemoryWidth = $state(DEFAULT_MEMORY_WIDTH);
  const isMemoryDetail = $derived(
    isDetailCovering && windowStore.state.middleView === "memory",
  );
  const sideBySideMode = $derived(layoutMode === "one" ? "icons" : layoutMode);
  const minMiddleWidth = $derived(
    isMemoryDetail ? MIN_GRAPH_WIDTH : MIN_REGION,
  );
  const agentWidth = $derived(
    clampAgentWidth(
      isMemoryDetail ? requestedMemoryWidth : requestedAgentWidth,
      windowWidth,
      sideBySideMode,
      minMiddleWidth,
    ),
  );
  const columns = $derived(
    `${NAVIGATION_WIDTH[sideBySideMode]}px minmax(0, 1fr)`,
  );
  // The card page is a panel beside the board, or in a narrow window a full
  // page in the place of the board, the view tabs, and the navigation.
  const isCardShown = $derived(cardPage !== null);
  const isCardFull = $derived(
    isCardShown && windowWidth < CARD_PANEL_MIN_WINDOW,
  );
  $effect(() => {
    const isShown = isCardShown;
    untrack(() => windowStore.setCardPageShown(isShown));
  });
  const cardColumns = $derived(
    isCardShown ? "minmax(360px, 1fr) auto" : `minmax(0, 1fr) ${agentWidth}px`,
  );
  const cardRegionClass = $derived.by(() => {
    if (isCardFull) return "min-w-0 flex-1";
    const beside = "w-[clamp(440px,46vw,620px)] shrink-0 border-hair";
    return isOneRegion
      ? `${beside} border-l`
      : `${beside} col-start-2 row-span-2 row-start-1 rounded-[10px] border`;
  });
  $effect(() => {
    const hasDetail = detail !== null;
    untrack(() => windowStore.setHasDetail(hasDetail));
  });
  const isAgentShownAlone = $derived(shownRegion === "agent" && !isCardShown);

  // The selected agent's part switch shows in the top bar, above the agent
  // region; the agent region, which has the agent, hands over its control.
  // Raw, because a proxy would never equal the control that `hide` compares.
  let agentTabs = $state.raw<AgentTabsControl | null>(null);
  setContext<AgentTabsHost>(AGENT_TABS_HOST, {
    get isInTopBar() {
      return !isOneRegion;
    },
    show(control) {
      agentTabs = control;
    },
    hide(control) {
      if (agentTabs === control) agentTabs = null;
    },
  });

  // In the one-region layout the navigation is a drawer, closed at the start.
  let isDrawerOpen = $state(false);
  $effect(() => {
    if (!isOneRegion) isDrawerOpen = false;
  });
  const DRAWER_ID = "navigation-drawer";

  // The one-region layout hides the middle view's main landmark while the
  // agent region shows, so the agent region is the page's main landmark then.
  // A role and not another element, so that the region and its terminal are
  // not mounted again when the landmark changes.
  const agentRegionRole = $derived(
    isOneRegion && shownRegion === "agent" ? "main" : "complementary",
  );

  const hints = $derived(statusHints($shortcutState.bindings));
  const shownView = $derived(windowStore.state.middleView);
  const shownFileTab = $derived(windowStore.state.shownFileTab);
  const fileTabItems: FileTabItem[] = $derived(
    windowStore.state.fileTabs.map((tab) => fileTabItemOf(tab)),
  );
  const shownFileItem = $derived(
    fileTabItems.find((item) => item.isShown) ?? null,
  );

  // One preview per open file tab, so its reveal lasts while it stays open.
  // A plain cache: the markup reads it while it renders, where a reactive
  // map could not be written.
  // eslint-disable-next-line svelte/prefer-svelte-reactivity
  const filePreviews = new Map<string, FilePreviewState>();

  function filePreviewOf(tab: FileOfAgentTab): FilePreviewState {
    const key = fileTabKey(tab);
    const existing = filePreviews.get(key);
    if (existing !== undefined) return existing;
    const created = createFileTabPreview(
      store.office.client,
      tab.agentId,
      tab.path,
    );
    filePreviews.set(key, created);
    return created;
  }

  // One file view per open workspace tab, so its parts last while the tab
  // does not show (0091/D3). A plain cache, like the previews.
  // eslint-disable-next-line svelte/prefer-svelte-reactivity
  const workspaceViews = new Map<string, FileViewState>();

  function workspaceViewOf(tab: WorkspaceTab, agent: Agent): FileViewState {
    const key = fileTabKey(tab);
    const existing = workspaceViews.get(key);
    if (existing !== undefined) return existing;
    const created = createFileViewState(
      createFileViewService(store.office.client),
      tab.agentId,
      (path) => void openFileOfAgent(tab.agentId, path),
      agent.worktree !== null && agent.worktree !== undefined,
    );
    workspaceViews.set(key, created);
    return created;
  }

  // The file tab takes the place of the workspace tab, whose tree row held the
  // focus, so the focus goes to the heading of the file tab (0039 A5).
  async function openFileOfAgent(agentId: string, path: string): Promise<void> {
    windowStore.openFileTab({ kind: "file", agentId, path });
    onannounce(`${visibleFileName(path)} opened in a tab.`);
    await tick();
    focusMiddleHeading();
  }

  // Null for an agent that starts in the folder of its project: its file view
  // knows the folder of the running session, which may be an older one of the
  // project (0097/FR-002).
  function projectFolderOf(agent: Agent): string | null {
    if (startsInProjectFolder(agent)) return null;
    return (
      office.projects.find((project) => project.id === agent.project_id)
        ?.folder ?? null
    );
  }

  // What the folder of a file view depends on, by agent, when it was read last.
  // eslint-disable-next-line svelte/prefer-svelte-reactivity
  const folderSigns = new Map<string, string>();

  /**
   * Changes when an agent that starts in the folder of its project may work in
   * another folder. A restart of a running agent shows only as "starting".
   */
  function folderSignOf(agent: Agent): string {
    if (!startsInProjectFolder(agent)) return "";
    const project = office.projects.find(
      (known) => known.id === agent.project_id,
    );
    return `${agent.status} ${project?.folder}`;
  }

  // The file view of an agent follows it into the new folder of its project
  // at its next start (0097/FR-002).
  $effect(() => {
    for (const agent of office.agents) {
      const sign = folderSignOf(agent);
      const lastSign = folderSigns.get(agent.id);
      folderSigns.set(agent.id, sign);
      if (lastSign === undefined || lastSign === sign) continue;
      const key = fileTabKey({ kind: "workspace", agentId: agent.id });
      const fileView = workspaceViews.get(key);
      if (fileView !== undefined) untrack(() => void fileView.refreshIfMoved());
    }
  });

  // A closed tab ends its reveal (0039/FR-004) and drops its file view.
  $effect(() => {
    const openKeys = new Set(windowStore.state.fileTabs.map(fileTabKey));
    for (const cache of [filePreviews, workspaceViews]) {
      for (const key of cache.keys()) {
        if (!openKeys.has(key)) cache.delete(key);
      }
    }
  });

  function agentNameOf(agentId: string): string {
    return office.agents.find((agent) => agent.id === agentId)?.name ?? "";
  }

  // The lines go to the tray of the agent whose tab shows them, which is not
  // always the selected agent.
  function addReferences(agentId: string, drafts: ReferenceDraft[]): void {
    onannounce(trays.add(agentId, agentNameOf(agentId), drafts));
  }

  // The trays of a deleted or archived agent go with it, with one announcement.
  $effect(() => {
    if (office.phase !== "ready") return;
    const agentIds = office.agents.map((agent) => agent.id);
    const archivedAgentIds = office.archivedAgents.map((agent) => agent.id);
    untrack(() => {
      if (trays.forgetMissingAgent(agentIds, archivedAgentIds)) {
        onannounce(TRAYS_REMOVED_TEXT);
      }
    });
  });

  function fileTabItemOf(tab: FileTab): FileTabItem {
    if (tab.kind === "workspace") return workspaceTabItemOf(tab);
    const name = visibleFileName(tab.path.slice(tab.path.lastIndexOf("/") + 1));
    return {
      tab,
      name,
      label: `${visibleFileName(tab.path)} of ${agentNameOf(tab.agentId)}`,
      isShown: shownFileTab !== null && isSameFileTab(shownFileTab, tab),
    };
  }

  function workspaceTabItemOf(tab: WorkspaceTab): FileTabItem {
    const agent = office.agents.find((known) => known.id === tab.agentId);
    const projectName =
      agent === undefined ? null : projectNameOf(agent, office.projects);
    const name = `${agent?.name ?? ""} files`;
    return {
      tab,
      name,
      label: `${name}, ${projectName ?? NO_PROJECT_TEXT}`,
      isShown: shownFileTab !== null && isSameFileTab(shownFileTab, tab),
    };
  }

  // Office and Organization keep the focus where it is; every other view
  // takes it at its heading, which is the first focus target of the view.
  const VIEWS_WITH_OWN_FOCUS: readonly MiddleView[] = [
    "office",
    "organization",
  ];
  const VIEW_HEADING = "h1[tabindex='-1']";
  let main = $state<HTMLElement | null>(null);
  let scrollArea = $state<HTMLElement | null>(null);

  // All views share one scroll area, so each one starts at its top. It moves
  // before the new view shows, which can then scroll to a place of its own.
  const shownPageKey = $derived(
    shownFileTab === null ? shownView : fileTabKey(shownFileTab),
  );
  $effect.pre(() => {
    void shownPageKey;
    const area = untrack(() => scrollArea);
    if (area === null) return;
    // While an agent shows alone the area is hidden, and a hidden area keeps
    // its old place. It has a box for this step only and is never painted. Only
    // an area with its overflow class scrolls, so that class stays on it.
    area.style.display = "flex";
    area.scrollTo(0, 0);
    area.style.removeProperty("display");
  });
  let topBar = $state<HTMLElement | null>(null);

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
  // While the Office view prepares or shows its error it has no floor: a row
  // clicked there keeps focus and says why, and a row that opens the Office
  // view leaves the saying to the view, so the text is not said twice
  // (0070/D10, 0072/FR-001).
  async function showOfficeFloor(floorId: string): Promise<void> {
    isDrawerOpen = false;
    const wasOfficeShown = shownView === "office";
    if (wasOfficeShown && announceOfficeText !== null) {
      announceOfficeText();
      return;
    }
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
    await focusShownTab();
  }

  async function closeFileTab(tab: FileTab): Promise<void> {
    windowStore.closeFileTab(tab);
    await focusShownTab();
  }

  async function focusShownTab(): Promise<void> {
    await tick();
    topBar?.querySelector<HTMLElement>("[aria-current='page']")?.focus();
  }
</script>

{#snippet navigation(isCompact: boolean)}
  <Navigation
    {shownView}
    {counts}
    onshow={showView}
    {building}
    onshowfloor={showOfficeFloor}
    {onfloormenu}
    {isCompact}
    isOfficeHeld={hold.state.office !== null}
  >
    <ShortNeedsYou
      rows={needsYouRows}
      agents={office.agents}
      onopen={(agentId, control) =>
        actions.open(agentId, originOf(NEEDS_YOU_ITEM, agentId, control))}
    />
  </Navigation>
{/snippet}

{#snippet viewTabs()}
  <ViewTabs
    openTabs={windowStore.state.openTabs}
    fileTabs={fileTabItems}
    shownView={shownFileTab === null ? shownView : null}
    onshow={showView}
    onclose={closeView}
    onshowfile={(tab) => windowStore.openFileTab(tab)}
    onclosefile={closeFileTab}
    onmoveview={(view, slot) => windowStore.moveViewTab(view, slot)}
    onmovefile={(tab, slot) => windowStore.moveFileTab(tab, slot)}
    {onannounce}
  />
{/snippet}

<!-- The window never scrolls: the regions do, and the live announcer is
  positioned inside it so that its hidden text adds no page height. -->
<div
  bind:clientWidth={windowWidth}
  style:grid-template-columns={isOneRegion ? undefined : columns}
  class="relative grid h-dvh overflow-clip bg-bg {isOneRegion
    ? 'grid-cols-[minmax(0,1fr)] grid-rows-[auto_minmax(0,1fr)_auto]'
    : 'grid-rows-[38px_minmax(0,1fr)_auto]'}"
>
  {#if !isOneRegion}
    <div class="col-start-1 row-span-2 row-start-1 min-h-0 *:h-full">
      {@render navigation(layoutMode === "icons")}
    </div>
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
  {#if isOneRegion && !isAgentShownAlone && !isCardFull && (isCardShown || shownRegion === "middle")}
    <section
      bind:this={topBar}
      aria-label="View tabs"
      class="row-start-1 flex min-w-0 items-center gap-1.5 bg-bg px-2 py-1"
    >
      <button
        type="button"
        aria-expanded={isDrawerOpen}
        aria-controls={DRAWER_ID}
        onclick={openDrawer}
        class="min-h-6 shrink-0 rounded-md border border-line px-2.5 text-[12.5px] text-fg hover:bg-s2"
      >
        Navigation
      </button>
      {@render viewTabs()}
    </section>
  {/if}
  <div
    class={isOneRegion
      ? isCardFull
        ? "row-span-2 row-start-1 flex min-h-0"
        : isCardShown
          ? "row-start-2 flex min-h-0"
          : "row-start-2 flex min-h-0 flex-col"
      : "col-start-2 row-span-2 row-start-1 grid min-h-0 grid-rows-[38px_minmax(0,1fr)] gap-x-1.5 px-1.5 pb-1.5"}
    style:grid-template-columns={isOneRegion ? undefined : cardColumns}
  >
    {#if !isOneRegion}
      <!-- The top bar is split at the agent region's edge: the view tabs
        above the middle card, and the part switch inside the Agent region. -->
      <section
        bind:this={topBar}
        aria-label="View tabs"
        class="row-start-1 flex min-w-0 items-center gap-1.5 bg-bg px-0.5"
      >
        {@render viewTabs()}
      </section>
    {/if}
    <div
      bind:this={scrollArea}
      data-scroll-area
      class="row-start-2 min-w-0 flex-col overflow-y-auto {isOneRegion
        ? isAgentShownAlone || isCardFull
          ? 'hidden'
          : 'flex flex-1 bg-s1'
        : 'flex rounded-[10px] border border-hair bg-card'}"
    >
      {@render banner?.()}
      <main
        bind:this={main}
        data-region="middle"
        tabindex="-1"
        aria-label={shownFileItem?.label ?? VIEW_NAMES[shownView]}
        class="min-w-0 flex-1 {shownFileItem?.tab.kind === 'workspace'
          ? 'flex min-h-0 flex-col p-4'
          : ''} {shownFileItem === null && shownView === 'tasks'
          ? 'flex min-h-0 flex-col'
          : ''}"
      >
        {#if shownFileItem !== null && shownFileItem.tab.kind === "file"}
          {@const fileTab = shownFileItem.tab}
          {#key fileTabKey(fileTab)}
            <FilePreview
              filePreview={filePreviewOf(fileTab)}
              agentName={agentNameOf(fileTab.agentId)}
              path={fileTab.path}
              onaddreferences={(drafts) =>
                addReferences(fileTab.agentId, drafts)}
            />
          {/key}
        {:else if shownFileItem !== null}
          {@const workspaceTab = shownFileItem.tab}
          {@const agent = office.agents.find(
            (known) => known.id === workspaceTab.agentId,
          )}
          {#if agent !== undefined && workspaceTab.kind === "workspace"}
            {#key fileTabKey(workspaceTab)}
              <FileBrowser
                client={store.office.client}
                fileView={workspaceViewOf(workspaceTab, agent)}
                projectFolder={projectFolderOf(agent)}
                launchEditor={openInEditor}
                onaddreferences={(drafts) =>
                  addReferences(workspaceTab.agentId, drafts)}
              />
            {/key}
          {/if}
        {:else}
          {@render middle(building)}
        {/if}
      </main>
    </div>
    {#if cardPage !== null}
      <div
        data-region="card"
        role={isCardFull ? "main" : undefined}
        tabindex="-1"
        class="flex min-h-0 flex-col bg-card {cardRegionClass}"
      >
        {@render cardPage()}
      </div>
    {/if}
    <div
      bind:this={agentRegion}
      role={agentRegionRole}
      data-region="agent"
      tabindex="-1"
      aria-label={isDetailCovering
        ? DETAIL_NAMES[windowStore.state.middleView]
        : "Agent"}
      class={isCardShown
        ? "hidden"
        : isOneRegion
          ? shownRegion === "middle"
            ? "hidden min-h-0 flex-1 overflow-y-auto bg-s1"
            : "min-h-0 flex-1 overflow-y-auto bg-s1"
          : "relative row-span-2 row-start-1 flex min-h-0 flex-col"}
    >
      {#if !isOneRegion}
        <div class="flex h-[38px] shrink-0 items-center justify-end">
          {#if agentTabs !== null && !isDetailCovering}
            <AgentTabs
              tab={agentTabs.tab}
              tabs={agentTabs.tabs}
              onshow={agentTabs.onshow}
            />
          {/if}
        </div>
      {/if}
      {#if !isOneRegion}
        <Separator
          value={agentWidth}
          max={maxAgentWidth(windowWidth, sideBySideMode, minMiddleWidth)}
          onchange={(width) => {
            if (isMemoryDetail) requestedMemoryWidth = width;
            else requestedAgentWidth = width;
          }}
        />
      {/if}
      {#if isDetailCovering}
        <div
          class={isOneRegion
            ? ""
            : "min-h-0 flex-1 overflow-y-auto rounded-[10px] border border-hair bg-card"}
        >
          {@render detail?.()}
        </div>
      {/if}
      <div
        onfocusin={() => windowStore.useAgent()}
        class={isDetailCovering
          ? "hidden"
          : isOneRegion
            ? "flex min-h-full flex-col p-4"
            : "min-h-0 flex-1 overflow-y-auto rounded-[10px] border border-hair bg-card"}
      >
        {#if isOneRegion}
          <button
            type="button"
            onclick={() => void returnToMiddleRegion(windowStore)}
            class="mb-3 min-h-6 self-start rounded-md border border-line px-2.5 text-[12.5px] text-fg hover:bg-s2"
          >
            Back
          </button>
        {/if}
        <AgentRegion
          {store}
          {hierarchy}
          {windowStore}
          {actions}
          {trays}
          {focusMiddleHeading}
          {onannounce}
        />
      </div>
    </div>
  </div>
  <div class={isOneRegion ? "row-start-3" : "col-span-2 row-start-3"}>
    <AgentShortcuts {store} {actions} />
    <FocusKeys client={store.office.client} {windowStore} />
    <StatusBar
      {machineName}
      {serverStatus}
      sweepText={sweepPhase === "running" ? SWEEP_RUNNING_TEXT : null}
      agentCount={office.agents.length}
      {needsYouCount}
      isOfficeHeld={hold.state.office !== null}
      {hints}
    />
  </div>
  <LiveAnnouncer {store} {announcement} {announcementCount} />
</div>
