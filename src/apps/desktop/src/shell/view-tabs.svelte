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

  let { openTabs, shownView, onshow, onclose }: Props = $props();

  let list = $state<HTMLElement | null>(null);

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
  overlay the content and stay hidden until scrolled. -->
<div class="relative border-b border-hair">
  <ul
    bind:this={list}
    aria-label="Open views"
    class="flex gap-1 overflow-x-auto px-3 py-2"
  >
    {#each openTabs as view, index (view)}
      <li
        class="flex shrink-0 items-center rounded-full border border-hair data-[shown=true]:border-line data-[shown=true]:bg-s2"
        data-shown={view === shownView}
      >
        <button
          type="button"
          data-view-tab
          aria-current={view === shownView ? "page" : undefined}
          onclick={() => onshow(view)}
          onkeydown={(event) => moveBetweenTabs(event, index)}
          class="flex min-h-11 items-center gap-2 rounded-full pr-3 pl-4 text-sm text-fg aria-[current=page]:font-medium"
        >
          <svg
            aria-hidden="true"
            viewBox="0 0 24 24"
            class="h-4 w-4 shrink-0 fill-none stroke-current stroke-[1.75] text-mut"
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
            class="min-h-11 min-w-11 rounded-full text-mut hover:text-fg"
          >
            <span aria-hidden="true">×</span>
          </button>
        {/if}
      </li>
    {/each}
  </ul>
  <span
    aria-hidden="true"
    class="pointer-events-none absolute inset-y-0 left-0 w-3 bg-linear-to-r from-s1 to-transparent"
  ></span>
  <span
    aria-hidden="true"
    class="pointer-events-none absolute inset-y-0 right-0 w-3 bg-linear-to-l from-s1 to-transparent"
  ></span>
</div>
