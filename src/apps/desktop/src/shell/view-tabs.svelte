<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { tabIndexAfterKey } from "./focus/tab-keys";
  import { VIEW_ICON_PATHS } from "./view-icons";
  import { VIEW_NAMES } from "./view-names";
  import type { MiddleView } from "./window-state";

  interface Props {
    openTabs: readonly MiddleView[];
    shownView: MiddleView;
    onshow: (view: MiddleView) => void;
    onclose: (view: MiddleView) => void;
  }

  const VIEW_TAB = "[data-view-tab]";
  // The share of the strip's width that one scroll button moves.
  const SCROLL_STEP_SHARE = 0.6;

  let { openTabs, shownView, onshow, onclose }: Props = $props();

  let list = $state<HTMLElement | null>(null);
  let hasOverflow = $state(false);
  let isAtStart = $state(true);
  let isAtEnd = $state(true);

  // The scroll buttons show only while tabs sit past an edge of the strip.
  function measureOverflow(): void {
    if (list === null) return;
    const { scrollLeft, scrollWidth, clientWidth } = list;
    hasOverflow = scrollWidth > clientWidth;
    // Layout rounds to fractions of a pixel, so an edge is reached within 1.
    isAtStart = scrollLeft < 1;
    isAtEnd = scrollLeft + clientWidth >= scrollWidth - 1;
  }

  $effect(() => {
    void openTabs;
    if (list === null) return;
    const observer = new ResizeObserver(measureOverflow);
    observer.observe(list);
    measureOverflow();
    return () => observer.disconnect();
  });

  function scrollTabs(direction: -1 | 1): void {
    if (list === null) return;
    list.scrollBy({ left: direction * list.clientWidth * SCROLL_STEP_SHARE });
    // The scroll event comes a frame later; the buttons must not lag behind.
    measureOverflow();
  }

  // With many tabs open the strip scrolls, so the shown tab is brought in.
  $effect(() => {
    void shownView;
    list
      ?.querySelector("[aria-current='page']")
      ?.scrollIntoView({ block: "nearest", inline: "nearest" });
  });

  // Left and Right move focus between the tabs; Enter or Space shows one.
  function moveBetweenTabs(event: KeyboardEvent, index: number): void {
    const next = tabIndexAfterKey(event.key, index, openTabs.length);
    if (next === null) return;
    event.preventDefault();
    list?.querySelectorAll<HTMLElement>(VIEW_TAB)[next]?.focus();
  }
</script>

<!-- A list and not a tab list: every tab but Office has a close control of
  its own, and a tab list may own only tabs. -->
<!-- The edge fades hint that more tabs sit past the edge where scrollbars
  overlay the content and stay hidden until scrolled. The close control is
  24 px wide, the least target size, though its glyph is small. -->
<!-- The strip's padding keeps the 2 px focus ring, set off by 2 px, inside
  the box that clips it. -->
{#snippet scrollButton(direction: -1 | 1, isAtEdge: boolean)}
  <button
    type="button"
    aria-label={direction === -1 ? "Scroll views left" : "Scroll views right"}
    aria-disabled={isAtEdge}
    onclick={() => scrollTabs(direction)}
    class="h-6 w-6 shrink-0 rounded-md border border-line text-[12.5px] text-fg hover:bg-s2 aria-disabled:text-mut aria-disabled:hover:bg-transparent"
  >
    <span aria-hidden="true">{direction === -1 ? "‹" : "›"}</span>
  </button>
{/snippet}

<div class="flex min-w-0 flex-1 items-center gap-1">
  {#if hasOverflow}
    {@render scrollButton(-1, isAtStart)}
  {/if}
  <div class="relative min-w-0 flex-1">
    <ul
      bind:this={list}
      aria-label="Open views"
      onscroll={measureOverflow}
      class="flex gap-1 overflow-x-auto px-1 py-1"
    >
      {#each openTabs as view, index (view)}
        <li
          class="flex h-[26px] shrink-0 items-center rounded-md data-[shown=true]:bg-s2"
          data-shown={view === shownView}
        >
          <button
            type="button"
            data-view-tab
            aria-current={view === shownView ? "page" : undefined}
            onclick={() => onshow(view)}
            onkeydown={(event) => moveBetweenTabs(event, index)}
            class="flex h-full items-center gap-1.5 rounded-md pl-2.5 text-[12.5px] text-mut hover:text-fg aria-[current=page]:text-fg {view ===
            'office'
              ? 'pr-2.5'
              : 'pr-1'}"
          >
            <svg
              aria-hidden="true"
              viewBox="0 0 24 24"
              class="h-3 w-3 shrink-0 fill-none stroke-current stroke-[1.75]"
              stroke-linecap="round"
              stroke-linejoin="round"
            >
              <path d={VIEW_ICON_PATHS[view]} />
            </svg>{VIEW_NAMES[view]}
          </button>
          {#if view !== "office"}
            <button
              type="button"
              aria-label={`Close ${VIEW_NAMES[view]}`}
              onclick={() => onclose(view)}
              class="h-6 w-6 rounded-md text-[12.5px] text-mut hover:text-fg"
            >
              <span aria-hidden="true">×</span>
            </button>
          {/if}
        </li>
      {/each}
    </ul>
    <span
      aria-hidden="true"
      class="pointer-events-none absolute inset-y-0 left-0 w-3 bg-linear-to-r from-bg to-transparent"
    ></span>
    <span
      aria-hidden="true"
      class="pointer-events-none absolute inset-y-0 right-0 w-3 bg-linear-to-l from-bg to-transparent"
    ></span>
  </div>
  {#if hasOverflow}
    {@render scrollButton(1, isAtEnd)}
  {/if}
</div>
