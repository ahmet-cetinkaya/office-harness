<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<!--
  The building in the Isometric style (0051): a canvas that stays in the
  visible part and draws the scene, and over it the floors and desks of the
  building, placed where the scene draws them. Each desk is a button with its
  plate, its signs, its card, and its keys. The scene loads on its own, so the app does not wait for it.
-->
<script lang="ts">
  import { untrack } from "svelte";
  import { lookOf } from "../../assets/characters/character-eyes";
  import {
    floorCaption,
    floorCaptionText,
    floorNoteText,
    floorsWithoutProject,
    type Desk as DeskModel,
    type Floor,
    type ProjectGroup,
  } from "../building";
  import { officeLight } from "../../../modules/office-light";
  import { NO_LEAD_TEXT, type MenuAnchor } from "../../../modules/organization";
  import Desk from "../desk.svelte";
  import { teamTasksText, type TeamTasks } from "../team-tasks";
  import { isMenuKey } from "../desk-focus";
  import type { DeskFacts } from "../desk-text";
  import { isMotionOff, REDUCED_MOTION_QUERY } from "../motion";
  import { pointerAnchorOf } from "../pointer-anchor";
  import { isMoving } from "./character-pose";
  import {
    furnitureOf,
    NOTE_INSET_PX,
    NOTE_LONGEST_WIDTH_PX,
    sceneContentKey,
    sceneContentOf,
    type IsometricFloor,
    type IsometricLayout,
    type ViewWindow,
  } from "./isometric-layout";
  import {
    createFirstFrameWatch,
    FIRST_FRAME_LIMIT_MS,
  } from "./first-frame-watch";
  import {
    createMotionTick,
    nextMotionAt,
    type MovingCharacter,
    type TickClock,
  } from "./motion-tick";
  import { loadOfficeScene } from "./load-office-scene";
  import { createLookWatch, type LookClock } from "./look-watch";
  import {
    lampStateOf,
    lookKeyOf,
    lookNameOf,
    officeLookOf,
    type OfficeLook,
  } from "./office-look";
  import { furnitureTextOf } from "./prop-placement";
  import type { OfficeScene } from "./scene";
  import { sceneColorsOf } from "./scene-colors";
  import { createScrollEndWatch } from "./scroll-end-watch";
  import type { SceneFailure } from "./scene-state";
  import type { ActionEntry } from "../../../modules/audit";
  import ProjectFrames from "./project-frames.svelte";
  import ProjectHeaders from "./project-headers.svelte";
  import SignalLayer from "./signal-layer.svelte";

  interface Props {
    layout: IsometricLayout;
    /** The project groups of the team floors in the layout (0114/FR-002). */
    projectGroups: readonly ProjectGroup[];
    /** The height of the sticky card header, which covers the top of the scroll area. */
    headerHeight: number;
    /** The height of the area in which the floors scroll. */
    floorAreaHeight: number;
    factsOf: (desk: DeskModel, floor: Floor) => DeskFacts;
    selectedAgentId: string | null;
    tabStopAgentId: string | null;
    onkey: (event: KeyboardEvent, desk: DeskModel) => void;
    onopen: (agentId: string, control: HTMLElement) => void;
    onfocusdesk: (agentId: string) => void;
    onmenu: (desk: DeskModel, anchor: MenuAnchor) => void;
    /** Secondary click, Menu key, or Shift+F10 on a floor: opens its menu (0075/FR-003). */
    onfloormenu: (floor: Floor, anchor: MenuAnchor) => void;
    /** A press on the cork board of a floor: shows the Tasks view (0115/FR-007). */
    onopentasks: (tasks: TeamTasks | null) => void;
    /** True while the Floors list is hidden: a floor with no desk is then a tab stop. */
    isFloorsListHidden: boolean;
    /** The scene stopped drawing; the view shows the error instead (0051/FR-005). */
    onfailure: (failure: SceneFailure, error: unknown) => void;
    /** Calls back with each action record entry as the office records it (0081). */
    watchActions: (listener: (entry: ActionEntry) => void) => () => void;
  }

  let {
    layout,
    projectGroups,
    headerHeight,
    floorAreaHeight,
    factsOf,
    selectedAgentId,
    tabStopAgentId,
    onkey,
    onopen,
    onfocusdesk,
    onmenu,
    onfloormenu,
    onopentasks,
    isFloorsListHidden,
    onfailure,
    watchActions,
  }: Props = $props();

  /** The desk button's padding, which lies around the room for the art. */
  const DESK_PADDING = 4;
  /**
   * Over every row; the hovered desk (`hover:z-1000`) and the focused desk
   * (`focus-within:z-1001`) still come over the selected one.
   */
  const SELECTED_LAYER = 900;
  /** A name up to this length is never cut in a caption (0114/FR-004). */
  const SHORT_NAME_LETTERS = 8;
  /** Far past the sides, so a desk card that opens past the floors stays whole. */
  const CLIP_OUTSET = "-100vmax";
  /** The attribute of the root that the theme choice sets. */
  const THEME_ATTRIBUTE = "data-theme";
  /** The system's forced-colors (high contrast) mode, which keeps the day look (0092/FR-001). */
  const FORCED_COLORS_QUERY = "(forced-colors: active)";
  // The icon color tints the main text, which the sleep sign shows in.
  const ICON_COLOR_ATTRIBUTE = "data-icon-color";

  let root = $state<HTMLElement | null>(null);
  let canvas = $state<HTMLCanvasElement | null>(null);
  let scrollingFloors = $state<HTMLElement | null>(null);
  let scrollingFrames = $state<HTMLElement | null>(null);
  let scene = $state.raw<OfficeScene | null>(null);
  /** True once the scene has drawn a frame, so a signal has desks to run between. */
  let hasDrawnFrame = $state(false);

  // The CEO floor, the top floor, keeps one place in the page whether it is
  // pinned or not, so a focused desk on it keeps the focus when the pin changes.
  const ceoFloor = $derived(
    layout.floors.find(({ floor }) => floor.kind === "ceo"),
  );
  const ceoHeight = $derived(ceoFloor?.height ?? 0);
  const plainFloors = $derived(
    floorsWithoutProject(layout.floors.map(({ floor }) => floor)),
  );
  const placedFloorById = $derived(
    new Map(layout.floors.map((placed) => [placed.floor.id, placed])),
  );
  function placedFloorsOf(floors: readonly Floor[]): IsometricFloor[] {
    return floors
      .map(({ id }) => placedFloorById.get(id))
      .filter((placed) => placed !== undefined);
  }

  const canvasHeight = $derived(
    Math.max(0, Math.min(floorAreaHeight - headerHeight, layout.height)),
  );
  const movingCharacters = $derived<MovingCharacter[]>(
    layout.floors.flatMap(({ desks, isPinned }) =>
      desks
        .map(({ desk, artBox }) => ({
          agentId: desk.agentId,
          look: lookOf(desk.agent.status),
          artBox,
          isPinned,
        }))
        .filter(({ look }) => isMoving(look)),
    ),
  );

  // Without an agent the CEO floor is the one tab stop of the building, so
  // the keyboard reaches the floor menu there; with agents the desks are.
  // While the Floors list is hidden, no other key reaches the menu of a floor,
  // so each floor with no desk is a tab stop too.
  const isOfficeEmpty = $derived(layout.desks.length === 0);

  function hasNoDesk(floor: Floor): boolean {
    return floor.lead === null && floor.others.length === 0;
  }

  function isFloorTabStop(floor: Floor): boolean {
    if (isOfficeEmpty && floor.kind === "ceo") return true;
    return isFloorsListHidden && hasNoDesk(floor);
  }

  // A desk opens its own menu and prevents the default, which bubbles here.
  function openFloorMenuAtPointer(event: MouseEvent, floor: Floor): void {
    if (event.defaultPrevented) return;
    event.preventDefault();
    onfloormenu(floor, pointerAnchorOf(event));
  }

  function openFloorMenuByKey(event: KeyboardEvent, floor: Floor): void {
    if (event.target !== event.currentTarget || !isFloorTabStop(floor)) return;
    if (!isMenuKey(event.key, event.shiftKey)) return;
    event.preventDefault();
    const sign = document.getElementById(`floor-${floor.id}`);
    onfloormenu(floor, sign ?? (event.currentTarget as HTMLElement));
  }

  function densityQueryOf(): string {
    return `(resolution: ${window.devicePixelRatio}dppx)`;
  }

  function isMotionOffNow(): boolean {
    return isMotionOff({
      prefersReducedMotion: window.matchMedia(REDUCED_MOTION_QUERY).matches,
      isHidden: document.hidden,
    });
  }

  // One frame at a time: scrolls, resizes, data changes, and motion ticks
  // that come before the next display frame share one drawing.
  let frameRequest: number | null = null;
  const pageClock: TickClock = {
    now: () => performance.now(),
    setTimer: (callback, delayMs) => window.setTimeout(callback, delayMs),
    clearTimer: (timer) => window.clearTimeout(timer),
  };
  const motionTick = createMotionTick(pageClock, requestFrame);
  // Without a graphics device the page can show the canvas one drawing late,
  // so the end of a scroll draws the floors once more at their last place.
  const scrollEndWatch = createScrollEndWatch(pageClock, requestFrame);
  const lookClock: LookClock = { ...pageClock, localTime: () => new Date() };
  const lookWatch = createLookWatch(lookClock, drawOnLookChange);

  function currentLook(): OfficeLook {
    return officeLookOf({
      time: lookClock.localTime(),
      officeLight: $officeLight.choice,
      isForcedColors: window.matchMedia(FORCED_COLORS_QUERY).matches,
    });
  }

  /** The look watch wakes each minute; a frame is asked only when the look changed. */
  function drawOnLookChange(): void {
    if (lookKeyOf(currentLook()) !== drawnLookKey) requestFrame();
  }

  // The test attributes of 0092/D9: the drawn look, which no code reads and
  // which is not in the accessibility tree.
  function showDrawnLook(look: OfficeLook): void {
    if (root === null) return;
    root.dataset.officeLook = lookNameOf(look);
    root.dataset.officeLamps = lampStateOf(look);
  }

  // A scene that draws no first frame cannot start here, and the view shows
  // the error instead of an empty canvas.
  const firstFrameWatch = createFirstFrameWatch(pageClock, canShowFrame, () =>
    onfailure(
      "start-failed",
      new Error(
        `No frame of the scene was drawn within ${FIRST_FRAME_LIMIT_MS} ms.`,
      ),
    ),
  );

  function canShowFrame(): boolean {
    return (
      root !== null &&
      canvas !== null &&
      !document.hidden &&
      root.clientWidth > 0 &&
      canvasHeight > 0
    );
  }

  function requestFrame(): void {
    if (frameRequest !== null) return;
    frameRequest = requestAnimationFrame(drawFrame);
  }

  let drawnContentKey: string | null = null;
  let drawnLookKey: string | null = null;
  let drawnMotionOff: boolean | null = null;

  function drawFrame(nowMs: number): void {
    frameRequest = null;
    if (root === null || canvas === null || document.hidden) return;
    const view = {
      top:
        canvas.getBoundingClientRect().top - root.getBoundingClientRect().top,
      width: root.clientWidth,
      height: canvasHeight,
    };
    clipUnderPinnedFloor(view.top);
    if (view.width === 0 || view.height === 0) return;
    drawScene(view, nowMs);
  }

  // The floors that scroll under the pinned CEO floor hide there with the
  // ground of their projects, as the scene hides them under its band.
  function clipUnderPinnedFloor(viewTop: number): void {
    const top = `${Math.max(0, viewTop)}px`;
    const clipPath =
      layout.pinnedHeight === 0
        ? ""
        : `inset(${top} ${CLIP_OUTSET} ${CLIP_OUTSET} ${CLIP_OUTSET})`;
    for (const layer of [scrollingFrames, scrollingFloors])
      layer?.style.setProperty("clip-path", clipPath);
  }

  // A drawing runs in a display frame, where no error boundary catches it,
  // so a failed drawing shows the error here (0051/FR-005).
  function drawScene(view: ViewWindow, nowMs: number): void {
    if (scene === null) return;
    const isOff = isMotionOffNow();
    const look = currentLook();
    try {
      // The look at the time of the drawing: a window that shows again
      // draws the current look, never a missed step (0092/FR-006).
      if (lookKeyOf(look) !== drawnLookKey) scene.setLook(look);
      scene.draw({
        view,
        pinnedHeight: layout.pinnedHeight,
        pixelRatio: window.devicePixelRatio,
        nowMs,
        isMotionOff: isOff,
      });
    } catch (error) {
      motionTick.stop();
      onfailure("draw-failed", error);
      return;
    }
    firstFrameWatch.frameDrawn();
    hasDrawnFrame = true;
    drawnMotionOff = isOff;
    drawnLookKey = lookKeyOf(look);
    showDrawnLook(look);
    motionTick.update(
      nextMotionAt(nowMs, isOff, movingCharacters, {
        window: view,
        pinnedHeight: layout.pinnedHeight,
      }),
    );
  }

  $effect(() => {
    const target = canvas;
    if (target === null) return;
    let isGone = false;
    let created: OfficeScene | null = null;
    const onContextLost = (event: Event) => {
      motionTick.stop();
      onfailure("context-lost", event);
    };
    target.addEventListener("webglcontextlost", onContextLost);
    firstFrameWatch.restart();
    loadOfficeScene(target).then(
      (loaded) => {
        if (isGone) {
          loaded.dispose();
          return;
        }
        created = loaded;
        scene = loaded;
      },
      (error: unknown) => {
        if (!isGone) onfailure("start-failed", error);
      },
    );
    return () => {
      isGone = true;
      target.removeEventListener("webglcontextlost", onContextLost);
      motionTick.stop();
      firstFrameWatch.stop();
      if (frameRequest !== null) cancelAnimationFrame(frameRequest);
      frameRequest = null;
      created?.dispose();
      scene = null;
      hasDrawnFrame = false;
      drawnContentKey = null;
      drawnLookKey = null;
    };
  });

  // The scene gets new content, and draws, only when its drawing changes.
  const sceneContent = $derived(sceneContentOf(layout));
  const contentKey = $derived(sceneContentKey(sceneContent));
  $effect(() => {
    if (scene === null || contentKey === drawnContentKey) return;
    drawnContentKey = contentKey;
    scene.setContent(untrack(() => sceneContent));
    requestFrame();
  });

  // The theme sets `data-theme` and the icon color `data-icon-color` on the
  // root; the scene takes its new colors.
  $effect(() => {
    const target = canvas;
    const current = scene;
    if (target === null || current === null) return;
    const observer = new MutationObserver(() => {
      current.setColors(sceneColorsOf(getComputedStyle(target)));
      requestFrame();
    });
    observer.observe(document.documentElement, {
      attributes: true,
      attributeFilter: [THEME_ATTRIBUTE, ICON_COLOR_ATTRIBUTE],
    });
    return () => observer.disconnect();
  });

  // The Office light choice and the system's forced-colors mode change the
  // look at once; "Follow the time of day" also needs the minute watch, which
  // runs only while the window shows (0092/FR-001, FR-006, FR-008).
  $effect(() => {
    const isFollowing = $officeLight.choice === "follow";
    requestFrame();
    if (!isFollowing) return;
    if (!document.hidden) lookWatch.start();
    return lookWatch.stop;
  });
  $effect(() => {
    const forcedColors = window.matchMedia(FORCED_COLORS_QUERY);
    forcedColors.addEventListener("change", requestFrame);
    return () => forcedColors.removeEventListener("change", requestFrame);
  });

  // The size observer does not see a change of the view height or of the
  // pinned band alone, so these draw on their own.
  const viewKey = $derived(
    `${canvasHeight} ${headerHeight} ${layout.pinnedHeight}`,
  );
  $effect(() => {
    void viewKey;
    requestFrame();
  });

  // A hidden window draws nothing; a scroll of the area that holds the
  // building draws, and once more at its end; a change of the motion setting
  // or of the view size draws once. Each drawing sets the motion tick again.
  $effect(() => {
    const building = root;
    if (building === null) return;
    const query = window.matchMedia(REDUCED_MOTION_QUERY);
    const onScroll = (event: Event) => {
      if (event.target instanceof Node && event.target.contains(building)) {
        requestFrame();
        scrollEndWatch.scrolled();
      }
    };
    // Some web views send no change event when the system setting turns off
    // again, so the setting is read again on focus (0032/FR-005).
    const onFocus = () => {
      if (isMotionOffNow() !== drawnMotionOff) requestFrame();
    };
    // A page that shows again gets the full time for its first frame.
    const onVisibility = () => {
      if (document.hidden) {
        motionTick.stop();
        lookWatch.stop();
        return;
      }
      if ($officeLight.choice === "follow") lookWatch.start();
      requestFrame();
      firstFrameWatch.restart();
    };
    // A move to a screen of another pixel density sends no resize, and the
    // query names one density, so it is made again for the new one.
    let densityQuery = window.matchMedia(densityQueryOf());
    const onDensityChange = () => {
      densityQuery.removeEventListener("change", onDensityChange);
      densityQuery = window.matchMedia(densityQueryOf());
      densityQuery.addEventListener("change", onDensityChange);
      requestFrame();
    };
    densityQuery.addEventListener("change", onDensityChange);
    const resizeObserver = new ResizeObserver(requestFrame);
    resizeObserver.observe(building);
    const listening = { passive: true, capture: true } as const;
    window.addEventListener("scroll", onScroll, listening);
    window.addEventListener("focus", onFocus);
    query.addEventListener("change", requestFrame);
    document.addEventListener("visibilitychange", onVisibility);
    return () => {
      resizeObserver.disconnect();
      window.removeEventListener("scroll", onScroll, listening);
      scrollEndWatch.stop();
      window.removeEventListener("focus", onFocus);
      query.removeEventListener("change", requestFrame);
      densityQuery.removeEventListener("change", onDensityChange);
      document.removeEventListener("visibilitychange", onVisibility);
    };
  });
</script>

<!--
  A short name stays whole. A long one starts with room for its first letters
  and shares the free width by its length, so the counts beside it are whole
  until no width is left for them, whatever the font.
-->
{#snippet captionName(name: string)}
  {#if name.length > SHORT_NAME_LETTERS}
    <span
      class="max-w-max shrink-0 basis-[3.5em] truncate"
      style:flex-grow={name.length}>{name}</span
    >
  {:else}
    <span class="shrink-0">{name}</span>
  {/if}
{/snippet}

{#snippet floorGroup(placed: IsometricFloor, offset: number)}
  {@const floor = placed.floor}
  {@const caption = floorCaption(floor)}
  {@const tasksText = floor.tasks === null ? null : teamTasksText(floor.tasks)}
  {@const signRise = Math.max(0, -placed.sign.top)}
  <!-- The empty office's CEO floor is its one tab stop and opens the floor menu by key; a secondary click on any floor does the same. -->
  <!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions -->
  <div
    role="group"
    aria-label="Floor {floor.label}"
    tabindex={isFloorTabStop(floor) ? 0 : -1}
    data-floor={floor.id}
    data-furniture={furnitureTextOf(furnitureOf(placed))}
    class="absolute inset-x-0"
    style:top="{placed.top - offset}px"
    style:height="{placed.height}px"
    style:scroll-margin-top="calc(var(--pinned-height) + {signRise}px)"
    oncontextmenu={(event) => openFloorMenuAtPointer(event, floor)}
    onkeydown={(event) => openFloorMenuByKey(event, floor)}
  >
    <h2
      id="floor-{floor.id}"
      tabindex="-1"
      class={[
        "absolute truncate rounded-[4px] border border-sign-line bg-sign px-3 text-xs leading-5 font-[650] text-fg",
        placed.sign.isCentered && "-translate-x-1/2",
      ]}
      style:top="{placed.sign.top}px"
      style:left="{placed.sign.x}px"
      style:height="{placed.sign.height}px"
      style:max-width="{placed.sign.maxWidth}px"
    >
      {floor.label}
    </h2>
    {#if placed.corkBox !== null}
      <!-- Not a tab stop: the building is one (0005/FR-008), and the navigation opens the Tasks view by key. -->
      <button
        type="button"
        tabindex="-1"
        aria-label="Show tasks"
        title={tasksText ?? undefined}
        data-cork-board
        class="absolute cursor-pointer"
        style:top="{placed.corkBox.top - placed.top}px"
        style:left="{placed.corkBox.left}px"
        style:width="{placed.corkBox.width}px"
        style:height="{placed.corkBox.height}px"
        onclick={() => onopentasks(floor.tasks)}
      ></button>
    {/if}
    {#each placed.desks as placedDesk (placedDesk.desk.agentId)}
      {@const desk = placedDesk.desk}
      {@const isSelected = desk.agentId === selectedAgentId}
      <div
        class="absolute z-(--layer) -translate-x-1/2 focus-within:z-1001 hover:z-1000"
        style:--layer={isSelected ? SELECTED_LAYER : placedDesk.row + 1}
        style:left="{placedDesk.artBox.left + placedDesk.artBox.width / 2}px"
        style:top="{placedDesk.artBox.top - placed.top - DESK_PADDING}px"
      >
        <Desk
          {desk}
          facts={factsOf(desk, floor)}
          {isSelected}
          isTabStop={desk.agentId === tabStopAgentId}
          {onkey}
          {onopen}
          {onfocusdesk}
          {onmenu}
          sceneArt={{
            width: placedDesk.artBox.width,
            height: placedDesk.artBox.height,
            propsKey: placedDesk.propsKey,
          }}
        />
      </div>
    {/each}
    {#if floor.hasNoLead && placed.emptyLeadPlate !== null}
      {@const plate = placed.emptyLeadPlate}
      <p
        data-no-lead
        class="absolute -translate-x-1/2 rounded-[4px] border border-sign-line bg-sign px-2 text-ui text-mut"
        style:top="{plate.top - placed.top}px"
        style:left="{plate.left + plate.width / 2}px"
      >
        {NO_LEAD_TEXT}
      </p>
    {/if}
    {#if floor.kind !== "no-team" && floor.note !== null}
      <!-- Made again for each text: WebKitGTK on KDE can leave the end of a
        longer text on the screen when the element only shrinks. -->
      {#key floor.note}
        <p
          data-floor-note
          class="absolute rounded-[4px] border border-sign-line bg-sign px-2 text-ui text-mut"
          style:top="{placed.groundTop - placed.top + NOTE_INSET_PX}px"
          style:left="{placed.backLeft + NOTE_INSET_PX}px"
          style:max-width="{NOTE_LONGEST_WIDTH_PX}px"
        >
          {floorNoteText(floor.note)}
        </p>
      {/key}
    {/if}
    <p
      class="absolute bottom-0 flex h-[17px] items-center gap-1 px-2.5 text-xs leading-[17px] font-semibold whitespace-nowrap text-mut"
      style:left="{placed.left}px"
      style:width="{placed.width}px"
      title={floorCaptionText(caption)}
      data-floor-caption
    >
      <span class="shrink-0">{caption.number}</span>
      <span aria-hidden="true">·</span>
      {@render captionName(caption.name)}
      {#if caption.project !== null}
        <span aria-hidden="true">·</span>
        {@render captionName(caption.project)}
      {/if}
      <span aria-hidden="true">·</span>
      <span class="truncate">{caption.agents}</span>
      {#if caption.needsYou !== null}
        <span aria-hidden="true">·</span>
        <span class="shrink-0 text-fg" data-floor-needs-you
          >{caption.needsYou}</span
        >
      {/if}
      {#if tasksText !== null}
        <span class="sr-only" data-floor-tasks>{tasksText}</span>
      {/if}
    </p>
  </div>
{/snippet}

<!-- The overlay layers stay under the sticky card header. -->
<div
  bind:this={root}
  class="relative isolate"
  style:height="{layout.height}px"
  data-isometric-building
>
  <!-- Before the canvas, so that the scene draws over the ground of a project. -->
  <div
    bind:this={scrollingFrames}
    class="pointer-events-none absolute inset-x-0 bottom-0"
    style:top="{ceoHeight}px"
  >
    <ProjectFrames frames={layout.projectFrames} offset={ceoHeight} />
  </div>
  <canvas
    bind:this={canvas}
    aria-hidden="true"
    class="pointer-events-none sticky block w-full"
    style:top="{headerHeight}px"
    style:height="{canvasHeight}px"
    style:margin-bottom="-{canvasHeight}px"
  ></canvas>
  <SignalLayer
    {layout}
    top={headerHeight}
    height={canvasHeight}
    isSceneShown={hasDrawnFrame}
    {watchActions}
  />
  {#if ceoFloor !== undefined}
    <div
      class={ceoFloor.isPinned ? "sticky z-10" : "relative"}
      style:top={ceoFloor.isPinned ? `${headerHeight}px` : undefined}
      style:height="{ceoHeight}px"
      style:--pinned-height="{headerHeight}px"
    >
      {@render floorGroup(ceoFloor, ceoFloor.top)}
    </div>
  {/if}
  <!--
    While the CEO floor is pinned, the floors below scroll under it; when it is
    not, a card that opens up from a lower floor may cover the CEO desks.
  -->
  <div
    bind:this={scrollingFloors}
    class="relative"
    class:isolate={layout.pinnedHeight > 0}
    style:height="{layout.height - ceoHeight}px"
    style:--pinned-height="{headerHeight + layout.pinnedHeight}px"
  >
    <ProjectHeaders frames={layout.projectFrames} offset={ceoHeight} />
    <!-- The groups take no place of their own: each floor stands where the layout puts it. -->
    {#each projectGroups as group (group.id)}
      <div role="group" aria-label={group.accessibleName}>
        {#each placedFloorsOf(group.floors) as placed (placed.floor.id)}
          {@render floorGroup(placed, ceoHeight)}
        {/each}
      </div>
    {/each}
    {#each placedFloorsOf(plainFloors) as placed (placed.floor.id)}
      {@render floorGroup(placed, ceoHeight)}
    {/each}
  </div>
</div>
