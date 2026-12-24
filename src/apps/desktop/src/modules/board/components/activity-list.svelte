<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { activityText, type ActivityNames } from "../models/activity-text";
  import { timeLook, type ActivityEntry } from "../models/board";
  import { visibleBodyText } from "../models/visible-body-text";

  interface Props {
    /** Newest first. */
    entries: ActivityEntry[];
    /** True when older entries were removed to keep the last 500. */
    isTrimmed: boolean;
    names: ActivityNames;
  }

  let { entries, isTrimmed, names }: Props = $props();

  const uid = $props.id();
  const NO_ACTIVITY_TEXT = "No activity yet";
  const TRIMMED_TEXT = "Older entries were removed; the last 500 are shown.";
  const SHOWN_FIRST = 5;

  let isExpanded = $state(false);
  let isLineCut = $state(false);
  const listed = $derived(isExpanded ? entries : entries.slice(0, SHOWN_FIRST));
  const hasMore = $derived(entries.length > SHOWN_FIRST || isLineCut);

  let list = $state<HTMLUListElement | null>(null);

  // "Show more" is also the way to the end of a line that is cut to fit. The
  // observer reports once when it starts, so each new list is measured too.
  $effect(() => {
    void listed;
    const lines = list;
    if (lines === null) return;
    const resizes = new ResizeObserver(() => {
      if (isExpanded) return;
      isLineCut = [...lines.querySelectorAll("[data-line]")].some(
        (line) => line.scrollWidth > line.clientWidth,
      );
    });
    resizes.observe(lines);
    return () => resizes.disconnect();
  });
</script>

<section
  class="flex flex-col gap-2 border-t border-hair pt-3"
  aria-labelledby="{uid}-heading"
>
  <h3 id="{uid}-heading" class="text-xs font-semibold text-mut">Activity</h3>
  {#if entries.length === 0}
    <p class="text-ui text-mut">{NO_ACTIVITY_TEXT}</p>
  {:else}
    <ul
      class="flex flex-col gap-1 text-xs text-mut"
      data-part="activity"
      bind:this={list}
    >
      {#each listed as entry (entry.id)}
        {@const happened = timeLook(entry.at, Date.now())}
        <li class="flex items-baseline gap-x-2.5">
          <span
            data-line
            class="min-w-0 flex-1 [unicode-bidi:isolate] {isExpanded
              ? '[overflow-wrap:anywhere]'
              : 'truncate'}">{visibleBodyText(activityText(entry, names))}</span
          >
          {#if happened !== null}
            <time class="shrink-0" datetime={happened.iso} title={happened.full}
              >{happened.relative}</time
            >
          {/if}
        </li>
      {/each}
    </ul>
  {/if}
  {#if isTrimmed && (isExpanded || !hasMore)}
    <p class="text-ui text-mut">{TRIMMED_TEXT}</p>
  {/if}
  {#if hasMore}
    <div>
      <button
        type="button"
        class="min-h-6 rounded-md px-1.5 text-xs text-mut hover:bg-s2 hover:text-fg"
        onclick={() => (isExpanded = !isExpanded)}
        >{isExpanded ? "Show less" : "Show more"}</button
      >
    </div>
  {/if}
</section>
