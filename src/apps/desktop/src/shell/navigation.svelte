<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import type { Snippet } from "svelte";
  import { openRepositoryLink, toCoreRequestError } from "../core/api";
  import { SUPPORT_LABEL, SUPPORT_URL } from "../modules/about";
  import { AppIcon, CLOSE_TILE_INSET } from "../modules/icon-color";
  import type { MenuAnchor } from "../modules/organization";
  import type { Building } from "./building/building";
  import FloorsList from "./building/floors-list.svelte";
  import { VIEW_ICON_PATHS } from "./view-icons";
  import { BOTTOM_VIEWS, VIEW_NAMES } from "./view-names";
  import { MIDDLE_VIEWS, type MiddleView } from "./window-state";

  interface Props {
    shownView: MiddleView;
    /** The number to show beside a view's name, or undefined for none. */
    counts: Partial<Record<MiddleView, number>>;
    onshow: (view: MiddleView) => void;
    /** The building of the Office view, whose floors are listed under the views. */
    building: Building;
    onshowfloor: (floorId: string) => void;
    /** Opens the menu of a floor of the Office view, at the anchor. */
    onfloormenu: (floorId: string, anchor: MenuAnchor) => void;
    /** The short Needs you list, between the two groups of rows. */
    children: Snippet;
    /** True while the region shows icons: no floors and no short list. */
    isCompact: boolean;
    /** True while the office hold is on; the Settings row, which holds Safety, then says so. */
    isOfficeHeld: boolean;
  }

  let {
    shownView,
    counts,
    onshow,
    building,
    onshowfloor,
    onfloormenu,
    children,
    isCompact,
    isOfficeHeld,
  }: Props = $props();

  // The label of an icon shows beside it on hover and on focus. The region
  // scrolls and would clip it, so the label is placed from the icon.
  let label = $state<{ view: MiddleView; left: number; top: number } | null>(
    null,
  );

  function showLabel(view: MiddleView, icon: HTMLElement): void {
    const box = icon.getBoundingClientRect();
    label = { view, left: box.right, top: box.top + box.height / 2 };
  }

  function hideOnEscape(event: KeyboardEvent): void {
    if (event.key === "Escape" && label !== null) {
      label = null;
      event.stopPropagation();
    }
  }

  const MIDDLE_BUTTON = 1;
  // A heart on the 20 by 20 grid of the view icons.
  const SUPPORT_ICON_PATH =
    "M10 16.5S3 12.2 3 7.6A3.6 3.6 0 0 1 10 6a3.6 3.6 0 0 1 7 1.6c0 4.6-7 8.9-7 8.9z";
  let supportFailure = $state<string | null>(null);

  async function openSupport(event: MouseEvent): Promise<void> {
    // The webview never leaves the app; the system browser opens the page.
    // A middle click would ask for a new window, so it is handled the same.
    if (event.type === "auxclick" && event.button !== MIDDLE_BUTTON) return;
    event.preventDefault();
    supportFailure = null;
    try {
      await openRepositoryLink(SUPPORT_URL);
    } catch (rejection) {
      supportFailure = toCoreRequestError(rejection).message;
    }
  }

  const PRODUCT_NAME = "office-harness";
  // Larger than the 24 px view icons, so it reads as the app icon (0083/FR-007).
  const NAVIGATION_ICON_SIZE = 36;
  const HOLD_VIEW: MiddleView = "settings";
  /** Their numbers wait for the person. */
  const ATTENTION_VIEWS: readonly MiddleView[] = ["needs-you", "memory"];

  const topViews = MIDDLE_VIEWS.filter((view) => !BOTTOM_VIEWS.includes(view));
</script>

{#snippet rows(views: readonly MiddleView[])}
  <ul class="flex flex-col gap-px">
    {#each views as view (view)}
      {@const isHeld = isOfficeHeld && view === HOLD_VIEW}
      <li>
        <a
          href={`#${view}`}
          aria-current={view === shownView ? "page" : undefined}
          onclick={(event) => {
            event.preventDefault();
            onshow(view);
          }}
          onmouseenter={(event) => showLabel(view, event.currentTarget)}
          onfocus={(event) => showLabel(view, event.currentTarget)}
          onmouseleave={() => (label = null)}
          onblur={() => (label = null)}
          onkeydown={hideOnEscape}
          class="flex w-full items-center rounded-md hover:bg-s2 {isHeld
            ? 'text-acc'
            : 'text-fg'} aria-[current=page]:bg-s2 {isCompact
            ? 'min-h-11 flex-col justify-center py-1 text-xs'
            : 'min-h-7 gap-2 px-2 text-left text-ui'}"
        >
          <svg
            aria-hidden="true"
            viewBox="0 0 20 20"
            class="shrink-0 fill-none stroke-current stroke-[1.6] {isCompact
              ? 'h-6 w-6'
              : isHeld
                ? 'h-[15px] w-[15px]'
                : 'h-[15px] w-[15px] text-mut'}"
            stroke-linecap="round"
            stroke-linejoin="round"
          >
            <path d={VIEW_ICON_PATHS[view]} />
          </svg>
          {#if isCompact}
            <span class="sr-only">{VIEW_NAMES[view]}</span>
          {:else}
            <span class="min-w-0 flex-1 truncate">{VIEW_NAMES[view]}</span>
          {/if}
          {#if isHeld}
            <span class={isCompact ? "sr-only" : "text-xs font-medium"}
              >On hold</span
            >
          {/if}
          {#if counts[view] !== undefined}
            <span
              class="text-xs {ATTENTION_VIEWS.includes(view) && counts[view] > 0
                ? 'font-semibold text-acc'
                : 'text-mut'}">{counts[view]}</span
            >
          {/if}
          {#if isCompact && label?.view === view}
            <span
              aria-hidden="true"
              style:left="{label.left}px"
              style:top="{label.top}px"
              class="fixed z-40 -translate-y-1/2 pl-2"
            >
              <span
                class="block rounded-md border border-line bg-s2 px-2 py-1 text-ui whitespace-nowrap text-fg"
              >
                {VIEW_NAMES[view]}
              </span>
            </span>
          {/if}
        </a>
      </li>
    {/each}
  </ul>
{/snippet}

<nav
  data-region="navigation"
  tabindex="-1"
  aria-label="Navigation"
  class="flex min-h-0 flex-col border-r border-hair bg-s1 px-1.5 py-2"
>
  <div
    class="flex min-h-0 flex-1 flex-col justify-between gap-px overflow-y-auto p-1"
  >
    <div class="flex flex-col gap-px">
      <div
        class="flex items-center gap-2 px-1.5 pt-1 pb-2.5 {isCompact
          ? 'justify-center'
          : ''}"
      >
        <AppIcon size={NAVIGATION_ICON_SIZE} tileInset={CLOSE_TILE_INSET} />
        {#if !isCompact}
          <span class="min-w-0 truncate text-ui font-semibold text-fg"
            >{PRODUCT_NAME}</span
          >
        {/if}
      </div>
      {#if !isCompact}
        <p class="px-2 pt-3 pb-1 text-xs text-mut">Views</p>
      {/if}
      {@render rows(topViews)}
      {#if !isCompact}
        <FloorsList {building} onshow={onshowfloor} onmenu={onfloormenu} />
      {/if}
    </div>
    {#if !isCompact}
      <div class="min-h-32 flex-1 overflow-y-auto">{@render children()}</div>
    {/if}
    <div class="flex flex-col gap-px">
      {@render rows(BOTTOM_VIEWS)}
      <a
        href={SUPPORT_URL}
        onclick={openSupport}
        onauxclick={openSupport}
        class="flex w-full items-center rounded-md text-mut hover:bg-s2 hover:text-fg {isCompact
          ? 'min-h-11 justify-center'
          : 'min-h-7 gap-2 px-2 text-left text-xs'}"
      >
        <svg
          aria-hidden="true"
          viewBox="0 0 20 20"
          class="shrink-0 fill-none stroke-current stroke-[1.6] {isCompact
            ? 'h-6 w-6'
            : 'h-[15px] w-[15px]'}"
          stroke-linecap="round"
          stroke-linejoin="round"
        >
          <path d={SUPPORT_ICON_PATH} />
        </svg>
        <span class={isCompact ? "sr-only" : "min-w-0 flex-1 truncate"}
          >{SUPPORT_LABEL}</span
        >
      </a>
      {#if supportFailure !== null}
        <p role="alert" class="px-2 pt-1 text-xs text-bad">
          The link did not open. {supportFailure}
        </p>
      {/if}
    </div>
  </div>
</nav>
