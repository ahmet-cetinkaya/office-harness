<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import type { Snippet } from "svelte";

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
      <details class="text-xs text-mut">
        <summary class="w-fit cursor-pointer text-fg underline">
          Read more<span class="sr-only"> about {title}</span>
        </summary>
        <div class="mt-1 flex flex-col gap-2">{@render details()}</div>
      </details>
    {/if}
  </header>
  {@render children()}
</section>
