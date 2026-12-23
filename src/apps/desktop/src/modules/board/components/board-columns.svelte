<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import type { Snippet } from "svelte";
  import { CARD_ITEM_ATTRIBUTE } from "../models/card-focus";
  import { scrollsSideways } from "../models/column-scroll";

  interface Props {
    onfocusin: () => void;
    children: Snippet;
  }

  let { onfocusin, children }: Props = $props();

  let area = $state<HTMLDivElement | null>(null);
  /** The area is a tab stop only while there is something to scroll to. */
  let isScrolling = $state(false);

  // The browser scrolls to a focused control only when none of it shows, so a
  // card that is partly outside is brought in here. A press with the pointer is
  // left alone: a card that moves under the pointer loses the click.
  function revealFocused(event: FocusEvent): void {
    onfocusin();
    const target = event.target;
    if (!(target instanceof HTMLElement) || target === area) return;
    if (!target.matches(":focus-visible")) return;
    const part =
      target.closest(`[${CARD_ITEM_ATTRIBUTE}]`) ?? target.closest("section");
    part?.scrollIntoView({ block: "nearest", inline: "nearest" });
  }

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
  onfocusin={revealFocused}
  role={isScrolling ? "region" : "presentation"}
  aria-label={isScrolling ? "Board columns" : undefined}
  tabindex={isScrolling ? 0 : undefined}
  class="grid min-h-48 flex-1 auto-cols-[minmax(min(17.5rem,100%),1fr)] grid-flow-col gap-2 overflow-auto"
>
  {@render children()}
</div>
