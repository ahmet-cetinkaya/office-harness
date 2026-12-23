<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import type { Snippet } from "svelte";
  import { scrollsSideways } from "../models/column-scroll";

  interface Props {
    onfocusin: () => void;
    children: Snippet;
  }

  let { onfocusin, children }: Props = $props();

  let area = $state<HTMLDivElement | null>(null);
  /** The area is a tab stop only while there is something to scroll to. */
  let isScrolling = $state(false);

  // The columns have a fixed lower width, so only the width of the area, which
  // the observer reports, decides whether they fit.
  $effect(() => {
    if (area === null) return;
    const watched = area;
    const resizes = new ResizeObserver(
      () => (isScrolling = scrollsSideways(watched)),
    );
    resizes.observe(watched);
    return () => resizes.disconnect();
  });
</script>

<!-- svelte-ignore a11y_no_noninteractive_tabindex -->
<div
  bind:this={area}
  data-board-columns
  {onfocusin}
  role={isScrolling ? "region" : "presentation"}
  aria-label={isScrolling ? "Board columns" : undefined}
  tabindex={isScrolling ? 0 : undefined}
  class="grid min-h-48 flex-1 auto-cols-[minmax(min(17.5rem,100%),1fr)] grid-flow-col gap-2 overflow-auto"
>
  {@render children()}
</div>
