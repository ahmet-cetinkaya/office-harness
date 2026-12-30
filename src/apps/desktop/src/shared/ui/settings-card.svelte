<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import type { Snippet } from "svelte";
  import ReadMore from "./read-more.svelte";

  interface Props {
    title: string;
    /** The id of the heading, which names the card for assistive tech. */
    headingId: string;
    /** One muted line under the title. */
    summary: string;
    /** The full text behind the summary, shown on request. */
    details?: Snippet;
    children: Snippet;
  }

  let { title, headingId, summary, details, children }: Props = $props();
</script>

<section
  aria-labelledby={headingId}
  class="flex flex-col gap-4 rounded-[10px] border border-hair bg-card p-4"
>
  <header class="flex flex-col gap-1">
    <h3 id={headingId} class="text-[13px] font-semibold text-fg">{title}</h3>
    <p class="text-xs text-mut">{summary}</p>
    {#if details !== undefined}
      <ReadMore about={title}>{@render details()}</ReadMore>
    {/if}
  </header>
  {@render children()}
</section>
