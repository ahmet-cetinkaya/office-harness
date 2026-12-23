<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<!--
  The one header of the middle views: edge to edge at the top of the view, with
  one line below, and in place while the view scrolls. Put it first in the root
  of the view, outside the padding of the content.
-->
<script lang="ts">
  import type { Snippet } from "svelte";

  interface Props {
    /** The id of the heading, which names the view for assistive tech. */
    headingId: string;
    title: string;
    /** The end of the heading that only assistive technology reads. */
    spokenTitleEnd?: string;
    /** Shown after the title while it is above zero. */
    count?: number;
    /** What the view shows, right after the title. */
    context?: Snippet;
    /** The controls at the right edge. */
    actions?: Snippet;
    element?: HTMLElement | null;
    heading?: HTMLElement | null;
    height?: number;
  }

  let {
    headingId,
    title,
    spokenTitleEnd,
    count = 0,
    context,
    actions,
    element = $bindable(null),
    heading = $bindable(null),
    height = $bindable(0),
  }: Props = $props();

  // app.css keeps a control that takes the focus clear of the header with this
  // height. Only the content gets that margin: on the scroll area it would also
  // hold for the header's own controls, and a focus there would scroll the view.
  $effect(() => {
    element?.parentElement?.style.setProperty(
      "--view-header-height",
      `${height}px`,
    );
  });
</script>

<header
  bind:this={element}
  bind:offsetHeight={height}
  data-view-header
  class="sticky top-0 z-20 flex min-h-10 shrink-0 flex-wrap items-center gap-x-2 gap-y-1 border-b border-hair bg-card px-3 py-1"
>
  <h1
    bind:this={heading}
    id={headingId}
    data-view-heading
    tabindex="-1"
    class="text-ui font-bold text-fg"
  >
    {title}{#if spokenTitleEnd !== undefined}<span class="sr-only"
        >{` ${spokenTitleEnd}`}</span
      >{/if}
    {#if count > 0}
      <span class="font-normal text-mut">({count})</span>
    {/if}
  </h1>
  {@render context?.()}
  {#if actions !== undefined}
    <div class="ml-auto flex flex-wrap items-center gap-2">
      {@render actions()}
    </div>
  {/if}
</header>
