<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import type { Floor } from "./building";

  interface Props {
    /** The floors that show, from the top floor down. */
    floors: readonly Floor[];
    /** Shows the Office view at this floor and puts focus on a desk. */
    onshow: (floorId: string) => void;
  }

  const HEADING_ID = "floors-list-heading";

  let { floors, onshow }: Props = $props();
</script>

<section aria-labelledby={HEADING_ID} class="flex flex-col gap-1">
  <p id={HEADING_ID} class="px-3 text-sm font-medium text-mut">Floors</p>
  <ul class="flex max-h-60 flex-col gap-1 overflow-y-auto">
    {#each floors as floor (floor.id)}
      <li>
        <button
          type="button"
          data-floor-row={floor.id}
          onclick={() => onshow(floor.id)}
          class="flex min-h-11 w-full items-center justify-between gap-2 rounded-md px-3 text-left text-sm text-fg hover:bg-s2 focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-foc"
        >
          <span class="min-w-0 break-words">{floor.label}</span>
          <span class="text-mut">
            {floor.needsYouCount}
            <span class="sr-only">need you</span>
          </span>
        </button>
      </li>
    {/each}
  </ul>
</section>
