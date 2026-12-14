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
  import { AgentFormDialog, type OfficeStore } from "../../modules/agent";
  import type { NeedsYouSnapshot } from "../../modules/needs-you";
  import {
    currentSceneCheck,
    type SceneCheck,
  } from "../../modules/notification";
  import {
    effectiveChoice,
    projectNameOf,
    ProjectSwitcher,
  } from "../../modules/panel";
  import type { Building, Desk, Floor as FloorModel } from "./building";
  import {
    deskGoneAnnouncement,
    deskKey,
    tabStopDesk,
    type FloorRows,
  } from "./desk-focus";
  import { deskFacts } from "./desk-text";
  import { columnsFor, floorLayout, memberRows } from "./floor-layout";
  import FloorView from "./floor.svelte";
  import IsometricBuilding from "./isometric/isometric-building.svelte";
  import { isometricLayout } from "./isometric/isometric-layout";
  import SceneCheckCanvas from "./isometric/scene-check-canvas.svelte";
  import {
    nextSceneState,
    officeShowOf,
    PREPARING_LIMIT_MS,
    PREPARING_TEXT,
    preparingCauseOf,
    SCENE_NOTICES,
    sceneStateAtStart,
    type CheckStage,
    type SceneEvent,
    type SceneState,
  } from "./isometric/scene-state";
  import { isNextWaitingKey, nextWaiting, noWaitingText } from "./next-waiting";
  import { revealDesk } from "./show-floor";

  interface Props {
    store: OfficeStore;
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
  }

  let {
    store,
    building,
    needsYou,
    projectChoice,
    onProjectChoice,
    selectedAgentId,
    onopen,
    onselect,
    onannounce,
    isLastViewRestored,
    sceneCheck,
    appVersion,
    onSceneCheck,
    sceneState = $bindable(),
    searchText = $bindable(),
  }: Props = $props();

  const HEADING_ID = "building-heading";
  const NEXT_WAITING_HINT_ID = "next-waiting-hint";
  const NO_WAITING_SHOWN_MS = 5_000;

  let isCreatingAgent = $state(false);

  // Tests set this window global before the page loads to show the scene
  // without room props (0064/A14); nothing in the app writes it.
  const arePropsShown =
    (window as Window & { __OFFICE_SCENE_PROPS__?: boolean })
      .__OFFICE_SCENE_PROPS__ !== false;

  const office = $derived(store.snapshot);
  const controller = $derived(store.controller);

  // A choice that names a project the office no longer has shows every
  // project, as the Agents view does.
  const choice = $derived(effectiveChoice(office.projects, projectChoice));
  const itemOfAgent = $derived(
    new Map(needsYou.items.map((item) => [item.agent_id, item])),
  );

  // The view measures the middle region and the area in which the floors
  // scroll; the layout rules turn both into the rows that the keys follow.
  let buildingRoot = $state<HTMLElement | null>(null);
  const SCROLL_AREA_SELECTOR = "[data-scroll-area]";
  let regionWidth = $state(0);
  let floorAreaHeight = $state(0);
  let pinnedHeight = $state(0);
  // The header stays on top of the card, so what sticks or scrolls to
  // it starts below it.
  let headerHeight = $state(0);
  const layout = $derived(floorLayout({ regionWidth, floorAreaHeight }));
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

  // The lead office is a row of its own, and the member desks follow in rows
  // of the layout's column count.
  function rowsOf(floor: FloorModel): FloorRows {
    const lead = floor.lead === null ? [] : [[floor.lead.agentId]];
    const members = memberRows(
      floor.others.map((desk) => desk.agentId),
      columnsFor(layout, floor.kind),
    );
    return [...lead, ...members];
  }
  // The scene shows once the stored check result and the app version are
  // read, after a speed check of this computer, and gives way to the Flat
  // building with a notice when the scene is not available (0070/D1).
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
  const sceneNotice = $derived(
    officeShow === "fallback" && sceneState?.kind === "unavailable"
      ? SCENE_NOTICES[sceneState.reason]
      : null,
  );
  // The Preparing text and the notice show only where the view renders a
  // building, once the office is loaded (0070/D1).
  const isOfficeReady = $derived(office.phase === "ready");
  const shownStatusText = $derived(
    !isOfficeReady
      ? null
      : officeShow === "preparing"
        ? PREPARING_TEXT
        : sceneNotice,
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

  // The Preparing state has no desk, so the keys have no row to move in.
  function floorRowsOf(show: typeof officeShow): FloorRows[] {
    if (show === "preparing") return [];
    if (show === "scene" && isometric !== null) return isometric.rows;
    return building.floors.map(rowsOf).filter((rows) => rows.length > 0);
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
    const result = deskKey(floorRows, desk.agentId, event.key);
    if (result === null) return;
    event.preventDefault();
    if (result.action === "focus") revealDeskOf(result.agentId);
    else if (result.action === "open")
      onopen(result.agentId, event.currentTarget as HTMLElement);
    else onselect(result.agentId);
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
    // No desk shows yet, so focus stays and the user hears why (0070/D10).
    if (officeShow === "preparing") {
      onannounce(PREPARING_TEXT);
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

  // A change between the scene, the Preparing state, and the fallback
  // replaces every desk element, and the desk keeps its
  // id, so the gone-desk move above does not apply: the desk that had focus
  // gets it back, and a screen reader user keeps their place. Whether a desk
  // had focus is read before the elements are replaced, so a desk the user
  // left earlier does not take the focus back.
  let deskHadFocus = false;

  function isDeskFocused(): boolean {
    if (focusedDeskId === null) return false;
    return (
      deskElement(focusedDeskId)?.contains(document.activeElement) ?? false
    );
  }

  async function restoreFocusToSameDesk(): Promise<void> {
    if (!deskHadFocus) return;
    await tick();
    const hasLostFocus =
      document.activeElement === null ||
      document.activeElement === document.body;
    if (!hasLostFocus || focusedDeskId === null) return;
    deskElement(focusedDeskId)?.focus({ preventScroll: true });
  }

  $effect.pre(() => {
    void officeShow;
    deskHadFocus = untrack(isDeskFocused);
  });

  $effect(() => {
    void officeShow;
    void restoreFocusToSameDesk();
  });

  // The notice and its button stop showing once the check starts, so the
  // focus moves to the heading, as it does for a gone desk.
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
  bind:clientWidth={regionWidth}
  data-building-view
  role="region"
  aria-labelledby={HEADING_ID}
  style:--header-height="{headerHeight}px"
  class="mx-auto flex max-w-6xl flex-col"
>
  <div
    bind:offsetHeight={headerHeight}
    class="sticky top-0 z-20 flex min-h-10 flex-wrap items-center gap-x-2 gap-y-1 border-b border-hair bg-card px-3 py-2"
  >
    <h1
      id={HEADING_ID}
      data-view-heading
      tabindex="-1"
      class="text-ui font-bold text-fg"
    >
      Office<span class="sr-only"> building</span>
    </h1>
    {#if office.phase === "ready" && office.agents.length > 0}
      <span aria-hidden="true" class="text-mut">/</span>
      <ProjectSwitcher
        projects={office.projects}
        value={choice}
        onchange={onProjectChoice}
      />
      <div class="ml-auto flex flex-wrap items-center gap-x-2 gap-y-1">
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
          Moves focus to the desk of the next agent that needs you. N on a desk
          does the same.
        </span>
        {#if noWaitingMessage !== null}
          <p class="text-xs text-mut" data-no-waiting>{noWaitingMessage}</p>
        {/if}
      </div>
    {/if}
  </div>
  <div class="flex flex-col gap-3 px-3 py-3">
    {#if office.notice !== null}
      <FailureMessage
        lead={office.notice.lead}
        message={office.notice.message}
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
      {#if sceneNotice !== null}
        <div class="flex flex-wrap items-center gap-3" data-scene-notice>
          <p class="text-fg">{sceneNotice}</p>
          <Button variant="secondary" onclick={() => void tryAgain()}>
            Try again
          </Button>
        </div>
      {:else if officeShow === "preparing"}
        <div class="flex flex-col items-start gap-3" data-scene-preparing>
          <p class="text-mut">{PREPARING_TEXT}</p>
          {#if office.agents.length === 0}
            <Button size="compact" onclick={() => (isCreatingAgent = true)}>
              New agent
            </Button>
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
          <!-- An error while the overlay renders shows the Flat style (0051/D8). -->
          <svelte:boundary
            onerror={(error) => onSceneReport("draw-failed", error)}
          >
            <IsometricBuilding
              layout={isometric}
              {headerHeight}
              {floorAreaHeight}
              {factsOf}
              {selectedAgentId}
              {tabStopAgentId}
              onkey={ondeskkey}
              {onopen}
              onfocusdesk={ondeskfocus}
              oncreateagent={() => (isCreatingAgent = true)}
              onfailure={onSceneReport}
            />
          </svelte:boundary>
        {:else if officeShow === "fallback"}
          {#each building.floors as floor (floor.id)}
            <FloorView
              {floor}
              {layout}
              bind:pinnedHeight
              {headerHeight}
              {factsOf}
              {selectedAgentId}
              {tabStopAgentId}
              onkey={ondeskkey}
              {onopen}
              onfocusdesk={ondeskfocus}
              oncreateagent={() => (isCreatingAgent = true)}
            />
          {/each}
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

{#if isCreatingAgent}
  <AgentFormDialog
    projects={office.projects}
    isBusy={office.isBusy}
    onsubmit={controller.createAgent}
    oncreateproject={controller.createProject}
    onworktreeinfo={controller.worktreeInfo}
    onclose={() => (isCreatingAgent = false)}
  />
{/if}
