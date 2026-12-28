<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<!--
  The Office view: the building with its floors and desks, the project
  switcher, and the search. It does not restore `last_view`; the shell does.
  A desk opens or selects an agent in the agent region and embeds no terminal.
-->
<script lang="ts">
  import { tick, untrack } from "svelte";
  import AgentSearch from "$shared/ui/agent-search.svelte";
  import Button from "$shared/ui/button.svelte";
  import FailureMessage from "$shared/ui/failure-message.svelte";
  import ReportButton from "$shared/ui/report-button.svelte";
  import ViewHeader from "$shared/ui/view-header.svelte";
  import {
    INITIAL_HIERARCHY,
    type HierarchyController,
  } from "../../modules/hierarchy";
  import type { NeedsYouSnapshot } from "../../modules/needs-you";
  import {
    currentSceneCheck,
    type SceneCheck,
  } from "../../modules/notification";
  import {
    RowActionHost,
    rowActions,
    type FloorEntries,
    type MenuAnchor,
    type RowActionSubject,
  } from "../../modules/organization";
  import {
    effectiveChoice,
    projectNameOf,
    ProjectSwitcher,
    type PanelStore,
  } from "../../modules/panel";
  import type { Building, Desk, Floor as FloorModel } from "./building";
  import { deskActionRow } from "./desk-actions";
  import {
    deskGoneAnnouncement,
    deskKey,
    tabStopDesk,
    type FloorRows,
  } from "./desk-focus";
  import { deskFacts } from "./desk-text";
  import { floorActions, floorRequestOf } from "./floor-actions";
  import IsometricBuilding from "./isometric/isometric-building.svelte";
  import { isometricLayout } from "./isometric/isometric-layout";
  import SceneCheckCanvas from "./isometric/scene-check-canvas.svelte";
  import {
    nextSceneState,
    officeShowOf,
    officeTextOf,
    PREPARING_LIMIT_MS,
    PREPARING_TEXT,
    preparingCauseOf,
    REPORT_REASONS,
    SCENE_ERROR_NAME,
    sceneStateAtStart,
    type CheckStage,
    type SceneEvent,
    type SceneState,
  } from "./isometric/scene-state";
  import { isNextWaitingKey, nextWaiting, noWaitingText } from "./next-waiting";
  import { isDefaultMenuAllowed, type MenuSelection } from "./menu-guard";
  import { isPointInRect, pointerAnchorOf } from "./pointer-anchor";
  import RenameAgentDialog from "./rename-agent-dialog.svelte";
  import { revealDesk } from "./show-floor";

  interface Props {
    /** The panel store: the office, and the project choice the menu's dialogs use. */
    panel: PanelStore;
    /** The hierarchy the menu's stop, archive, and place dialogs act through. */
    hierarchy: HierarchyController;
    /** The floors and desks that the window built for the choice and the search. */
    building: Building;
    needsYou: NeedsYouSnapshot;
    /** The project choice the panel store holds; null is "All projects". */
    projectChoice: string | null;
    onProjectChoice: (choice: string | null) => void;
    /** The agent region's agent, whose desk shows as selected. */
    selectedAgentId: string | null;
    /** Click or Enter on a desk: opens the agent in the agent region. */
    onopen: (agentId: string, control: HTMLElement) => void;
    /** A press on the cork board of a team: shows the Tasks view. */
    onopentasks: (floor: FloorModel) => void;
    /** Space on a desk: selects the agent and keeps focus on the desk. */
    onselect: (agentId: string) => void;
    /** The search for an agent by name; the window keeps it across views. */
    searchText: string;
    /** Says a text through the window's one live region. */
    onannounce: (text: string) => void;
    /** False until the stored last view is read, so the check result is not known yet. */
    isLastViewRestored: boolean;
    /** The stored result of the scene's speed check, or null (0051/FR-006). */
    sceneCheck: SceneCheck | null;
    /** The version of the running app, or null until it is read. */
    appVersion: string | null;
    onSceneCheck: (check: SceneCheck) => void;
    /**
     * Whether this computer shows the scene, or null before the first show.
     * The window keeps it across views, so a loss of this session holds
     * until "Try again" (0051/FR-005).
     */
    sceneState: SceneState | null;
    /**
     * Set while the view shows: opens the menu of a floor for an entry of the
     * Floors list, which lives outside the view (0075/FR-003).
     */
    openFloorMenuFromList?:
      ((floorId: string, anchor: MenuAnchor) => void) | null;
    /**
     * True while the Floors list is hidden (the icon layout): the keyboard has
     * no entry for a floor menu then, so the desk menu carries its floor's
     * entries and a floor with no desk is a tab stop.
     */
    isFloorsListHidden: boolean;
  }

  let {
    panel,
    hierarchy,
    building,
    needsYou,
    projectChoice,
    onProjectChoice,
    selectedAgentId,
    onopen,
    onopentasks,
    onselect,
    onannounce,
    isLastViewRestored,
    sceneCheck,
    appVersion,
    onSceneCheck,
    sceneState = $bindable(),
    openFloorMenuFromList = $bindable(null),
    isFloorsListHidden,
    searchText = $bindable(),
  }: Props = $props();

  const HEADING_ID = "building-heading";
  const NEXT_WAITING_HINT_ID = "next-waiting-hint";
  const NO_WAITING_SHOWN_MS = 5_000;
  const AGENT_GONE_TEXT = "The agent is gone";
  const ROW_KEY_PREFIX = "agent:";
  const FLOOR_KEY_PREFIX = "floor:";
  const MENU_SELECTOR = '[role="menu"]';
  const FLOOR_SELECTOR = '[role="group"][data-floor]';
  // The terminal and the dialogs keep the page's own menu: its copy and paste
  // are what a user of a terminal or a form reaches for (0075/D7).
  const OWN_MENU_SELECTOR =
    '[data-region="agent"], dialog, [role="dialog"], [role="alertdialog"]';

  // Tests set this window global before the page loads to show the scene
  // without room props (0064/A14); nothing in the app writes it.
  const arePropsShown =
    (window as Window & { __OFFICE_SCENE_PROPS__?: boolean })
      .__OFFICE_SCENE_PROPS__ !== false;

  let tree = $state(INITIAL_HIERARCHY.tree);
  $effect(() => hierarchy.subscribe((next) => (tree = next.tree)));

  const office = $derived(panel.office.snapshot);
  const hasOfficeControls = $derived(
    office.phase === "ready" && office.agents.length > 0,
  );
  const controller = $derived(panel.office.controller);

  // A choice that names a project the office no longer has shows every
  // project, as the Agents view does.
  const choice = $derived(effectiveChoice(office.projects, projectChoice));
  const itemOfAgent = $derived(
    new Map(needsYou.items.map((item) => [item.agent_id, item])),
  );

  // The view measures the area in which the floors scroll, which the scene
  // lays out its floors in.
  let buildingRoot = $state<HTMLElement | null>(null);
  const SCROLL_AREA_SELECTOR = "[data-scroll-area]";
  let floorAreaHeight = $state(0);
  // The header stays on top of the card, so what sticks or scrolls to
  // it starts below it.
  let headerHeight = $state(0);
  let headerElement = $state<HTMLElement | null>(null);
  $effect(() => {
    const area = buildingRoot?.closest<HTMLElement>(SCROLL_AREA_SELECTOR);
    if (!area) return;
    // At the narrow layouts the page scrolls, and the area is as tall as it.
    const measure = () =>
      (floorAreaHeight = Math.min(area.clientHeight, window.innerHeight));
    measure();
    const observer = new ResizeObserver(measure);
    observer.observe(area);
    window.addEventListener("resize", measure);
    return () => {
      observer.disconnect();
      window.removeEventListener("resize", measure);
    };
  });

  // The scene shows once the stored check result and the app version are
  // read, after a speed check of this computer, and gives way to an error
  // when the scene is not available (0051/FR-005).
  let buildingWidth = $state(0);
  $effect(() => {
    if (!isLastViewRestored || appVersion === null || sceneState !== null)
      return;
    sceneState = sceneStateAtStart(
      currentSceneCheck(
        untrack(() => sceneCheck),
        appVersion,
      ),
    );
  });
  function onSceneEvent(event: SceneEvent): void {
    if (sceneState === null) return;
    const step = nextSceneState(sceneState, event);
    sceneState = step.state;
    if (step.outcome !== null && appVersion !== null) {
      onSceneCheck({ ...step.outcome, app_version: appVersion });
    }
  }
  // The scene and its check report here; a failure carries its error.
  function onSceneReport(event: SceneEvent, error?: unknown): void {
    if (error !== undefined) {
      console.warn(
        "office-harness could not draw the isometric office:",
        event,
        error,
      );
    }
    onSceneEvent(event);
  }
  const officeShow = $derived(
    officeShowOf({ isLastViewRestored, appVersion, sceneState }),
  );
  const isCheckingScene = $derived(
    officeShow === "preparing" && sceneState?.kind === "preparing",
  );
  const unavailableReason = $derived(
    officeShow === "error" && sceneState?.kind === "unavailable"
      ? sceneState.reason
      : null,
  );
  // The Preparing text and the error show only where the view renders a
  // building, once the office is loaded (0070/D1).
  const isOfficeReady = $derived(office.phase === "ready");
  const shownStatusText = $derived(
    isOfficeReady ? officeTextOf(officeShow, sceneState) : null,
  );
  // Each text is said once each time it shows, through the one live region
  // of the window, so the visible text needs no role of its own (0070/D4).
  $effect(() => {
    const text = shownStatusText;
    if (text !== null) untrack(() => onannounce(text));
  });

  // The Preparing state may show for 10 s while the page is visible; a hidden
  // window draws no frames, so its time is not counted, and each new show
  // starts the count again (0070/D5, OD-1).
  let checkStage = $state<CheckStage | null>(null);
  let isPageShown = $state(!document.hidden);
  $effect(() => {
    const onVisibility = () => (isPageShown = !document.hidden);
    document.addEventListener("visibilitychange", onVisibility);
    return () => document.removeEventListener("visibilitychange", onVisibility);
  });
  $effect(() => {
    if (!isCheckingScene) checkStage = null;
  });
  const isPreparingCounted = $derived(
    shownStatusText === PREPARING_TEXT && isPageShown,
  );
  $effect(() => {
    if (!isPreparingCounted) return;
    const timer = window.setTimeout(endPreparing, PREPARING_LIMIT_MS);
    return () => window.clearTimeout(timer);
  });

  function onCheckStage(stage: CheckStage): void {
    checkStage = stage;
  }

  // The log names the step that was still waiting, so a slow read or load can
  // be told apart from a scene that failed (review N2).
  function endPreparing(): void {
    console.warn(
      "office-harness stopped preparing the 3D office after 10 s and stored that it cannot start; still waiting for:",
      preparingCauseOf({ isLastViewRestored, appVersion, checkStage }),
    );
    if (sceneState !== null) {
      onSceneEvent("preparing-timed-out");
      return;
    }
    sceneState = { kind: "unavailable", reason: "cannot_start" };
    if (appVersion !== null) {
      onSceneCheck({
        result: "unavailable",
        reason: "cannot_start",
        app_version: appVersion,
      });
    }
  }
  const isometric = $derived(
    officeShow === "scene" || isCheckingScene
      ? isometricLayout({
          building,
          width: buildingWidth,
          floorAreaHeight,
          hasProps: arePropsShown,
        })
      : null,
  );
  const checkViewHeight = $derived(
    isometric === null
      ? 0
      : Math.max(0, Math.min(floorAreaHeight - headerHeight, isometric.height)),
  );
  const floorRows = $derived(floorRowsOf(officeShow));

  // The Preparing state and the error have no desk, so the keys have no row
  // to move in.
  function floorRowsOf(show: typeof officeShow): FloorRows[] {
    return show === "scene" && isometric !== null ? isometric.rows : [];
  }
  const shownDeskIds = $derived(floorRows.flat(2));

  // The desk that last had focus keeps the tab stop, so that Tab leaves and
  // returns to the same desk; before any focus it is the selected agent's desk.
  let focusedDeskId = $state<string | null>(null);
  let focusedSeat = $state(0);
  let focusedDeskName = "";
  const tabStopAgentId = $derived(
    focusedDeskId !== null && shownDeskIds.includes(focusedDeskId)
      ? focusedDeskId
      : tabStopDesk(floorRows, selectedAgentId),
  );

  function deskElement(agentId: string): HTMLElement | null {
    return (
      buildingRoot?.querySelector<HTMLElement>(
        `[data-agent-id="${CSS.escape(agentId)}"]`,
      ) ?? null
    );
  }

  function factsOf(desk: Desk, floor: FloorModel) {
    return deskFacts(
      desk,
      floor.teamName,
      projectNameOf(desk.agent, office.projects),
      itemOfAgent.get(desk.agentId),
      needsYou.now,
    );
  }

  function revealDeskOf(agentId: string): void {
    const desk = deskElement(agentId);
    if (desk !== null) revealDesk(desk);
  }

  function ondeskkey(event: KeyboardEvent, desk: Desk): void {
    if (isNextWaitingKey(event)) {
      event.preventDefault();
      goToNextWaiting();
      return;
    }
    const result = deskKey(floorRows, desk.agentId, event.key, event.shiftKey);
    if (result === null) return;
    event.preventDefault();
    if (result.action === "menu") {
      openAgentMenu(desk, event.currentTarget as HTMLElement);
    } else if (result.action === "focus") revealDeskOf(result.agentId);
    else if (result.action === "open")
      onopen(result.agentId, event.currentTarget as HTMLElement);
    else onselect(result.agentId);
  }

  // The agent menu (0075/FR-001): the host owns the menu and its dialogs;
  // the view holds which agent the menu is for, so the list follows the
  // live office (FR-006).
  let actionHost = $state<ReturnType<typeof RowActionHost>>();
  let agentMenu = $state<{ agentId: string; anchor: MenuAnchor } | null>(null);
  let floorMenu = $state<{ floorId: string; anchor: MenuAnchor } | null>(null);
  // Focus returns to the entry that opened the floor menu, which is in the
  // Floors list, not in the scene.
  let isFloorMenuFromList = false;
  let renaming = $state<{ agentId: string; name: string } | null>(null);
  let goneMessage = $state<string | null>(null);
  let goneTimer: ReturnType<typeof setTimeout> | null = null;
  // Where the desk of the last menu stood, for focus after it leaves.
  let menuSeat = 0;
  let menuDeskName = "";
  // A click outside the menu puts focus where the click went; the desk
  // takes it back only for Escape and after an action (FR-004).
  let isMenuLeftByPointer = false;

  function openNewAgentForm(): void {
    actionHost?.requestPlace({ kind: "new_agent", projectId: null });
  }

  const rowKeyOf = (agentId: string): string => `${ROW_KEY_PREFIX}${agentId}`;
  const agentIdOfKey = (key: string): string =>
    key.slice(ROW_KEY_PREFIX.length);
  const floorKeyOf = (floorId: string): string =>
    `${FLOOR_KEY_PREFIX}${floorId}`;
  const isFloorKey = (key: string): boolean => key.startsWith(FLOOR_KEY_PREFIX);
  const floorIdOfKey = (key: string): string =>
    key.slice(FLOOR_KEY_PREFIX.length);

  function deskOnFloorOf(
    agentId: string,
  ): { desk: Desk; floor: FloorModel } | null {
    for (const floor of building.floors) {
      const desk = [
        ...(floor.lead === null ? [] : [floor.lead]),
        ...floor.others,
      ].find((candidate) => candidate.agentId === agentId);
      if (desk !== undefined) return { desk, floor };
    }
    return null;
  }

  function subjectOf(desk: Desk, floor: FloorModel): RowActionSubject {
    return {
      ...deskActionRow(desk, floor),
      key: rowKeyOf(desk.agentId),
      id: desk.agentId,
      name: desk.name,
    };
  }

  function openAgentMenu(desk: Desk, anchor: MenuAnchor): void {
    const placed = deskOnFloorOf(desk.agentId);
    if (placed === null) return;
    clearGoneMessage();
    isMenuLeftByPointer = false;
    isFloorMenuFromList = false;
    floorMenu = null;
    menuSeat = shownDeskIds.indexOf(desk.agentId);
    menuDeskName = desk.name;
    agentMenu = { agentId: desk.agentId, anchor };
    actionHost?.openMenu(
      subjectOf(placed.desk, placed.floor),
      anchor,
      floorEntriesOfDeskMenu(placed.floor),
    );
  }

  // The floor entries that the desk menu carries while the Floors list is
  // hidden: one menu, one rule (0075).
  function floorEntriesOfDeskMenu(floor: FloorModel): FloorEntries | null {
    if (!isFloorsListHidden) return null;
    return { key: floorKeyOf(floor.id), entries: floorEntriesOf(floor) };
  }

  function floorEntriesOf(floor: FloorModel) {
    return floorActions(floor, tree, choice).map((entry) => ({
      id: entry.id,
      label: entry.label,
      request: floorRequestOf(entry),
    }));
  }

  const pointOf = (event: MouseEvent) => ({
    x: event.clientX,
    y: event.clientY,
  });

  // An engine may send a `contextmenu` at the origin after the Menu key, which
  // the key handler already answered; it must not move the open menu's anchor.
  function isKeyEchoOverOpenMenu(event: MouseEvent): boolean {
    return isMenuOpen && event.clientX === 0 && event.clientY === 0;
  }

  function onContextMenuCapture(event: MouseEvent): void {
    if (isKeyEchoOverOpenMenu(event)) {
      event.preventDefault();
      event.stopPropagation();
      return;
    }
    reopenMenuUnderPointer(event);
  }

  // The open menu blocks pointer events on the page, so a secondary click
  // on another desk or floor reaches none: the view finds the desk, else the
  // floor, under the point and opens its menu in place of the open one
  // (edge case "Concurrent"). The sticky header covers what lies under it, so
  // a point on the header opens nothing.
  function reopenMenuUnderPointer(event: MouseEvent): void {
    if (!isMenuOpen || event.target !== document.documentElement) return;
    event.preventDefault();
    if (isOverHeader(event)) return;
    const agentId = idUnderPointerOf(event, "button[data-agent-id]")?.dataset
      .agentId;
    const placed = agentId === undefined ? null : deskOnFloorOf(agentId);
    if (placed !== null) {
      openAgentMenu(placed.desk, pointerAnchorOf(event));
      return;
    }
    const floorId = idUnderPointerOf(event, FLOOR_SELECTOR)?.dataset.floor;
    const floor = building.floors.find((candidate) => candidate.id === floorId);
    if (floor !== undefined) openFloorMenu(floor, pointerAnchorOf(event));
  }

  function isOverHeader(event: MouseEvent): boolean {
    const box = headerElement?.getBoundingClientRect();
    return box !== undefined && isPointInRect(pointOf(event), box);
  }

  // The app owns the secondary click while the Office view shows (0075/D7),
  // the Floors list in the navigation and the margins around the view
  // included, so the listener is on the window, which lives as long as the
  // view does. It sits in the bubble phase: a desk and a floor decide by
  // `defaultPrevented` whether another handler opened a menu already, so a
  // capture listener that prevented first would keep them from opening theirs.
  // The scope is the Office view, the header, and the Floors list; the agent
  // region and dialogs keep the page's own menu.
  function keepDefaultMenuOnlyForText(event: MouseEvent): void {
    const target = event.target as Element;
    if (target.closest(OWN_MENU_SELECTOR) !== null) return;
    const selection = window.getSelection() as MenuSelection | null;
    if (isDefaultMenuAllowed(target, selection, pointOf(event))) return;
    event.preventDefault();
  }

  // The last match is the one drawn on top.
  function idUnderPointerOf(
    event: MouseEvent,
    selector: string,
  ): HTMLElement | undefined {
    return [...(buildingRoot?.querySelectorAll<HTMLElement>(selector) ?? [])]
      .filter((element) =>
        isPointInRect(pointOf(event), element.getBoundingClientRect()),
      )
      .at(-1);
  }

  function markMenuLeftByPointer(event: PointerEvent): void {
    if (!isMenuOpen) return;
    if ((event.target as Element).closest(MENU_SELECTOR) !== null) return;
    isMenuLeftByPointer = true;
  }

  const isMenuOpen = $derived(agentMenu !== null || floorMenu !== null);
  const isMenuAgentGone = $derived(
    agentMenu !== null &&
      !office.agents.some((agent) => agent.id === agentMenu?.agentId),
  );
  // A desk that the search hides keeps its menu: the agent is still there.
  const menuSubject = $derived.by(() => {
    const placed = agentMenu && deskOnFloorOf(agentMenu.agentId);
    return placed ? subjectOf(placed.desk, placed.floor) : null;
  });
  const menuFloorEntries = $derived.by(() => {
    const placed = agentMenu && deskOnFloorOf(agentMenu.agentId);
    return placed ? floorEntriesOfDeskMenu(placed.floor) : null;
  });
  const menuListKey = $derived(
    menuSubject === null
      ? ""
      : `${menuSubject.name}|${rowActions(menuSubject)
          .map((action) => action.id)
          .join(",")}|${(menuFloorEntries?.entries ?? [])
          .map((entry) => entry.id)
          .join(",")}`,
  );

  // A status change shows the new list at once; the host runs only what
  // its current list holds (FR-006).
  $effect(() => {
    void menuListKey;
    untrack(() => {
      if (agentMenu === null || menuSubject === null || isMenuAgentGone) return;
      actionHost?.openMenu(menuSubject, agentMenu.anchor, menuFloorEntries);
    });
  });

  $effect(() => {
    if (isMenuAgentGone) void closeMenuOfGoneAgent();
  });

  // The floor menu (0075/FR-003): the entries come from the one floor list,
  // and the picked entry opens the host's dialog, as the Organization view does.
  const menuFloor = $derived(
    floorMenu === null
      ? null
      : (building.floors.find((floor) => floor.id === floorMenu?.floorId) ??
          null),
  );
  const floorMenuEntries = $derived(
    menuFloor === null ? [] : floorEntriesOf(menuFloor),
  );

  function openFloorMenu(floor: FloorModel, anchor: MenuAnchor): void {
    clearGoneMessage();
    isMenuLeftByPointer = false;
    isFloorMenuFromList = false;
    agentMenu = null;
    floorMenu = { floorId: floor.id, anchor };
  }

  function openFloorMenuForListEntry(
    floorId: string,
    anchor: MenuAnchor,
  ): void {
    // The list keeps its rows while the Preparing text or the error shows,
    // and then no floor menu opens (0075/FR-008).
    if (officeShow !== "scene") return;
    const floor = building.floors.find((candidate) => candidate.id === floorId);
    if (floor === undefined) return;
    openFloorMenu(floor, anchor);
    isFloorMenuFromList = true;
  }

  $effect(() => {
    openFloorMenuFromList = openFloorMenuForListEntry;
    return () => (openFloorMenuFromList = null);
  });

  // The list follows the office while the menu is open, and a floor that
  // leaves takes its menu with it.
  // It runs for another floor or place of the pointer, and for a changed
  // list, not for every office update that rebuilds the same entries.
  const floorMenuKey = $derived(
    menuFloor === null
      ? ""
      : `${menuFloor.label}|${floorMenuEntries.map((entry) => entry.id).join(",")}`,
  );
  $effect(() => {
    const open = floorMenu;
    void floorMenuKey;
    untrack(() => {
      const entries = floorMenuEntries;
      if (open === null) return;
      if (menuFloor === null || entries.length === 0) {
        actionHost?.dismissMenu();
        floorMenu = null;
        return;
      }
      actionHost?.openPlaceMenu({
        key: floorKeyOf(open.floorId),
        label: `Actions for floor ${menuFloor.label}`,
        entries,
        anchor: open.anchor,
      });
    });
  });

  async function closeMenuOfGoneAgent(): Promise<void> {
    const agentId = agentMenu?.agentId;
    actionHost?.dismissMenu();
    agentMenu = null;
    showGoneMessage();
    await tick();
    // Focus went with the menu, so the desk that took the seat gets it.
    if (agentId === focusedDeskId && document.activeElement === document.body)
      void moveFocusFromGoneDesk();
  }

  function showGoneMessage(): void {
    goneMessage = AGENT_GONE_TEXT;
    onannounce(AGENT_GONE_TEXT);
    if (goneTimer !== null) clearTimeout(goneTimer);
    goneTimer = setTimeout(clearGoneMessage, NO_WAITING_SHOWN_MS);
  }

  function clearGoneMessage(): void {
    goneMessage = null;
    if (goneTimer !== null) clearTimeout(goneTimer);
    goneTimer = null;
  }

  $effect(() => () => {
    if (goneTimer !== null) clearTimeout(goneTimer);
  });

  function floorElement(floorId: string): HTMLElement | null {
    return isFloorMenuFromList
      ? floorListEntry(floorId)
      : sceneFloorElement(floorId);
  }

  function sceneFloorElement(floorId: string): HTMLElement | null {
    return (
      buildingRoot?.querySelector<HTMLElement>(
        `${FLOOR_SELECTOR}[data-floor="${CSS.escape(floorId)}"]`,
      ) ?? null
    );
  }

  function floorListEntry(floorId: string): HTMLElement | null {
    return document.querySelector<HTMLElement>(
      `[data-floor-row="${CSS.escape(floorId)}"]`,
    );
  }

  function focusDeskOf(key: string): void {
    if (isMenuLeftByPointer) return;
    const element = isFloorKey(key)
      ? floorElement(floorIdOfKey(key))
      : deskElement(agentIdOfKey(key));
    element?.focus();
  }

  // After an action the desk has focus again; when the action removed the
  // desk, focus goes to the desk that took its seat (FR-004).
  async function returnFocusToDesk(key: string): Promise<void> {
    await tick();
    if (isFloorKey(key)) {
      floorElement(floorIdOfKey(key))?.focus();
      return;
    }
    const agentId = agentIdOfKey(key);
    const desk = deskElement(agentId);
    if (desk !== null) {
      desk.focus();
      return;
    }
    focusedDeskId = agentId;
    focusedSeat = menuSeat;
    focusedDeskName = menuDeskName;
    await moveFocusFromGoneDesk();
  }

  function startRename(subject: RowActionSubject): void {
    if (subject.id !== null)
      renaming = { agentId: subject.id, name: subject.name };
  }

  function closeRename(savedName: string | null): void {
    const agentId = renaming?.agentId;
    renaming = null;
    if (savedName !== null) onannounce(`Renamed to ${savedName}.`);
    if (agentId !== undefined) void returnFocusToDesk(rowKeyOf(agentId));
  }

  function deskNameOf(agentId: string): string {
    const desks = building.floors.flatMap((floor) => [
      ...(floor.lead === null ? [] : [floor.lead]),
      ...floor.others,
    ]);
    return desks.find((desk) => desk.agentId === agentId)?.name ?? "";
  }

  function ondeskfocus(agentId: string): void {
    focusedDeskId = agentId;
    focusedDeskName = deskNameOf(agentId);
    focusedSeat = shownDeskIds.indexOf(agentId);
  }

  // A deleted focused desk leaves no focus event that names a target, so
  // once the desk is gone, focus goes to the desk that took its seat, else
  // the one before it, else the heading, and the move is announced once.
  async function moveFocusFromGoneDesk(): Promise<void> {
    const lostId = focusedDeskId;
    const lostName = focusedDeskName;
    const seat = focusedSeat;
    await tick();
    if (lostId === null || focusedDeskId !== lostId) return;
    if (deskElement(lostId) !== null) return;
    // Forget the gone desk, so a second trigger does not announce it again.
    focusedDeskId = null;
    // The error replaced the scene: only the error text is said, and focus
    // goes to "Try again" (0070/FR-006), but only when a desk had focus at
    // the loss: a desk the user left earlier keeps no claim on it.
    if (officeShow === "error") {
      if (deskHadFocus) tryAgainButton?.focus();
      return;
    }
    const nextId = shownDeskIds[seat] ?? shownDeskIds[seat - 1];
    const next = nextId === undefined ? null : deskElement(nextId);
    (next ?? buildingRoot?.querySelector<HTMLElement>("h1"))?.focus();
    onannounce(
      deskGoneAnnouncement(
        lostName,
        nextId === undefined ? null : deskNameOf(nextId),
      ),
    );
  }

  // Next waiting starts from the desk that has, or last had, keyboard focus,
  // so a press of the header button counts from the desk it left.
  let noWaitingMessage = $state<string | null>(null);
  let noWaitingTimer: ReturnType<typeof setTimeout> | null = null;

  function goToNextWaiting(): void {
    // No desk shows, so focus stays and the user hears why (0070/D10,
    // 0072/FR-001).
    if (shownStatusText !== null) {
      onannounce(shownStatusText);
      return;
    }
    const order = needsYou.items.map((item) => item.agent_id);
    const next = nextWaiting(order, shownDeskIds, focusedDeskId);
    if (next.kind === "desk") revealDeskOf(next.agentId);
    else showNoWaiting(noWaitingText(next.reason));
  }

  function showNoWaiting(text: string): void {
    noWaitingMessage = text;
    onannounce(text);
    if (noWaitingTimer !== null) clearTimeout(noWaitingTimer);
    noWaitingTimer = setTimeout(
      () => (noWaitingMessage = null),
      NO_WAITING_SHOWN_MS,
    );
  }

  $effect(() => () => {
    if (noWaitingTimer !== null) clearTimeout(noWaitingTimer);
  });

  function onfocusout(event: FocusEvent): void {
    if (buildingRoot?.contains(event.relatedTarget as Node | null)) return;
    void moveFocusFromGoneDesk();
  }

  // A change between the scene, the Preparing state, and the error
  // replaces every desk element, and the desk keeps its
  // id, so the gone-desk move above does not apply: the desk that had focus
  // gets it back, and a screen reader user keeps their place. Whether a desk
  // had focus is read before the elements are replaced, so a desk the user
  // left earlier does not take the focus back. A floor that moves to another
  // place or project group replaces or moves its desks in the same way, and
  // its focused desk also stays in view (0114/FR-006). So does a building that
  // gets another height, as at the width where the floors get their boards, and
  // a view whose header or pinned CEO floor covers more of its top, as when the
  // header gets a second row. A floor without a desk is a tab stop of its own
  // while the Floors list is hidden (0075/FR-010).
  let deskHadFocus = false;
  let focusedFloorId: string | undefined;
  let wasFocusShown = false;
  const placesKey = $derived(
    JSON.stringify([
      building.projectGroups.map(({ id, floors }) => [
        id,
        floors.map((floor) => floor.id),
      ]),
      building.floors.map((floor) => floor.id),
      shownDeskIds,
      isometric?.height,
      isometric?.pinnedHeight,
      headerHeight,
    ]),
  );

  function isDeskFocused(): boolean {
    if (focusedDeskId === null) return false;
    return (
      deskElement(focusedDeskId)?.contains(document.activeElement) ?? false
    );
  }

  function floorIdWithFocus(): string | undefined {
    const focused = document.activeElement;
    if (!(focused instanceof HTMLElement)) return undefined;
    if (!buildingRoot?.contains(focused)) return undefined;
    return focused.matches(FLOOR_SELECTOR) ? focused.dataset.floor : undefined;
  }

  /** The desk or the floor that had focus, as it stands after the change. */
  function placeThatHadFocus(): HTMLElement | null {
    if (focusedFloorId !== undefined) return sceneFloorElement(focusedFloorId);
    return deskHadFocus && focusedDeskId !== null
      ? deskElement(focusedDeskId)
      : null;
  }

  async function restoreFocusToSamePlace(): Promise<void> {
    if (!deskHadFocus && focusedFloorId === undefined) return;
    await tick();
    const hasLostFocus =
      document.activeElement === null ||
      document.activeElement === document.body;
    const place = placeThatHadFocus();
    if (hasLostFocus) place?.focus({ preventScroll: true });
    if (wasFocusShown && place === document.activeElement)
      place?.scrollIntoView({ block: "nearest" });
  }

  function isFocusShown(): boolean {
    const area = buildingRoot?.closest<HTMLElement>(SCROLL_AREA_SELECTOR);
    const focused = document.activeElement?.getBoundingClientRect();
    if (!area || focused === undefined) return false;
    const { top, bottom } = area.getBoundingClientRect();
    return (
      focused.bottom > top && focused.top < Math.min(bottom, window.innerHeight)
    );
  }

  $effect.pre(() => {
    void officeShow;
    void placesKey;
    deskHadFocus = untrack(isDeskFocused);
    focusedFloorId = untrack(floorIdWithFocus);
    wasFocusShown =
      (deskHadFocus || focusedFloorId !== undefined) && untrack(isFocusShown);
  });

  $effect(() => {
    void officeShow;
    void placesKey;
    void restoreFocusToSamePlace();
  });

  // The error and its button stop showing once the check starts, so the
  // focus moves to the heading, as it does for a gone desk.
  let tryAgainButton = $state<HTMLButtonElement | null>(null);
  async function tryAgain(): Promise<void> {
    onSceneEvent("try-again");
    await tick();
    buildingRoot?.querySelector<HTMLElement>("h1")?.focus();
  }

  // Not every browser sends focusout when the focused element is removed, so
  // a removal that leaves focus on the page body is caught here as well.
  $effect(() => {
    if (focusedDeskId === null || shownDeskIds.includes(focusedDeskId)) return;
    if (document.activeElement === document.body) void moveFocusFromGoneDesk();
  });
</script>

<div
  bind:this={buildingRoot}
  data-building-view
  role="region"
  aria-labelledby={HEADING_ID}
  style:--header-height="{headerHeight}px"
  class="flex flex-col"
>
  <ViewHeader
    bind:element={headerElement}
    bind:height={headerHeight}
    headingId={HEADING_ID}
    title="Office"
    spokenTitleEnd="building"
    context={hasOfficeControls ? projectChoiceControl : undefined}
    actions={hasOfficeControls ? officeControls : undefined}
  />
  <div class="mx-auto flex w-full max-w-6xl flex-col gap-3 p-3">
    {#if office.notice !== null}
      <FailureMessage
        lead={office.notice.lead}
        message={office.notice.message}
        isReportable={office.notice.isNote !== true}
      />
    {/if}

    {#if office.phase === "loading"}
      <p class="text-mut">Loading the office.</p>
    {:else if office.phase === "failed"}
      <FailureMessage
        lead="The office did not load."
        message={office.failure ?? ""}
      />
      <div>
        <Button variant="secondary" onclick={() => void controller.load()}>
          Try again
        </Button>
      </div>
    {:else}
      {#if goneMessage !== null}
        <p class="text-mut" data-agent-gone>
          <span role="status">{goneMessage}</span>
        </p>
      {/if}
      {#if building.hasNoSearchMatch}
        <div class="flex flex-wrap items-center gap-3">
          <p class="text-mut">
            <span role="status">No agent matches the search.</span>
          </p>
          <Button variant="secondary" onclick={() => (searchText = "")}>
            Clear search
          </Button>
        </div>
      {/if}
      {#if unavailableReason !== null && shownStatusText !== null}
        <!-- The text is said through the window's live region, so it needs
          no role of its own, and the buttons are not part of it (0072/FR-003). -->
        <div class="flex flex-col items-start gap-3" data-scene-error>
          <div class="flex flex-wrap items-center gap-3">
            <p class="text-fg">{shownStatusText}</p>
            <Button
              variant="secondary"
              bind:element={tryAgainButton}
              onclick={() => void tryAgain()}
            >
              Try again
            </Button>
            <ReportButton
              name={SCENE_ERROR_NAME}
              reason={REPORT_REASONS[unavailableReason]}
              showText
            />
          </div>
          {#if office.agents.length === 0}
            <Button size="compact" onclick={openNewAgentForm}>New agent</Button>
          {/if}
        </div>
      {:else if officeShow === "preparing"}
        <div class="flex flex-col items-start gap-3" data-scene-preparing>
          <p class="text-mut">{PREPARING_TEXT}</p>
          {#if office.agents.length === 0}
            <Button size="compact" onclick={openNewAgentForm}>New agent</Button>
          {/if}
        </div>
      {/if}
      <!-- While the scene prepares, the container keeps the height of the
        visible view, so the clip holds the check canvas at its full size
        and the check measures the work of the real scene (0070/D3). -->
      <div
        class="relative flex flex-col gap-5"
        style:min-height={isCheckingScene ? `${checkViewHeight}px` : undefined}
        bind:clientWidth={buildingWidth}
        {onfocusout}
      >
        {#if officeShow === "scene" && isometric !== null}
          <!-- An error while the overlay renders shows the error of the
            Unavailable scene (0051/FR-005). -->
          <svelte:boundary
            onerror={(error) => onSceneReport("draw-failed", error)}
          >
            <IsometricBuilding
              layout={isometric}
              projectGroups={building.projectGroups}
              {headerHeight}
              {floorAreaHeight}
              {factsOf}
              {selectedAgentId}
              {tabStopAgentId}
              onkey={ondeskkey}
              {onopen}
              onfocusdesk={ondeskfocus}
              onmenu={(desk, anchor) => openAgentMenu(desk, anchor)}
              onfloormenu={openFloorMenu}
              {onopentasks}
              {isFloorsListHidden}
              onfailure={onSceneReport}
              watchActions={(listener) => controller.watchActions(listener)}
            />
          </svelte:boundary>
        {/if}
        {#if isCheckingScene && isometric !== null && buildingWidth > 0 && checkViewHeight > 0}
          <SceneCheckCanvas
            layout={isometric}
            width={buildingWidth}
            height={checkViewHeight}
            onresult={onSceneReport}
            onstage={onCheckStage}
          />
        {/if}
      </div>
    {/if}
  </div>
</div>

<svelte:window
  onpointerdowncapture={markMenuLeftByPointer}
  oncontextmenucapture={onContextMenuCapture}
  oncontextmenu={keepDefaultMenuOnlyForText}
/>

<RowActionHost
  bind:this={actionHost}
  store={panel}
  {hierarchy}
  {onopen}
  onrename={startRename}
  elementOf={(key) => deskElement(agentIdOfKey(key))}
  focusRow={focusDeskOf}
  returnFocus={returnFocusToDesk}
  returnFocusToRestored={(agentId) => returnFocusToDesk(rowKeyOf(agentId))}
  onresult={onannounce}
  onresultclear={clearGoneMessage}
  onmenuclose={() => {
    agentMenu = null;
    floorMenu = null;
  }}
/>

{#if renaming !== null}
  <RenameAgentDialog
    agentId={renaming.agentId}
    agentName={renaming.name}
    store={panel}
    {hierarchy}
    onclose={closeRename}
  />
{/if}

{#snippet projectChoiceControl()}
  <span aria-hidden="true" class="text-mut">/</span>
  <ProjectSwitcher
    projects={office.projects}
    value={choice}
    onchange={onProjectChoice}
  />
{/snippet}

{#snippet officeControls()}
  <AgentSearch bind:value={searchText} />
  <Button
    variant="secondary"
    size="compact"
    describedby={NEXT_WAITING_HINT_ID}
    onclick={goToNextWaiting}
  >
    Next waiting
  </Button>
  <span id={NEXT_WAITING_HINT_ID} class="sr-only">
    Moves focus to the desk of the next agent that needs you. N on a desk does
    the same.
  </span>
  {#if noWaitingMessage !== null}
    <p class="text-xs text-mut" data-no-waiting>{noWaitingMessage}</p>
  {/if}
{/snippet}
