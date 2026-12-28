<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { untrack } from "svelte";
  import type { MenuAnchor } from "../../modules/organization";
  import { floorsWithoutProject, type Building, type Floor } from "./building";
  import { isMenuKey } from "./desk-focus";

  interface Props {
    /** The floors that show and their project groups, from the top floor down. */
    building: Building;
    /** Shows the Office view at this floor and puts focus on a desk. */
    onshow: (floorId: string) => void;
    /** Opens the menu of this floor at the anchor with the Menu key or Shift+F10 (0075/FR-008). */
    onmenu: (floorId: string, anchor: MenuAnchor) => void;
  }

  const HEADING_ID = "floors-list-heading";

  let { building, onshow, onmenu }: Props = $props();

  const ceoFloors = $derived(
    building.floors.filter((floor) => floor.kind === "ceo"),
  );
  const plainFloors = $derived(floorsWithoutProject(building.floors));

  // A row that moves to another place or group is a new element, or loses
  // focus on its way; the row of the same floor takes the focus back
  // (0114/FR-006).
  let list = $state<HTMLElement | null>(null);
  let focusedFloorId: string | undefined;
  $effect.pre(() => {
    void building;
    const focused = document.activeElement;
    focusedFloorId =
      focused instanceof HTMLElement && untrack(() => list)?.contains(focused)
        ? focused.dataset.floorRow
        : undefined;
  });
  $effect(() => {
    void building;
    if (focusedFloorId === undefined) return;
    if (document.activeElement !== document.body) return;
    list
      ?.querySelector<HTMLElement>(
        `[data-floor-row="${CSS.escape(focusedFloorId)}"]`,
      )
      ?.focus();
  });

  function openMenuByKey(event: KeyboardEvent, floorId: string): void {
    if (!isMenuKey(event.key, event.shiftKey)) return;
    event.preventDefault();
    onmenu(floorId, event.currentTarget as HTMLElement);
  }
</script>

<!-- The usual hover surface does not stand apart from the ground of a project, so a row there has its own. -->
{#snippet rows(floors: readonly Floor[])}
  <ul class="flex flex-col gap-px">
    {#each floors as floor (floor.id)}
      <li>
        <button
          type="button"
          data-floor-row={floor.id}
          onclick={() => onshow(floor.id)}
          onkeydown={(event) => openMenuByKey(event, floor.id)}
          class="group flex min-h-7 w-full items-center gap-2 rounded-md px-2 py-[5px] text-left text-ui text-fg hover:bg-s2 in-data-project-group:hover:bg-group-row"
        >
          <span
            class="flex min-w-0 flex-1 items-center gap-2 break-words before:h-[7px] before:w-[7px] before:shrink-0 before:rounded-full before:border-[1.5px] before:border-mut before:content-['']"
          >
            {floor.label}
          </span>
          <span
            class="text-xs in-data-project-group:group-hover:text-fg {floor.needsYouCount >
            0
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
{/snippet}

<section aria-labelledby={HEADING_ID} class="flex flex-col">
  <p id={HEADING_ID} class="px-2 pt-3 pb-1 text-xs text-mut">Floors</p>
  <div bind:this={list} class="flex max-h-80 flex-col gap-1.5 overflow-y-auto">
    {@render rows(ceoFloors)}
    {#each building.projectGroups as group (group.id)}
      <div
        role="group"
        aria-label={group.accessibleName}
        data-project-group={group.id}
        class="shrink-0 rounded-lg bg-group pt-1 pb-0.5 forced-colors:border"
      >
        <p
          aria-hidden="true"
          title={group.label}
          class="truncate px-2 text-xs font-[650] text-fg"
        >
          {group.label}
        </p>
        {@render rows(group.floors)}
      </div>
    {/each}
    {#if plainFloors.length > 0}{@render rows(plainFloors)}{/if}
  </div>
</section>
