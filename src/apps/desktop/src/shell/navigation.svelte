<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import type { Snippet } from "svelte";
  import type { Floor } from "./building/building";
  import FloorsList from "./building/floors-list.svelte";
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
  }

  let { shownView, counts, onshow, floors, onshowfloor, children }: Props =
    $props();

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
          class="flex min-h-11 w-full items-center justify-between gap-2 rounded-md px-3 text-left text-sm text-fg hover:bg-s2 focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-foc aria-[current=page]:bg-s2 aria-[current=page]:font-medium"
        >
          <span>{VIEW_NAMES[view]}</span>
          {#if counts[view] !== undefined}
            <span class="text-mut">{counts[view]}</span>
          {/if}
        </a>
      </li>
    {/each}
  </ul>
{/snippet}

<nav
  aria-label="Navigation"
  class="flex flex-col justify-between gap-6 border-b border-hair bg-s1 p-3 min-[960px]:overflow-y-auto min-[960px]:border-r min-[960px]:border-b-0"
>
  <div class="flex flex-col gap-3">
    {@render rows(topViews)}
    <FloorsList {floors} onshow={onshowfloor} />
  </div>
  <div class="min-h-32 flex-1 overflow-y-auto">{@render children()}</div>
  {@render rows(BOTTOM_VIEWS)}
</nav>
