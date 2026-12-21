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
</script>

<section class="flex flex-col gap-3" aria-labelledby="{uid}-heading">
  <h3 id="{uid}-heading" class="text-base font-semibold text-fg">Activity</h3>
  {#if entries.length === 0}
    <p class="text-ui text-mut">{NO_ACTIVITY_TEXT}</p>
  {:else}
    <ul class="flex flex-col gap-1 text-ui" data-part="activity">
      {#each entries as entry (entry.id)}
        {@const happened = timeLook(entry.at, Date.now())}
        <li class="flex flex-wrap items-baseline gap-x-2">
          <span class="[unicode-bidi:isolate]"
            >{visibleBodyText(activityText(entry, names))}</span
          >
          {#if happened !== null}
            <time class="text-mut" datetime={happened.iso} title={happened.full}
              >{happened.relative}</time
            >
          {/if}
        </li>
      {/each}
    </ul>
  {/if}
  {#if isTrimmed}
    <p class="text-ui text-mut">{TRIMMED_TEXT}</p>
  {/if}
</section>
