<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import * as DropdownMenu from "$shared/ui/dropdown-menu";
  import type { SaveState } from "../state/card-page-state";

  interface Props {
    /** "n of m in" and the column, or the column alone. */
    place: string;
    saveState: SaveState;
    canStepUp: boolean;
    canStepDown: boolean;
    onstep: (step: "up" | "down") => void;
    /** Null when the card can no longer be deleted. */
    ondelete: (() => void) | null;
    onclose: () => void;
  }

  let {
    place,
    saveState,
    canStepUp,
    canStepDown,
    onstep,
    ondelete,
    onclose,
  }: Props = $props();

  const SAVE_STATE_TEXT: Record<SaveState, string> = {
    untouched: "",
    unsaved: "Unsaved changes",
    saving: "Saving",
    saved: "Saved",
    not_saved: "Not saved",
    changed_elsewhere: "Changed elsewhere",
  };
  const ICON_BUTTON =
    "grid size-7 shrink-0 place-items-center rounded-md text-mut hover:bg-s2 hover:text-fg disabled:opacity-40 disabled:hover:bg-transparent";
</script>

{#snippet icon(path: string)}
  <svg
    aria-hidden="true"
    viewBox="0 0 20 20"
    class="h-4 w-4 fill-none stroke-current stroke-[1.8]"
    stroke-linecap="round"
    stroke-linejoin="round"
  >
    <path d={path} />
  </svg>
{/snippet}

<div data-part="top-bar" class="flex shrink-0 items-center gap-1 px-2.5 py-2">
  <button
    type="button"
    class={ICON_BUTTON}
    disabled={!canStepUp}
    title="Previous card"
    onclick={() => onstep("up")}
  >
    {@render icon("M5 12l5-5 5 5")}
    <span class="sr-only">Previous card</span>
  </button>
  <button
    type="button"
    class={ICON_BUTTON}
    disabled={!canStepDown}
    title="Next card"
    onclick={() => onstep("down")}
  >
    {@render icon("M5 8l5 5 5-5")}
    <span class="sr-only">Next card</span>
  </button>
  <span class="ml-1 min-w-0 truncate text-xs text-mut max-[500px]:sr-only"
    >{place}</span
  >
  <span class="mr-1.5 ml-auto text-xs whitespace-nowrap text-mut"
    >{SAVE_STATE_TEXT[saveState]}</span
  >
  {#if ondelete !== null}
    <DropdownMenu.Root>
      <DropdownMenu.Trigger class={ICON_BUTTON} title="Task actions">
        {@render icon("M4.5 10h.01M10 10h.01M15.5 10h.01")}
        <span class="sr-only">Task actions</span>
      </DropdownMenu.Trigger>
      <DropdownMenu.Content align="end">
        <DropdownMenu.Item isDanger onSelect={ondelete}
          >Delete</DropdownMenu.Item
        >
      </DropdownMenu.Content>
    </DropdownMenu.Root>
  {/if}
  <button type="button" class={ICON_BUTTON} title="Close" onclick={onclose}>
    {@render icon("M5 5l10 10M15 5L5 15")}
    <span class="sr-only">Close</span>
  </button>
</div>
