<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { onMount, untrack } from "svelte";
  import { createTauriCoreClient, setWindowTitleCount } from "./core/api";
  import { sharedFocusShortcut } from "./core/shortcuts";
  import {
    createConnectionStore,
    BusyView,
    LoadingView,
    NotReachableView,
    VersionMismatchView,
  } from "./core/connection";
  import { LoginStartPanel, NotAuthorizedView } from "./modules/access";
  import {
    createPanelStore,
    effectiveChoice,
    NeedsYouView,
    PanelView,
    SettingsView,
    type OpenView,
  } from "./modules/panel";
  import { BoardAnnouncer, BoardView, INITIAL_BOARD } from "./modules/board";
  import { SceneView } from "./modules/office-scene";
  import { createLastViewWriter } from "./modules/office-scene/state/last-view";
  import {
    INITIAL_NOTIFICATIONS,
    NotificationsView,
    opensSchedules,
    rowText,
    type LastView,
  } from "./modules/notification";
  import { SafetyView } from "./modules/hold";
  import { SchedulesView } from "./modules/schedule";
  import { TempsView } from "./modules/temps";
  import {
    createHierarchyController,
    HierarchyView,
    INITIAL_HIERARCHY,
  } from "./modules/hierarchy";
  import {
    CreateFromTemplateDialog,
    INITIAL_TEMPLATES,
    TemplatesView,
  } from "./modules/template";
  import Window from "./shell/window.svelte";
  import { createWindowStore } from "./shell/window-store.svelte";
  import type { MiddleView } from "./shell/window-state";
  import FailureMessage from "$shared/ui/failure-message.svelte";
  import StatusPanel from "$shared/ui/status-panel.svelte";
  import Button from "$shared/ui/button.svelte";

  const client = createTauriCoreClient();
  const connection = createConnectionStore(client);
  const panel = createPanelStore(client);
  const hierarchy = createHierarchyController(client);
  const snapshot = $derived(connection.snapshot);
  const isConnected = $derived(snapshot.state.status === "connected");

  // The shell owns the open view (0005 D6) and is the one writer of
  // `last_view` (the `view` field, MODIFIED 0003/FR-008), at most once per
  // second and on close. The shell restores the stored view once at the
  // office's first ready, whichever view is open, and only then does
  // recording begin, so the restore's read cannot be clobbered by an eager
  // write.
  const openView = $derived(panel.openView);
  const lastView = createLastViewWriter(client);
  $effect(() => {
    if (panel.office.snapshot.phase === "ready") void panel.restoreLastView();
  });
  // The write rides the connection and the panel's restore, not the mount: a
  // pre-connection shell (not reachable, unauthorized, version mismatch)
  // sends no request at all, as the office and hierarchy loads hold to below.
  // The scene's open desk is the terminal that is open in the scene; the
  // panel's is its selected agent's embedded terminal (D6). The scene
  // reports its desk through the bindable `openAgentId` prop, and the
  // shell derives the panel side per view so the value never outlives the
  // view that owns it.
  let openAgentId = $state<string | null>(null);
  let lastWrittenView = "";
  $effect(() => {
    panel.setSceneOpenAgent(openView === "scene" ? openAgentId : null);
  });
  $effect(() => {
    // The board is never the last view: the app opens the panel or the scene
    // again (0027/PB-7), so while it is open the view it was opened from is
    // written, with the project choice that a pick in the board changed.
    if (!isConnected || !panel.lastView.isRestored) return;
    const storedView = panel.storedView;
    const terminalOpen =
      storedView === "scene"
        ? openAgentId !== null
        : panel.office.snapshot.selectedAgentId !== null &&
          panel.office.snapshot.details !== null;
    const next: LastView = {
      project: panel.projectChoice,
      // The scene never changes the selection, so the agent is the panel's
      // in both views (0003 FR-008: the value restores the panel's place).
      agent: panel.office.snapshot.selectedAgentId,
      terminal_open: terminalOpen,
      view: storedView === "scene" ? "office" : "agents",
      agent_tab: terminalOpen ? "terminal" : "details",
    };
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

  // The old screens are still driven by the panel store's open view. The
  // window and the store follow each other, each effect tracking only the
  // side that changed, so a view without an old screen leaves the store alone.
  const windowStore = createWindowStore();
  const OLD_VIEW_OF: Partial<Record<MiddleView, OpenView>> = {
    office: "scene",
    agents: "panel",
    tasks: "board",
  };
  const WINDOW_VIEW_OF: Record<OpenView, MiddleView> = {
    scene: "office",
    panel: "agents",
    board: "tasks",
  };
  $effect(() => {
    const oldView = OLD_VIEW_OF[windowStore.state.middleView];
    if (oldView !== undefined && untrack(() => panel.openView) !== oldView) {
      panel.switchView(oldView);
    }
  });
  $effect(() => {
    const view = WINDOW_VIEW_OF[openView];
    if (untrack(() => windowStore.state.middleView) !== view) {
      windowStore.openView(view);
    }
  });

  const shownView = $derived(windowStore.state.middleView);
  let agentRegion = $state<HTMLElement | null>(null);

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

  // The create-from-template dialog opens beside the hierarchy's create
  // buttons (0009 D8). The controllers' snapshots are plain values, so each
  // subscribes into runes state.
  let isCreatingFromTemplate = $state(false);
  let templateSnapshot = $state(INITIAL_TEMPLATES);
  $effect(() => panel.templates.subscribe((next) => (templateSnapshot = next)));
  let treeSnapshot = $state(INITIAL_HIERARCHY);
  $effect(() => hierarchy.subscribe((next) => (treeSnapshot = next)));
  // The board's notice and live region sit here, outside the board view, so
  // a change that the office did not confirm is still said after the view is
  // swapped for the not-reachable view (0028/FR-002).
  let boardSnapshot = $state(INITIAL_BOARD);
  $effect(() => panel.board.subscribe((next) => (boardSnapshot = next)));

  onMount(() => {
    void connection.start();
    void panel.office.controller.watch();
    void panel.notifications.watch();
    void panel.hold.watch();
    void panel.resume.watch();
    void panel.sweep.watch();
    void panel.sleep.watch();
    void panel.secrets.watch();
    void panel.temps.watch();
    void panel.schedules.watch();
    void panel.needsYou.watch();
    void hierarchy.watch();
    void panel.templates.watch();
    void panel.board.watch();
    void osNotificationTap();
  });

  // The office is loaded again on each new connection, because events that
  // arrived while the app was disconnected are lost.
  $effect(() => {
    if (isConnected) {
      void panel.office.controller.load();
      void panel.notifications.load();
      void panel.hold.load();
      void panel.sweep.load();
      void panel.needsYou.load();
      void hierarchy.load();
      void panel.templates.load();
      void panel.board.load();
      // The jump key is unbound while the focus shortcut holds it, in the
      // scene too, so the shared copy loads before any view needs it.
      void sharedFocusShortcut(client);
    }
  });

  // The window title shows the count in both views (0008 D7, FR-009). The
  // title is set by the core, which takes only the number.
  let needsYouAgentIds = $state<string[]>([]);
  $effect(() =>
    panel.needsYou.subscribe(
      (next) => (needsYouAgentIds = next.items.map((item) => item.agent_id)),
    ),
  );
  // The panel's rows drop items of agents that are gone, so the title counts
  // the same items.
  const needsYouCount = $derived(
    needsYouAgentIds.filter((agentId) =>
      panel.office.snapshot.agents.some((agent) => agent.id === agentId),
    ).length,
  );
  // The window starts without a count, so a first count of 0 sends nothing.
  let titleCount = 0;
  $effect(() => {
    if (!isConnected || needsYouCount === titleCount) return;
    titleCount = needsYouCount;
    void setWindowTitleCount(needsYouCount);
  });

  const isKnownAgent = (agentId: string) =>
    panel.office.snapshot.agents.some((agent) => agent.id === agentId);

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
      showAgent(row.agent_id);
    }
  }

  // The selected agent shows in the agent region; the Agents view comes
  // forward beside it.
  function showAgent(agentId: string): void {
    panel.office.controller.select(agentId);
    windowStore.openView("agents");
  }

  /** Opens the tapped notification's agent, when it still exists (D7). */
  async function osNotificationTap(): Promise<void> {
    await panel.notifications.onTap((agentId) => {
      if (isKnownAgent(agentId)) panel.office.controller.select(agentId);
    });
  }
</script>

{#snippet middle()}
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
    <SceneView
      store={panel.office}
      {hierarchy}
      projectChoice={panel.projectChoice}
      onProjectChoice={panel.setProjectChoice}
      bind:openAgentId
      onreopen={(agentId) => void panel.notifications.readAgent(agentId)}
      needsYou={panel.needsYou}
      sleep={panel.sleep}
    />
  {:else if shownView === "agents"}
    <PanelView store={panel} {hierarchy} {agentRegion} />
  {:else}
    <div class="mx-auto max-w-6xl p-6">
      {#if shownView === "tasks"}
        <BoardView
          controller={panel.board}
          projects={panel.office.snapshot.projects}
          agents={panel.office.snapshot.agents}
          projectChoice={effectiveChoice(
            panel.office.snapshot.projects,
            panel.projectChoice,
          )}
          onprojectchoice={panel.setProjectChoice}
          onback={() => windowStore.openView("agents")}
        />
      {:else if shownView === "needs-you"}
        <NeedsYouView store={panel} />
      {:else if shownView === "team"}
        <HierarchyView
          controller={hierarchy}
          agents={panel.office.snapshot.agents}
          projects={panel.office.snapshot.projects}
          selectedAgentId={panel.office.snapshot.selectedAgentId}
          onselect={panel.office.controller.select}
          oncreatefromtemplate={() => (isCreatingFromTemplate = true)}
        />
      {:else if shownView === "templates"}
        <TemplatesView
          controller={panel.templates}
          onback={() => windowStore.openView("agents")}
        />
      {:else if shownView === "temps"}
        <TempsView controller={panel.temps} />
      {:else if shownView === "schedules"}
        <SchedulesView
          controller={panel.schedules}
          agents={panel.office.snapshot.agents}
          highlightName={highlightedScheduleName}
        />
      {:else if shownView === "notifications"}
        <NotificationsView rows={notificationRows} onopen={openNotification} />
      {:else if shownView === "safety"}
        <SafetyView controller={panel.hold} />
      {:else}
        <SettingsView store={panel} />
      {/if}
    </div>
  {/if}
{/snippet}

{#if snapshot.coreError === null && isConnected}
  <Window
    store={panel}
    {hierarchy}
    {windowStore}
    {needsYouCount}
    {middle}
    bind:agentRegion
  />
  {#if isCreatingFromTemplate}
    <CreateFromTemplateDialog
      controller={panel.templates}
      templates={templateSnapshot.templates}
      tree={treeSnapshot.tree}
      agents={panel.office.snapshot.agents}
      projects={panel.office.snapshot.projects}
      onclose={() => (isCreatingFromTemplate = false)}
    />
  {/if}
  <LoginStartPanel {client} />
{:else}
  <main>
    {#if snapshot.coreError !== null}
      <StatusPanel title="The app core did not answer">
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
