<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import Button from "$shared/ui/button.svelte";
  import type { Desk as DeskModel, Floor, FloorNote } from "./building";
  import Desk from "./desk.svelte";
  import DeskArt from "./desk-art.svelte";
  import type { DeskFacts } from "./desk-text";
  import {
    columnsFor,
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

  const WALL_HEIGHT = 44;
  const PANE_PERIOD = 72;
  const TILE_SIZE = "28px 22px";
  // The floor is the tiled ground; the glass tint lies over the carpet of an office.
  const TILED_GROUND =
    "linear-gradient(var(--tile) 1px, transparent 1px), linear-gradient(90deg, var(--tile) 1px, transparent 1px)";
  const GLASS_OVER_CARPET =
    "linear-gradient(var(--glass), var(--glass)), var(--carpet)";

  let {
    floor,
    layout,
    pinnedHeight = $bindable(),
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
  const columns = $derived(columnsFor(layout, floor.kind));
  const isPinned = $derived(floor.kind === "ceo" && layout.isCeoPinned);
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
  use:trackInView
  bind:clientHeight={ownHeight}
  style:--pinned-height="{isPinned ? 0 : pinnedHeight}px"
  class="relative flex scroll-mt-(--pinned-height) flex-col gap-2 rounded-md border border-b-8 border-hair border-b-slab bg-floor px-4 pt-2 pb-4 shadow-[inset_6px_0_0_var(--side-f),inset_-6px_0_0_var(--side-f)] {isPinned
    ? 'sticky top-0 z-10'
    : ''}"
>
  <svg
    class="pointer-events-none absolute inset-x-0 top-0 z-0 w-full rounded-t-md"
    height={WALL_HEIGHT}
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
          x="14"
          y="8"
          width="44"
          height="28"
          rx="2"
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
  <span class="absolute top-1 left-3 z-0"><Plant /></span>
  <span class="absolute top-1 right-3 z-0"><Plant /></span>
  <h2
    id={headingId}
    tabindex="-1"
    class="relative z-10 mx-auto w-fit rounded-md border border-sign-line bg-sign px-3 py-0.5 text-sm font-semibold text-fg"
  >
    {floor.label}
    {#if floor.needsYouCount > 0}
      <span class="font-normal text-acc" data-floor-needs-you>
        ({floor.needsYouCount} need you)
      </span>
    {/if}
  </h2>
  <div
    class="relative z-10 flex flex-col gap-2 pt-2"
    style:background-image={TILED_GROUND}
    style:background-size={TILE_SIZE}
  >
    {#if floor.note !== null}
      <p class="text-mut">{NOTE_TEXT[floor.note]}</p>
    {/if}
    {#if floor.note === "no-agents"}
      <div>
        <Button onclick={oncreateagent}>New agent</Button>
      </div>
    {/if}
    <div
      class="flex gap-4 {layout.isLeadBeside
        ? 'flex-row items-start'
        : 'flex-col'}"
    >
      {#if officeName !== null}
        <div
          class="flex w-42 shrink-0 flex-col items-center gap-0.5 rounded-md border border-glass-line p-1.5"
          style:background={GLASS_OVER_CARPET}
          data-office
        >
          <span class="self-start text-xs leading-4 text-mut">{officeName}</span
          >
          {#if floor.lead !== null}
            {@render deskOf(floor.lead)}
          {:else}
            <span class="relative block h-25 w-32" data-empty-office>
              <DeskArt />
            </span>
          {/if}
        </div>
      {/if}
      {#if floor.others.length > 0}
        <ul
          class="grid gap-y-3"
          style:grid-template-columns="repeat({columns}, {MEMBER_COLUMN_WIDTH}px)"
        >
          {#each floor.others as desk (desk.agentId)}
            <li>{@render deskOf(desk)}</li>
          {/each}
        </ul>
      {/if}
    </div>
  </div>
</div>
