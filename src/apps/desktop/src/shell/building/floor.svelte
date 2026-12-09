<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import Button from "$shared/ui/button.svelte";
  import {
    floorCaption,
    type Desk as DeskModel,
    type Floor,
    type FloorNote,
  } from "./building";
  import Desk from "./desk.svelte";
  import DeskArt from "./desk-art.svelte";
  import type { DeskFacts } from "./desk-text";
  import {
    CEO_FLOOR_WIDTH,
    columnsFor,
    isFloorPinned,
    LEAD_OFFICE_WIDTH,
    MEMBER_COLUMN_WIDTH,
    type FloorLayout,
  } from "./floor-layout";
  import { trackInView } from "./motion";
  import Plant from "./plant.svelte";

  interface Props {
    floor: Floor;
    layout: FloorLayout;
    /**
     * The height of the pinned CEO floor, which the CEO floor writes and the
     * other floors read to keep a scrolled-to desk out from under it.
     */
    pinnedHeight: number;
    /** The height of the sticky card header, which covers the top of the scroll area. */
    headerHeight: number;
    factsOf: (desk: DeskModel, floor: Floor) => DeskFacts;
    selectedAgentId: string | null;
    tabStopAgentId: string | null;
    onkey: (event: KeyboardEvent, desk: DeskModel) => void;
    onopen: (agentId: string, control: HTMLElement) => void;
    onfocusdesk: (agentId: string) => void;
    /** The action that an office with no agents offers (0032 edge cases). */
    oncreateagent: () => void;
  }

  const NOTE_TEXT: Record<FloorNote, string> = {
    "no-agents": "The office has no agents yet.",
    "no-ceo": "The office has no CEO.",
    "ceo-outside-choice":
      "The CEO is outside the project choice or the search.",
    "no-members": "This team has no members.",
  };
  const OFFICE_NAME: Record<string, string> = {
    ceo: "CEO office",
    team: "Lead office",
  };

  const WALL_HEIGHT = 54;
  // The mockup's windows are 50x34 and 83.3 px apart, the first 33.6 px in.
  const PANE_PERIOD = 83.3;
  const PANE_OFFSET = 33.6;
  const PANE_WIDTH = 50;
  const PANE_HEIGHT = 34;
  const PANE_TOP = 9;
  const PANE_RADIUS = 2;
  const TILE_SIZE = "28px 22px";
  // The floor is the tiled ground; the glass tint lies over the carpet of an office.
  const TILED_GROUND =
    "linear-gradient(var(--tile) 1px, transparent 1px), linear-gradient(90deg, var(--tile) 1px, transparent 1px)";

  let {
    floor,
    layout,
    pinnedHeight = $bindable(),
    headerHeight,
    factsOf,
    selectedAgentId,
    tabStopAgentId,
    onkey,
    onopen,
    onfocusdesk,
    oncreateagent,
  }: Props = $props();

  const headingId = $derived(`floor-${floor.id}`);
  const panesId = $derived(`${headingId}-panes`);
  const officeName = $derived(OFFICE_NAME[floor.kind] ?? null);
  const caption = $derived(floorCaption(floor));
  const columns = $derived(columnsFor(layout, floor.kind));
  const isPinned = $derived(isFloorPinned(layout, floor));
  const isCeoFloor = $derived(floor.kind === "ceo");
  // The CEO floor is compact, so its office takes the whole floor instead of
  // sitting beside member rows.
  const isOfficeBeside = $derived(layout.isLeadBeside && !isCeoFloor);
  let ownHeight = $state(0);
  $effect(() => {
    if (floor.kind === "ceo") pinnedHeight = isPinned ? ownHeight : 0;
  });
</script>

{#snippet deskOf(desk: DeskModel)}
  <Desk
    {desk}
    facts={factsOf(desk, floor)}
    isSelected={desk.agentId === selectedAgentId}
    isTabStop={desk.agentId === tabStopAgentId}
    {onkey}
    {onopen}
    {onfocusdesk}
  />
{/snippet}

<div
  role="group"
  aria-label="Floor {floor.label}"
  data-floor={floor.id}
  use:trackInView={headerHeight}
  bind:clientHeight={ownHeight}
  style:--pinned-height="calc(var(--header-height, 0px) + {isPinned
    ? 0
    : pinnedHeight}px)"
  class="relative scroll-mt-(--pinned-height) {isPinned
    ? 'sticky top-(--header-height) z-10 -mx-3 border-b border-hair bg-card px-3 pt-2 pb-3.5'
    : ''}"
>
  {#if isPinned}
    <!-- A row of its own: beside the floor it could lie under a plant. -->
    <p class="mb-1 text-right text-xs leading-4 text-mut" data-pinned-label>
      CEO · pinned
    </p>
  {/if}
  <div
    class="relative mx-auto flex w-full flex-col bg-floor"
    style:max-width={isCeoFloor ? `${CEO_FLOOR_WIDTH}px` : null}
  >
    <div class="relative" style:height="{WALL_HEIGHT}px">
      <svg
        class="pointer-events-none absolute inset-0 h-full w-full"
        aria-hidden="true"
        data-wall
      >
        <defs>
          <pattern
            id={panesId}
            width={PANE_PERIOD}
            height={WALL_HEIGHT}
            patternUnits="userSpaceOnUse"
          >
            <rect
              x={PANE_OFFSET}
              y={PANE_TOP}
              width={PANE_WIDTH}
              height={PANE_HEIGHT}
              rx={PANE_RADIUS}
              style="fill: var(--pane); stroke: var(--pane-line)"
            />
          </pattern>
        </defs>
        <rect width="100%" height={WALL_HEIGHT} style="fill: var(--wall)" />
        <rect width="100%" height={WALL_HEIGHT} fill="url(#{panesId})" />
        <rect
          y={WALL_HEIGHT - 1}
          width="100%"
          height="1"
          style="fill: var(--wall-line)"
        />
      </svg>
      <span class="absolute top-1 left-3"><Plant /></span>
      <span class="absolute top-1 right-3"><Plant /></span>
      <h2
        id={headingId}
        tabindex="-1"
        class="absolute top-3 left-1/2 h-[22px] -translate-x-1/2 rounded-[4px] border border-sign-line bg-sign px-3 text-xs leading-5 font-[650] whitespace-nowrap text-fg"
      >
        {floor.label}
      </h2>
    </div>
    <div
      class="flex flex-col gap-2 pt-1.5 pb-2 shadow-[inset_7px_0_0_var(--side-f),inset_-7px_0_0_var(--side-f)]"
      style:background-image={TILED_GROUND}
      style:background-size={TILE_SIZE}
    >
      {#if floor.note !== null}
        <p class="px-3 text-ui text-mut">{NOTE_TEXT[floor.note]}</p>
      {/if}
      {#if floor.note === "no-agents"}
        <div class="px-3">
          <Button size="compact" onclick={oncreateagent}>New agent</Button>
        </div>
      {/if}
      <div
        class="flex {isOfficeBeside ? 'flex-row items-stretch' : 'flex-col'}"
      >
        {#if officeName !== null}
          <div
            class="relative flex shrink-0 flex-col items-center gap-0.5 bg-carpet py-1.5 {isOfficeBeside
              ? 'pr-1'
              : 'w-full'}"
            style:width={isOfficeBeside ? `${LEAD_OFFICE_WIDTH}px` : null}
            data-office
          >
            <span
              aria-hidden="true"
              class="absolute inset-y-0 right-0 w-1 border-x border-glass-line bg-glass"
            ></span>
            <span class="self-start pl-3.5 text-xs leading-4 text-mut"
              >{officeName}</span
            >
            {#if floor.lead !== null}
              {@render deskOf(floor.lead)}
            {:else}
              <span class="relative block h-25 w-24" data-empty-office>
                <DeskArt />
              </span>
            {/if}
          </div>
        {/if}
        {#if floor.others.length > 0}
          <ul
            class="grid gap-y-[3px]"
            style:grid-template-columns="repeat({columns}, {MEMBER_COLUMN_WIDTH}px)"
          >
            {#each floor.others as desk (desk.agentId)}
              <li class="flex justify-center">{@render deskOf(desk)}</li>
            {/each}
          </ul>
        {/if}
      </div>
    </div>
    <p
      class="flex h-[17px] items-center gap-1 bg-slab px-2.5 text-xs leading-none font-semibold text-mut"
      data-floor-caption
    >
      {caption.summary}
      {#if caption.needsYou !== null}
        <span aria-hidden="true">·</span>
        <!-- Main text, not the accent: the accent on the light slab is 4.44:1,
          under the 4.5:1 text minimum (0033). -->
        <span class="text-fg" data-floor-needs-you>{caption.needsYou}</span>
      {/if}
    </p>
  </div>
</div>
