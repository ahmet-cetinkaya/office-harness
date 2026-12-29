<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import type { MenuAnchor } from "../../modules/organization";
  import Character from "../assets/characters/character.svelte";
  import { characterKindOf } from "../assets/characters/character-kind";
  import { mascotLookOf } from "../assets/characters/mascot-looks";
  import type { Desk } from "./building";
  import { CARD_WIDTH, placeCard, type CardPlacement } from "./card-placement";
  import DeskArt from "./desk-art.svelte";
  import { accessibleName, type DeskFacts } from "./desk-text";
  import { pointerAnchorOf } from "./pointer-anchor";
  import { motionTimingOf } from "./motion";
  import { GLYPH_SIZE, statusGlyphPath } from "./status-glyph";

  interface Props {
    desk: Desk;
    facts: DeskFacts;
    isSelected: boolean;
    /** True for the one desk that holds the tab stop of the building. */
    isTabStop: boolean;
    /** Every key on the desk goes to the building, which owns the moves. */
    onkey: (event: KeyboardEvent, desk: Desk) => void;
    /** Click: opens the agent in the agent region. */
    onopen: (agentId: string, control: HTMLElement) => void;
    onfocusdesk: (agentId: string) => void;
    /** Secondary click: opens the agent menu at the pointer (0075/FR-001). */
    onmenu: (desk: Desk, anchor: MenuAnchor) => void;
    /**
     * In the Isometric style the scene draws the desk and its character, and
     * the desk leaves this much room for them instead of drawing its own art.
     */
    sceneArt?: { width: number; height: number; propsKey: string } | null;
  }

  const ESCAPE = "Escape";
  const SPACE = " ";

  let {
    desk,
    facts,
    isSelected,
    isTabStop,
    onkey,
    onopen,
    onfocusdesk,
    onmenu,
    sceneArt = null,
  }: Props = $props();

  // The card shows while the desk has focus or the pointer is over the desk
  // or the card, which is a child of the same wrapper, so moving the pointer
  // onto the card keeps it. Escape hides it until focus and pointer have left.
  let isFocused = $state(false);
  let isPointerOver = $state(false);
  let isDismissed = $state(false);
  const timing = $derived(motionTimingOf(desk.agentId));
  /** The mascot that the scene draws at this desk, for tests (0076/D7). */
  const sceneMascot = $derived.by(() => {
    const kind = characterKindOf(desk.agent.command);
    return `${kind}:${mascotLookOf(kind)}`;
  });
  const plateTone = $derived(
    isSelected
      ? "border-pri bg-pri text-pri-ink"
      : "border-plate-line bg-plate text-fg",
  );
  // The ring lies outside the plate, so that the plate keeps its 34 px.
  // The bold status of a desk that needs the person is the widest one: up to
  // 114 px in a wide system font. The plate has room for it, and with its ring
  // it stays in the 144 px of a desk column.
  const plateInset = $derived(desk.hasNeedsYou ? "px-0.5" : "px-2");
  const glyphGap = $derived(desk.hasNeedsYou ? "gap-0.5" : "gap-1");
  const ringTone = $derived(
    desk.hasNeedsYou
      ? "outline-2 outline-offset-2 outline-acc-ring outline-dashed"
      : "",
  );
  const statusTone = $derived(
    desk.hasNeedsYou && !isSelected ? "font-semibold text-acc" : "",
  );
  const isCardShown = $derived((isFocused || isPointerOver) && !isDismissed);

  // The card stays inside the building view, so its place is measured once it
  // has mounted.
  const VIEW_SELECTOR = "[data-building-view]";
  let wrapper = $state<HTMLElement | null>(null);
  let card = $state<HTMLElement | null>(null);
  let placement = $state<CardPlacement | null>(null);
  $effect(() => {
    const view = wrapper?.closest(VIEW_SELECTOR);
    if (!isCardShown || wrapper === null || card === null || !view) {
      placement = null;
      return;
    }
    placement = placeCard({
      desk: wrapper.getBoundingClientRect(),
      view: view.getBoundingClientRect(),
      cardHeight: card.offsetHeight,
      viewportHeight: window.innerHeight,
    });
  });

  function resetDismissal(): void {
    if (!isFocused && !isPointerOver) isDismissed = false;
  }

  function dismissCard(event: KeyboardEvent): void {
    if (event.key === ESCAPE && isCardShown) isDismissed = true;
  }

  // The button holds the plate and the room of the drawn mascot, so one
  // handler serves both; the page's own menu never shows (0075/FR-005).
  function openMenuAtPointer(event: MouseEvent): void {
    event.preventDefault();
    onmenu(desk, pointerAnchorOf(event));
  }

  // A button clicks on the release of Space, which the building took as select.
  function keepSpaceFromClicking(event: KeyboardEvent): void {
    if (event.key === SPACE) event.preventDefault();
  }
</script>

<svelte:window onkeydown={dismissCard} />

{#snippet needsYouSign()}
  {#if desk.hasNeedsYou}
    <span
      class="absolute top-0 -right-3 grid h-5 w-5 place-items-center rounded-full bg-acc-ring text-acc-ink"
    >
      <svg
        class="h-3 w-3"
        viewBox="0 0 24 24"
        fill="currentColor"
        aria-hidden="true"
        data-sign="bell"
      >
        <path
          d="M12 3a6 6 0 0 0-6 6v4l-2 3h16l-2-3V9a6 6 0 0 0-6-6zm0 18a2 2 0 0 0 2-2h-4a2 2 0 0 0 2 2z"
        />
      </svg>
    </span>
  {/if}
{/snippet}

<div
  bind:this={wrapper}
  class="relative"
  role="presentation"
  onpointerenter={() => (isPointerOver = true)}
  onpointerleave={() => {
    isPointerOver = false;
    resetDismissal();
  }}
>
  <button
    type="button"
    data-agent-id={desk.agentId}
    tabindex={isTabStop ? 0 : -1}
    aria-label={accessibleName(facts)}
    aria-current={isSelected ? "true" : undefined}
    class="flex w-max max-w-35 min-w-24 scroll-mt-(--pinned-height,0px) flex-col items-center gap-0.5 rounded-md px-[3px] py-1 text-xs text-fg hover:bg-glass"
    onfocus={() => {
      isFocused = true;
      onfocusdesk(desk.agentId);
    }}
    onblur={() => {
      isFocused = false;
      resetDismissal();
    }}
    onkeydown={(event) => onkey(event, desk)}
    onkeyup={keepSpaceFromClicking}
    oncontextmenu={openMenuAtPointer}
    onclick={(event) => onopen(desk.agentId, event.currentTarget)}
  >
    {#if sceneArt === null}
      <span
        class="relative block h-25 w-24 shrink-0"
        style:--motion-delay="-{timing.delaySeconds}s"
        style:--bob-period="{timing.bobSeconds}s"
      >
        <DeskArt />
        <span class="absolute top-0 left-1/2 block w-24 -translate-x-1/2">
          <Character command={desk.agent.command} status={desk.agent.status} />
          {@render needsYouSign()}
        </span>
      </span>
    {:else}
      <span
        class="relative block shrink-0"
        style:width="{sceneArt.width}px"
        style:height="{sceneArt.height}px"
        data-scene-art
        data-desk-props={sceneArt.propsKey}
        data-mascot={sceneMascot}
      >
        {@render needsYouSign()}
      </span>
    {/if}
    <span
      class="flex h-[34px] w-max max-w-full min-w-[91px] flex-col rounded-[5px] border {plateInset} text-left leading-4 {plateTone} {ringTone}"
      data-sign={desk.hasNeedsYou ? "ring" : undefined}
    >
      <span class="flex min-w-0 items-center gap-1 font-mono font-semibold">
        {#if isSelected}
          <svg
            class="h-3 w-3 shrink-0"
            viewBox="0 0 12 12"
            fill="currentColor"
            aria-hidden="true"
            data-mark="selected"
          >
            <path d="M2 1l9 5-9 5z" />
          </svg>
        {/if}
        <span class="min-w-0 truncate" data-plate-name>{desk.name}</span>
        {#if desk.tag !== null}
          <span class="shrink-0">{desk.tag}</span>
        {/if}
      </span>
      <span class="flex items-center {glyphGap} whitespace-nowrap {statusTone}">
        <svg
          class="shrink-0"
          width={GLYPH_SIZE}
          height={GLYPH_SIZE}
          viewBox="0 0 {GLYPH_SIZE} {GLYPH_SIZE}"
          fill="currentColor"
          fill-rule="evenodd"
          aria-hidden="true"
          data-glyph
        >
          <path d={statusGlyphPath(desk.agent.status)} />
        </svg>
        <span class="min-w-0 truncate" data-plate-status>{desk.status}</span>
      </span>
    </span>
  </button>
  {#if isCardShown}
    <div
      bind:this={card}
      aria-hidden="true"
      data-focus-card
      style:left="{placement?.offsetX ?? 0}px"
      style:width="{placement?.width ?? CARD_WIDTH}px"
      class="absolute z-20 {placement?.isAbove
        ? 'bottom-full'
        : 'top-full'} flex flex-col gap-1 rounded-md border border-line bg-s1 p-3 text-sm text-fg"
    >
      <p class="font-semibold break-words">
        {facts.name}
        <span class="font-normal text-mut">{facts.role}</span>
      </p>
      <p class="text-mut">{facts.team}</p>
      {#if facts.project !== null}
        <p class="text-mut">Project {facts.project}</p>
      {/if}
      <p>{facts.status}</p>
      {#if facts.needsYou !== null}
        <p class="font-medium text-acc">{facts.needsYou}</p>
      {/if}
      <p class="break-words text-mut">{facts.lastLine}</p>
    </div>
  {/if}
</div>
