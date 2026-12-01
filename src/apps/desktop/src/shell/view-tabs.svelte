<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { VIEW_NAMES } from "./view-names";
  import type { MiddleView } from "./window-state";

  interface Props {
    openTabs: readonly MiddleView[];
    shownView: MiddleView;
    onshow: (view: MiddleView) => void;
    onclose: (view: MiddleView) => void;
  }

  let { openTabs, shownView, onshow, onclose }: Props = $props();
</script>

<!-- A list and not a tab list: every tab but Office has a close control of
  its own, and a tab list may own only tabs. -->
<ul
  aria-label="Open views"
  class="flex flex-wrap gap-1 border-b border-hair bg-s1 px-3 pt-2"
>
  {#each openTabs as view (view)}
    <li
      class="flex items-center rounded-t-md border border-b-0 border-hair data-[shown=true]:bg-bg"
      data-shown={view === shownView}
    >
      <button
        type="button"
        aria-current={view === shownView ? "page" : undefined}
        onclick={() => onshow(view)}
        class="min-h-11 px-3 text-sm text-fg focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-foc aria-[current=page]:font-medium"
      >
        {VIEW_NAMES[view]}
      </button>
      {#if view !== "office"}
        <button
          type="button"
          aria-label={`Close ${VIEW_NAMES[view]}`}
          onclick={() => onclose(view)}
          class="min-h-11 min-w-11 text-mut hover:text-fg focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-foc"
        >
          <span aria-hidden="true">×</span>
        </button>
      {/if}
    </li>
  {/each}
</ul>
