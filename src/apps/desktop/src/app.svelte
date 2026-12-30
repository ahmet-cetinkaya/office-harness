<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { onMount, setContext, tick, untrack, type Snippet } from "svelte";
  import {
    createTauriCoreClient,
    readAppVersion,
    setWindowTitleCount,
  } from "./core/api";
  import { loadShortcuts } from "./core/shortcuts";
  import {
    createConnectionStore,
    BusyView,
    LoadingView,
    NotReachableView,
    VersionMismatchView,
  } from "./core/connection";
  import { AboutView } from "./modules/about";
  import {
    memoryPlaces,
    MemorySide,
    MemoryView,
    NO_NEWS,
    waitingIn,
  } from "./modules/memory";
  import { LoginStartPanel, NotAuthorizedView } from "./modules/access";
  import {
    createPanelStore,
    effectiveChoice,
    needsYouEntriesOf,
    NeedsYouView,
    SettingsView,
  } from "./modules/panel";
  import {
    ConfirmDialog,
    createAgentService,
    isActive,
    MODEL_SOURCE,
    type Agent,
    type ModelSource,
  } from "./modules/agent";
  import { reportSystemLanguage } from "./modules/agent-language";
  import {
    createNeedsYouScreen,
    INITIAL_NEEDS_YOU,
    NeedsYouDetail,
    type ViewEntry,
  } from "./modules/needs-you";
  import {
    BoardAnnouncer,
    BoardView,
    CardLeaveQuestion,
    INITIAL_BOARD,
  } from "./modules/board";
  import {
    INITIAL_NOTIFICATIONS,
    NotificationsView,
    opensSchedules,
    rowText,
  } from "./modules/notification";
  import {
    OrganizationView,
    type MenuAnchor,
    type SelectedPlace,
  } from "./modules/organization";
  import {
    closeReport,
    ReportWindow,
    setAgentKindsSource,
    shownReport,
  } from "./modules/report";
  import { createTrays } from "./modules/references";
  import { SchedulesView } from "./modules/schedule";
  import { SetupWizard } from "./modules/setup-wizard";
  import { TempsView } from "./modules/temps";
  import {
    createHierarchyController,
    INITIAL_HIERARCHY,
  } from "./modules/hierarchy";
  import { commandsOf, TemplatesView } from "./modules/template";
  import { hasRoomBesideGraph } from "./shell/agent-width";
  import { createAgentActions } from "./shell/agent-actions";
  import { whenWindowFocused } from "./shell/when-window-focused";
  import { refuseFileDrag, refuseFileDrop } from "./shell/file-drop-guard";
  import { agentKindsOf } from "./shell/agent-kinds";
  import Character from "./shell/assets/characters/character.svelte";
  import type { Building, Floor } from "./shell/building/building";
  import BuildingView from "./shell/building/building-view.svelte";
  import {
    allProjectsShownText,
    isEveryTaskHidden,
  } from "./shell/building/team-tasks";
  import {
    officeShowOf,
    officeTextOf,
    type SceneState,
  } from "./shell/building/isometric/scene-state";
  import { middleHeading } from "./shell/focus/focus-targets";
  import { createLastViewWriter } from "./shell/last-view-writer";
  import { restoreLastView } from "./shell/restore-last-view";
  import { createShowOpenedAgent } from "./shell/show-opened-agent";
  import { shortWait } from "./shell/short-wait";
  import Window from "./shell/window.svelte";
  import { createWindowStore } from "./shell/window-store.svelte";
  import { originOf, toLastView } from "./shell/window-state";
  import FailureMessage from "$shared/ui/failure-message.svelte";
  import StatusPanel from "$shared/ui/status-panel.svelte";
  import Button from "$shared/ui/button.svelte";

  const client = createTauriCoreClient();
  const connection = createConnectionStore(client);
  const windowStore = createWindowStore();
  const panel = createPanelStore(client, () => windowStore.terminalAgentId);
  const hierarchy = createHierarchyController(
    client,
    panel.office.controller.markOwnDeletes,
  );
  // Read when a Model list opens, so a name goes with its last agent or
  // template (0103/A16).
  setContext<ModelSource>(MODEL_SOURCE, {
    usedCommands: () => [
      ...panel.office.snapshot.agents.map((agent) => agent.command),
      ...panel.office.snapshot.archivedAgents.map((agent) => agent.command),
      ...panel.templates.snapshot.templates.flatMap(commandsOf),
    ],
    askModels: createAgentService(client).listModels,
  });
  const snapshot = $derived(connection.snapshot);
  const isConnected = $derived(snapshot.state.status === "connected");

  // The shell is the one writer of `last_view` (MODIFIED 0003/FR-008), at
  // most once per second and on close. It restores the stored view once at the
  // office's first ready, whichever view is open, and only then does
  // recording begin, so the restore's read cannot be clobbered by an eager
  // write. The write rides the connection and the restore, not the mount: a
  // pre-connection shell (not reachable, unauthorized, version mismatch)
  // sends no request at all, as the office and hierarchy loads hold to below.
  // What a view has to say (the Office view, a secrets reset); the window's one live region speaks it.
  let officeAnnouncement = $state<string | null>(null);
  let officeAnnouncementCount = $state(0);

  function announce(text: string): void {
    officeAnnouncement = text;
    officeAnnouncementCount += 1;
  }

  // One store for every agent. It lives here and not in the window component,
  // which goes while the connection is lost (0091/FR-006).
  const trays = createTrays({
    client,
    waiting: panel.waiting,
    agentNameOf: (agentId) =>
      panel.office.snapshot.agents.find((agent) => agent.id === agentId)
        ?.name ?? "",
    onannounce: announce,
  });

  const lastView = createLastViewWriter(client);
  // The scene's speed check holds for one app version (0051/FR-006). An
  // unknown version stores no result that a later start can use, so the
  // check runs at each start.
  const UNKNOWN_APP_VERSION = "";
  let appVersion = $state<string | null>(null);
  // Whether this computer shows the scene; the window keeps it across views,
  // so a loss of this session holds until "Try again" (0051/FR-005).
  let sceneState = $state<SceneState | null>(null);
  // Set by the Office view while it shows; the Floors list opens floor menus through it.
  let openFloorMenuFromList = $state<
    ((floorId: string, anchor: MenuAnchor) => void) | null
  >(null);
  readAppVersion().then(
    (version) => (appVersion = version),
    () => (appVersion = UNKNOWN_APP_VERSION),
  );
  let isLastViewRestoring = false;
  let isLastViewRestored = $state(false);
  $effect(() => {
    if (panel.office.snapshot.phase !== "ready" || isLastViewRestoring) return;
    isLastViewRestoring = true;
    void restoreLastView(panel, windowStore).finally(
      () => (isLastViewRestored = true),
    );
  });
  // While the Office view prepares or shows its error, a Floors list row in
  // it says so instead of moving focus to a floor that does not show
  // (0070/D10, 0072/FR-001).
  const officeText = $derived(
    panel.office.snapshot.phase === "ready"
      ? officeTextOf(
          officeShowOf({ isLastViewRestored, appVersion, sceneState }),
          sceneState,
        )
      : null,
  );
  const announceOfficeText = $derived(
    officeText === null ? null : () => announce(officeText),
  );
  let lastWrittenView = "";
  $effect(() => {
    if (!isConnected || !isLastViewRestored) return;
    // The board is never the last view (0027/PB-7): the state holds
    // the last of Office and Agents.
    const next = toLastView(windowStore.state, panel.projectChoice);
    // Opening the board changes nothing that is stored, so it writes nothing.
    const key = JSON.stringify(next);
    if (key === lastWrittenView) return;
    lastWrittenView = key;
    lastView.write(next);
  });
  // The app-close moment flushes a held write (D6). The visibilitychange
  // path covers webview suspension; `pagehide` covers actual teardown.
  function onVisibility(): void {
    if (document.visibilityState === "hidden") lastView.close();
  }
  function onPageHide(): void {
    lastView.close();
  }
  $effect(() => {
    document.addEventListener("visibilitychange", onVisibility);
    window.addEventListener("pagehide", onPageHide);
    return () => {
      document.removeEventListener("visibilitychange", onVisibility);
      window.removeEventListener("pagehide", onPageHide);
    };
  });

  // The office clears its selection when the agent is deleted, and the
  // window follows.
  $effect(() => {
    if (panel.office.snapshot.phase !== "ready") return;
    const { agents, archivedAgents } = panel.office.snapshot;
    const agentIds = agents.map((agent) => agent.id);
    const archivedAgentIds = archivedAgents.map((agent) => agent.id);
    untrack(() => windowStore.forgetMissingAgent(agentIds, archivedAgentIds));
  });

  const shownView = $derived(windowStore.state.middleView);
  let agentRegion = $state<HTMLElement | null>(null);
  // The board owns the open card page; the window gives it its region (0104).
  let cardPage = $state.raw<Snippet | null>(null);

  const isKnownAgent = (agentId: string) =>
    panel.office.snapshot.agents.some((agent) => agent.id === agentId);
  const isRunning = (agentId: string) =>
    panel.office.snapshot.agents.some(
      (agent) => agent.id === agentId && isActive(agent.status),
    );
  // "Keep writing" shows the card that the question named (0104/FR-010).
  function showOpenCard(): void {
    const { middleView, shownFileTab } = windowStore.state;
    if (middleView !== "tasks" || shownFileTab !== null) {
      windowStore.openView("tasks");
    }
  }

  /**
   * What the Tasks view says until the person leaves it, also to a file tab
   * over it, or chooses a project.
   */
  let choiceChangeText = $state<string | null>(null);
  $effect(() => {
    const isTasksViewShown =
      shownView === "tasks" && windowStore.state.shownFileTab === null;
    if (!isTasksViewShown) choiceChangeText = null;
  });

  function chooseTasksProject(choice: string | null): void {
    choiceChangeText = null;
    panel.setProjectChoice(choice);
  }

  /**
   * Shows the Tasks view from the cork board of a team floor, with focus at
   * its heading. A project choice that hides all tasks of the team gives way
   * to every project, and the view says so (0115/FR-007).
   */
  function showTasks({ tasks, teamName, label }: Floor): void {
    const { projects } = panel.office.snapshot;
    const choice = effectiveChoice(projects, panel.projectChoice);
    const chosen = projects.find(({ id }) => id === choice);
    if (
      chosen !== undefined &&
      isEveryTaskHidden(tasks, boardSnapshot.cards, chosen.id)
    ) {
      panel.setProjectChoice(null);
      choiceChangeText = allProjectsShownText(chosen.name, teamName ?? label);
    }
    windowStore.openView("tasks");
    void tick().then(() => middleHeading()?.focus());
  }

  // Opening an agent closes the card page, which holds the same place
  // (0104/FR-003).
  function leaveCardPage(then: () => void): void {
    if (!windowStore.state.isCardPageShown) return then();
    void panel.cardPage.leave(() => {
      panel.cardPage.open(null);
      void tick().then(then);
    }, true);
  }

  const actions = createAgentActions({
    window: windowStore,
    leaveSettings,
    leaveCardPage,
    hasNextThatNeedsYou: () =>
      needsYouSnapshot.items.some((item) => isKnownAgent(item.agent_id)),
    takeNextThatNeedsYou: () => panel.needsYou.takeTop(isKnownAgent),
    selectInOffice: panel.office.controller.select,
    readNotifications: panel.notifications.readAgent,
    whenWindowFocused,
    showOpened: createShowOpenedAgent(() => agentRegion, isRunning),
  });
  // A control that opens an agent is the origin of the opening (0031 D12).
  const openFrom = (kind: string) => (agentId: string, control: HTMLElement) =>
    actions.open(agentId, originOf(kind, agentId, control));

  // A notification that names a schedule opens the Schedules view with that
  // row in sight; the name lasts only until the view is left.
  let highlightedScheduleName = $state<string | null>(null);
  $effect(() => {
    if (shownView !== "schedules") highlightedScheduleName = null;
  });
  let notificationSnapshot = $state(INITIAL_NOTIFICATIONS);
  $effect(() =>
    panel.notifications.subscribe((next) => (notificationSnapshot = next)),
  );

  // What the person asked for waits here while the window asks whether unsaved
  // settings of the selected agent may go (0031 and 0040 US2 scenario 5).
  let pendingLeave = $state.raw<(() => void) | null>(null);
  const unsavedAgentName = $derived(
    panel.office.snapshot.agents.find(
      (agent) => agent.id === windowStore.state.selectedAgentId,
    )?.name ?? "the agent",
  );

  function leaveSettings(leave: () => void): void {
    if (windowStore.state.hasUnsavedSettings) pendingLeave = leave;
    else leave();
  }

  // The open agent can go, or be archived, while the question shows; nothing
  // is left to discard then.
  $effect(() => {
    if (!windowStore.state.hasUnsavedSettings) pendingLeave = null;
  });

  function discardSettingsAndLeave(): void {
    const leave = pendingLeave;
    pendingLeave = null;
    leave?.();
  }

  function selectPlace(place: SelectedPlace): void {
    leaveSettings(() => windowStore.selectPlace(place));
  }
  let treeSnapshot = $state(INITIAL_HIERARCHY);
  $effect(() => hierarchy.subscribe((next) => (treeSnapshot = next)));
  const teamNames = $derived(
    new Map(treeSnapshot.tree.teams.map((team) => [team.id, team.name])),
  );
  // The board's notice and live region sit here, outside the board view, so
  // a change that the office did not confirm is still said after the view is
  // swapped for the not-reachable view (0028/FR-002).
  let boardSnapshot = $state(INITIAL_BOARD);
  $effect(() => panel.board.subscribe((next) => (boardSnapshot = next)));

  // The Report window reads the kinds of the agents when it opens; only
  // the kinds reach an issue, and none while the app is not connected.
  setAgentKindsSource(() =>
    isConnected && panel.office.snapshot.phase === "ready"
      ? agentKindsOf(panel.office.snapshot.agents.map((agent) => agent.command))
      : null,
  );

  // The setup shows above the Office view and leaves the person there
  // (0078/FR-001, 0078/FR-008), also when it opened from Settings.
  let isSetupOpen = $state(false);
  $effect(() => panel.setup.subscribe((next) => (isSetupOpen = next.isOpen)));
  let wasSetupOpen = false;
  $effect(() => {
    if (isSetupOpen === wasSetupOpen) return;
    wasSetupOpen = isSetupOpen;
    untrack(() => windowStore.openView("office"));
    if (!isSetupOpen) void tick().then(() => middleHeading()?.focus());
  });

  onMount(() => {
    void connection.start();
    void panel.office.controller.watch();
    void panel.notifications.watch();
    void panel.hold.watch();
    void panel.resume.watch();
    void panel.sweep.watch();
    void panel.sleep.watch();
    void panel.secrets.watch();
    void panel.ceoGuide.watch();
    void panel.temps.watch();
    void panel.schedules.watch();
    void panel.needsYou.watch();
    void panel.waiting.watch();
    void trays.watch();
    void hierarchy.watch();
    void panel.templates.watch();
    void panel.board.watch();
    void panel.setup.watch();
    void panel.backup.watch();
    void panel.protection.watch();
    void panel.memory.watch();
    void panel.meaning.watch();
    void osNotificationTap();
  });

  function loadOffice(): void {
    void panel.office.controller.load();
    void panel.notifications.load();
    void panel.hold.load();
    void panel.sweep.load();
    void panel.needsYou.load();
    void hierarchy.load();
    void panel.templates.load();
    void panel.board.load();
    void panel.schedules.refresh();
    void panel.setup.connect();
    void panel.memory.load();
  }

  // The office is loaded again on each new connection, because events that
  // arrived while the app was disconnected are lost.
  $effect(() => {
    if (isConnected) {
      loadOffice();
      trays.recheckLocked();
      // The person's shortcuts apply in the scene too, so the one shared
      // copy loads before any view needs it.
      void loadShortcuts(client);
      // A report that fails goes again at the next connection; until then the
      // agents keep the language that the office knows (0099/FR-001).
      reportSystemLanguage(client, navigator.language).catch(() => {});
    }
  });

  // An import replaces the whole office, so every store reads it again, and
  // a window that stayed open shows the imported office (0061 D17).
  $effect(() => panel.backup.whenReplaced(loadOffice));

  // The window title shows the count in both views (0008 D7, FR-009). The
  // title is set by the core, which takes only the number.
  let needsYouSnapshot = $state(INITIAL_NEEDS_YOU);
  $effect(() => panel.needsYou.subscribe((next) => (needsYouSnapshot = next)));
  // The panel's rows drop items of agents that are gone, so the title counts
  // the same items.
  // The list and the detail of the Needs you view live in two regions, so the
  // screen's state and its entries are here (0107/FR-009).
  const needsYouScreen = createNeedsYouScreen();
  const needsYouEntries = $derived(
    needsYouEntriesOf(needsYouSnapshot, panel.office.snapshot, teamNames),
  );
  const isNeedsYouShown = $derived(
    windowStore.state.middleView === "needs-you" &&
      windowStore.state.shownFileTab === null,
  );
  // Also with no entry, for the notice of an item that left (FR-011).
  const hasNeedsYouDetail = $derived(
    isNeedsYouShown &&
      (needsYouEntries.length > 0 ||
        needsYouScreen.held !== null ||
        needsYouScreen.notice !== null),
  );
  /** With room beside the list, the view shows the first item (FR-009). */
  function openDetail(entries: ViewEntry[]): void {
    const hasRoom = windowStore.state.layoutMode !== "one";
    needsYouScreen.open(entries, hasRoom);
    if (hasRoom && needsYouScreen.held !== null) windowStore.showDetail();
  }

  $effect(() => {
    if (!isNeedsYouShown) return;
    untrack(() => openDetail(needsYouEntries));
  });
  // A view that opens before the first list takes its first item later, but
  // never the place of an agent that the person uses.
  $effect(() => {
    const entries = needsYouEntries;
    untrack(() => {
      needsYouScreen.follow(entries);
      const isEmpty =
        needsYouScreen.held === null && needsYouScreen.notice === null;
      const isAgentInUse = windowStore.state.isAgentOverDetail;
      if (isNeedsYouShown && isEmpty && !isAgentInUse) openDetail(entries);
    });
  });

  function showEntry(entry: ViewEntry): void {
    needsYouScreen.show(entry);
    windowStore.showDetail();
    if (windowStore.state.layoutMode !== "one") return;
    void tick().then(() =>
      document.querySelector<HTMLElement>("[data-detail-heading]")?.focus(),
    );
  }

  async function backToList(): Promise<void> {
    const key = needsYouScreen.held?.key;
    windowStore.showMiddleRegion();
    await tick();
    const row =
      key === undefined
        ? null
        : document.querySelector<HTMLElement>(
            `[data-needs-you-key="${CSS.escape(key)}"]`,
          );
    if (row === null) middleHeading()?.focus();
    else row.focus();
  }

  function focusListHeading(): void {
    windowStore.showMiddleRegion();
    void tick().then(() => middleHeading()?.focus());
  }

  // The graph and what stands beside it live in two regions (0119/FR-013).
  let memoryNews = $state.raw(NO_NEWS);
  $effect(() => panel.memory.subscribe((next) => (memoryNews = next)));
  const places = $derived(
    memoryPlaces(panel.office.snapshot.projects, treeSnapshot.tree.teams),
  );
  const memoryCount = $derived(waitingIn(places, memoryNews));
  let pointedEntryId = $state<string | null>(null);
  const isMemoryShown = $derived(
    windowStore.state.middleView === "memory" &&
      windowStore.state.shownFileTab === null,
  );
  $effect(() => {
    if (!isMemoryShown) return;
    untrack(() => {
      if (hasMemorySide) windowStore.showDetail();
    });
  });
  let windowWidth = $state(window.innerWidth);
  const hasMemorySide = $derived(
    hasRoomBesideGraph(windowWidth, windowStore.state.layoutMode),
  );

  // Requests that wait for a decision count too (0107/SC-007).
  const needsYouCount = $derived(needsYouEntries.length);
  // The window starts without a count, so a first count of 0 sends nothing.
  let titleCount = 0;
  $effect(() => {
    if (!isConnected || needsYouCount === titleCount) return;
    titleCount = needsYouCount;
    void setWindowTitleCount(needsYouCount);
  });

  const notificationRows = $derived(
    notificationSnapshot.rows.map((row) => ({
      id: row.id,
      text: rowText(row, row.agent_id !== null && isKnownAgent(row.agent_id)),
    })),
  );

  /**
   * A notification click reads that one row and opens what it names: the
   * schedule, or the agent when it still exists (0003/FR-009). A deleted
   * agent's row opens nothing, but the click still reads it.
   */
  function openNotification(notificationId: string): void {
    const row = notificationSnapshot.rows.find(
      (known) => known.id === notificationId,
    );
    if (row === undefined) return;
    void panel.notifications.read(notificationId);
    if (opensSchedules(row)) {
      highlightedScheduleName = row.agent_name;
      windowStore.openView("schedules");
    } else if (row.agent_id !== null && isKnownAgent(row.agent_id)) {
      // The view shows the middle region, so the agent opens after it and
      // keeps the one-region layout on the agent (0033/FR-004).
      windowStore.openView("organization");
      actions.open(row.agent_id);
    }
  }

  const GONE_AGENT_TEXT = "The agent of the notification is gone or archived.";
  /** A tapped agent that waits for the first list of the agents. */
  let tappedAgentId = $state<string | null>(null);
  /** Set by a tap whose agent is gone, until another view shows. */
  let isTappedAgentGone = $state(false);
  $effect(() => {
    if (shownView !== "needs-you") isTappedAgentGone = false;
  });
  const notificationNotices = $derived([
    ...(isTappedAgentGone ? [GONE_AGENT_TEXT] : []),
    ...(notificationSnapshot.notShownReason === null
      ? []
      : [
          `Your desktop does not show the notifications of the office: ${notificationSnapshot.notShownReason}`,
        ]),
  ]);

  /** Opens the tapped notification's agent, or says that it is gone (D7). */
  function openTapped(agentId: string): void {
    if (isKnownAgent(agentId)) {
      actions.openFromNotification(agentId);
      return;
    }
    windowStore.openView("needs-you");
    isTappedAgentGone = true;
    announce(GONE_AGENT_TEXT);
  }
  // A tap can start the app, so it comes before the office knows its agents.
  $effect(() => {
    if (tappedAgentId === null || panel.office.snapshot.phase !== "ready") {
      return;
    }
    const agentId = tappedAgentId;
    tappedAgentId = null;
    untrack(() => openTapped(agentId));
  });
  async function osNotificationTap(): Promise<void> {
    await panel.notifications.onTap((agentId) => {
      tappedAgentId = agentId;
    });
  }
</script>

{#snippet character(agent: Agent)}
  <Character command={agent.command} status={agent.status} />
{/snippet}

{#snippet assigneePicture(look: { command: string; status: string })}
  <Character command={look.command} status={look.status} />
{/snippet}

{#snippet needsYouDetail()}
  <NeedsYouDetail
    entries={needsYouEntries}
    screen={needsYouScreen}
    controller={panel.needsYou}
    onopen={(agentId, control) =>
      actions.look(agentId, originOf("needs-you-item", agentId, control))}
    onback={windowStore.state.layoutMode === "one" ? backToList : null}
    onlast={focusListHeading}
    onannounce={announce}
  />
{/snippet}

{#snippet agentFace(agentId: string)}
  {@const agent = panel.office.snapshot.agents.find(
    (known) => known.id === agentId,
  )}
  {#if agent !== undefined}{@render character(agent)}{/if}
{/snippet}

{#snippet memorySide()}
  <MemorySide
    memory={panel.memory}
    {places}
    onpoint={(entryId) => (pointedEntryId = entryId)}
    onback={null}
  />
{/snippet}

{#snippet middle(building: Building)}
  {#if boardSnapshot.notice !== null}
    <div class="mx-auto flex max-w-6xl flex-col gap-3 px-6 pt-6">
      <FailureMessage
        lead="The board did not keep a change."
        message={boardSnapshot.notice}
        isAnnounced={false}
      />
      <div>
        <Button variant="secondary" onclick={panel.board.dismissNotice}>
          Dismiss
        </Button>
      </div>
    </div>
  {/if}
  {#if shownView === "office"}
    <BuildingView
      {panel}
      {hierarchy}
      {building}
      needsYou={needsYouSnapshot}
      projectChoice={panel.projectChoice}
      onProjectChoice={panel.setProjectChoice}
      selectedAgentId={windowStore.state.selectedAgentId}
      onopen={openFrom("desk")}
      onopentasks={showTasks}
      onselect={actions.select}
      onannounce={announce}
      {isLastViewRestored}
      sceneCheck={windowStore.state.sceneCheck}
      {appVersion}
      onSceneCheck={windowStore.setSceneCheck}
      bind:sceneState
      bind:openFloorMenuFromList
      isFloorsListHidden={windowStore.state.layoutMode === "icons"}
      bind:searchText={() => windowStore.state.search, windowStore.setSearch}
    />
  {:else if shownView === "organization"}
    <OrganizationView
      store={panel}
      {hierarchy}
      needsYouItems={needsYouSnapshot.items}
      {character}
      selectedAgentId={windowStore.state.selectedAgentId}
      selectedPlace={windowStore.state.selectedPlace}
      statusFilter={windowStore.state.statusFilter}
      onstatusfilter={windowStore.setStatusFilter}
      onopen={openFrom("row")}
      onselect={actions.select}
      onselectplace={selectPlace}
      onannounce={announce}
      bind:searchText={() => windowStore.state.search, windowStore.setSearch}
    />
  {:else if shownView === "tasks"}
    <BoardView
      controller={panel.board}
      page={panel.cardPage}
      projects={panel.office.snapshot.projects}
      agents={panel.office.snapshot.agents}
      archivedAgents={panel.office.snapshot.archivedAgents}
      {assigneePicture}
      projectChoice={effectiveChoice(
        panel.office.snapshot.projects,
        panel.projectChoice,
      )}
      onprojectchoice={chooseTasksProject}
      {choiceChangeText}
      oncardpage={(page) => (cardPage = page)}
    />
  {:else if shownView === "memory"}
    <MemoryView
      memory={panel.memory}
      {places}
      arePlacesKnown={panel.office.snapshot.phase === "ready" &&
        treeSnapshot.phase === "ready"}
      pointedKey={pointedEntryId}
      hasSide={hasMemorySide}
      face={agentFace}
      onshowside={windowStore.showDetail}
    />
  {:else if shownView === "needs-you"}
    <NeedsYouView
      entries={needsYouEntries}
      screen={needsYouScreen}
      {notificationNotices}
      agents={panel.office.snapshot.agents}
      {character}
      {shortWait}
      onshow={showEntry}
    />
  {:else if shownView === "templates"}
    <TemplatesView controller={panel.templates} />
  {:else if shownView === "temps"}
    <TempsView controller={panel.temps} />
  {:else if shownView === "schedules"}
    <SchedulesView
      controller={panel.schedules}
      agents={panel.office.snapshot.agents}
      tree={treeSnapshot.tree}
      onopenagent={openFrom("schedule")}
      onopentemps={() => windowStore.openView("temps")}
      highlightName={highlightedScheduleName}
    />
  {:else if shownView === "notifications"}
    <NotificationsView rows={notificationRows} onopen={openNotification} />
  {:else if shownView === "about"}
    <AboutView />
  {:else}
    <SettingsView store={panel} onannounce={announce} />
  {/if}
{/snippet}

{#if snapshot.coreError === null && isConnected}
  <Window
    store={panel}
    {hierarchy}
    {windowStore}
    {trays}
    {actions}
    {needsYouCount}
    {memoryCount}
    {middle}
    {cardPage}
    detail={isMemoryShown && hasMemorySide
      ? memorySide
      : hasNeedsYouDetail
        ? needsYouDetail
        : null}
    announcement={officeAnnouncement}
    announcementCount={officeAnnouncementCount}
    onannounce={announce}
    {announceOfficeText}
    onfloormenu={(floorId, anchor) => openFloorMenuFromList?.(floorId, anchor)}
    bind:agentRegion
  >
    {#snippet banner()}
      <LoginStartPanel {client} />
    {/snippet}
  </Window>
  {#if isSetupOpen}
    <SetupWizard controller={panel.setup} />
  {/if}
  {#if pendingLeave !== null}
    <ConfirmDialog
      text={{
        title: "Discard changes?",
        body: `The settings of ${unsavedAgentName} have changes that are not saved.`,
        confirmLabel: "Discard changes",
        isDestructive: true,
      }}
      onconfirm={discardSettingsAndLeave}
      oncancel={() => (pendingLeave = null)}
    />
  {/if}
{:else}
  <main>
    {#if snapshot.coreError !== null}
      <StatusPanel title="The app core did not answer" icon="warning">
        <FailureMessage
          lead="No connection to the desktop core."
          message="Open office-harness from its own window. A browser tab has no desktop core."
        />
      </StatusPanel>
    {:else if snapshot.state.status === "loading"}
      <LoadingView />
    {:else if snapshot.state.status === "busy"}
      <BusyView />
    {:else if snapshot.state.status === "not_reachable"}
      <NotReachableView
        action={snapshot.action}
        onstart={connection.startServer}
      />
    {:else if snapshot.state.status === "not_authorized"}
      <NotAuthorizedView onretry={connection.retry} />
    {:else if snapshot.state.status === "version_mismatch"}
      <VersionMismatchView
        serverVersion={snapshot.state.server_version}
        appVersion={snapshot.state.app_version}
        canRestart={snapshot.state.can_restart}
        action={snapshot.action}
        onrestart={connection.restartServer}
      />
    {/if}
  </main>
{/if}
<!-- The open board view speaks for itself, so that its form dialog can hold
  the region while it is open. This one is for a result after the view is
  left. It mounts empty, as soon as the view closes with a change in flight
  or a notice pending, because a region that is inserted with its text is
  often not reported; it speaks only what comes after it mounted. -->
{#if !boardSnapshot.isViewOpen && (boardSnapshot.hasChangesInFlight || boardSnapshot.notice !== null)}
  <BoardAnnouncer
    announcement={boardSnapshot.announcement}
    count={boardSnapshot.announcementCount}
  />
{/if}
<svelte:window
  bind:innerWidth={windowWidth}
  ondragover={refuseFileDrag}
  ondrop={refuseFileDrop}
/>
<!-- Outside the window and the connection states, so that it can ask from
  every view and without a connection (0104/FR-010). -->
<CardLeaveQuestion
  store={panel.cardPage}
  controller={panel.board}
  onkeep={showOpenCard}
/>
<!-- One Report window for every Report button of the app (0072/FR-004). -->
{#if shownReport() !== null}
  <ReportWindow request={shownReport()!} onclose={closeReport} />
{/if}
