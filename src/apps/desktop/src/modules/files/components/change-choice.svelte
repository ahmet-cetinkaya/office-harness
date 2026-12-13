<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import {
    CHANGES_CHOICES,
    choiceGroupName,
    choiceLabel,
    nextChangesChoice,
    type ChangesChoice,
  } from "../models/branch-compare";

  interface Props {
    selected: ChangesChoice;
    onchoose: (choice: ChangesChoice) => void;
  }

  let { selected, onchoose }: Props = $props();

  let group = $state<HTMLElement | null>(null);

  // Left and Right move and select, as the tabs do (0033/FR-003).
  function moveChoice(event: KeyboardEvent): void {
    const target = nextChangesChoice(selected, event.key);
    if (target === null) return;
    event.preventDefault();
    onchoose(target);
    const radios = group?.querySelectorAll<HTMLElement>('[role="radio"]');
    radios?.[CHANGES_CHOICES.indexOf(target)]?.focus();
  }
</script>

<div
  bind:this={group}
  role="radiogroup"
  aria-label={choiceGroupName(selected)}
  class="flex gap-1"
>
  {#each CHANGES_CHOICES as choice (choice)}
    <button
      type="button"
      role="radio"
      aria-checked={selected === choice}
      tabindex={selected === choice ? 0 : -1}
      class="min-h-[26px] rounded-md border border-hair px-3 text-ui text-fg hover:bg-s2 aria-checked:border-pri aria-checked:bg-pri/15 aria-checked:font-medium aria-checked:text-pri"
      onclick={() => onchoose(choice)}
      onkeydown={moveChoice}
    >
      {choiceLabel(choice)}
    </button>
  {/each}
</div>
