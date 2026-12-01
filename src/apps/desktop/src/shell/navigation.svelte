<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import type { Snippet } from "svelte";
  import type { Floor } from "./building/building";
  import FloorsList from "./building/floors-list.svelte";
  import { VIEW_ICON_PATHS } from "./view-icons";
  import { BOTTOM_VIEWS, VIEW_NAMES } from "./view-names";
  import { MIDDLE_VIEWS, type MiddleView } from "./window-state";

  interface Props {
    shownView: MiddleView;
    /** The number to show beside a view's name, or undefined for none. */
    counts: Partial<Record<MiddleView, number>>;
    onshow: (view: MiddleView) => void;
    /** The floors of the Office view, listed under the views. */
    floors: readonly Floor[];
    onshowfloor: (floorId: string) => void;
    /** The short Needs you list, between the two groups of rows. */
    children: Snippet;
    /** True while the region shows icons: no floors and no short list. */
    isCompact: boolean;
  }

  let {
    shownView,
    counts,
    onshow,
    floors,
    onshowfloor,
    children,
    isCompact,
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

  const topViews = MIDDLE_VIEWS.filter((view) => !BOTTOM_VIEWS.includes(view));
</script>

{#snippet rows(views: readonly MiddleView[])}
  <ul class="flex flex-col gap-1">
    {#each views as view (view)}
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
          class="flex min-h-11 w-full items-center rounded-md text-fg hover:bg-s2 aria-[current=page]:bg-s2 aria-[current=page]:font-medium {isCompact
            ? 'flex-col justify-center py-1 text-xs'
            : 'justify-between gap-2 px-3 text-left text-sm'}"
        >
          {#if isCompact}
            <svg
              aria-hidden="true"
              viewBox="0 0 24 24"
              class="h-6 w-6 shrink-0 fill-none stroke-current stroke-[1.75]"
              stroke-linecap="round"
              stroke-linejoin="round"
            >
              <path d={VIEW_ICON_PATHS[view]} />
            </svg>
            <span class="sr-only">{VIEW_NAMES[view]}</span>
          {:else}
            <span>{VIEW_NAMES[view]}</span>
          {/if}
          {#if counts[view] !== undefined}
            <span class="text-mut">{counts[view]}</span>
          {/if}
          {#if isCompact && label?.view === view}
            <span
              aria-hidden="true"
              style:left="{label.left}px"
              style:top="{label.top}px"
              class="fixed z-40 -translate-y-1/2 pl-2"
            >
              <span
                class="block rounded-md border border-line bg-s2 px-2 py-1 text-sm whitespace-nowrap text-fg"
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
  class="flex flex-col justify-between gap-6 overflow-y-auto border-r border-hair bg-s1 p-3"
>
  <div class="flex flex-col gap-3">
    {@render rows(topViews)}
    {#if !isCompact}
      <FloorsList {floors} onshow={onshowfloor} />
    {/if}
  </div>
  {#if !isCompact}
    <div class="min-h-32 flex-1 overflow-y-auto">{@render children()}</div>
  {/if}
  {@render rows(BOTTOM_VIEWS)}
</nav>
