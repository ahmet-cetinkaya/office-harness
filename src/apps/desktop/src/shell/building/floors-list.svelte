<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import type { MenuAnchor } from "../../modules/organization";
  import type { Floor } from "./building";
  import { isMenuKey } from "./desk-focus";
  import { pointerAnchorOf } from "./pointer-anchor";

  interface Props {
    /** The floors that show, from the top floor down. */
    floors: readonly Floor[];
    /** Shows the Office view at this floor and puts focus on a desk. */
    onshow: (floorId: string) => void;
    /** Opens the menu of this floor at the anchor (0075/FR-003): secondary click, Menu key, or Shift+F10. */
    onmenu: (floorId: string, anchor: MenuAnchor) => void;
  }

  const HEADING_ID = "floors-list-heading";

  let { floors, onshow, onmenu }: Props = $props();

  // The default menu of the page would open over the floor menu otherwise.
  function openMenuAtPointer(event: MouseEvent, floorId: string): void {
    event.preventDefault();
    onmenu(floorId, pointerAnchorOf(event));
  }

  function openMenuByKey(event: KeyboardEvent, floorId: string): void {
    if (!isMenuKey(event.key, event.shiftKey)) return;
    event.preventDefault();
    onmenu(floorId, event.currentTarget as HTMLElement);
  }
</script>

<section aria-labelledby={HEADING_ID} class="flex flex-col">
  <p id={HEADING_ID} class="px-2 pt-3 pb-1 text-xs text-mut">Floors</p>
  <ul class="flex max-h-60 flex-col gap-px overflow-y-auto">
    {#each floors as floor (floor.id)}
      <li>
        <button
          type="button"
          data-floor-row={floor.id}
          onclick={() => onshow(floor.id)}
          oncontextmenu={(event) => openMenuAtPointer(event, floor.id)}
          onkeydown={(event) => openMenuByKey(event, floor.id)}
          class="flex min-h-7 w-full items-center gap-2 rounded-md px-2 text-left text-ui text-fg hover:bg-s2"
        >
          <span
            class="flex min-w-0 flex-1 items-center gap-2 break-words before:h-[7px] before:w-[7px] before:shrink-0 before:rounded-full before:border-[1.5px] before:border-mut before:content-['']"
          >
            {floor.label}
          </span>
          <span
            class="text-xs {floor.needsYouCount > 0
              ? 'font-semibold text-acc'
              : 'text-mut'}"
          >
            {floor.needsYouCount}
            <span class="sr-only">need you</span>
          </span>
        </button>
      </li>
    {/each}
  </ul>
</section>
