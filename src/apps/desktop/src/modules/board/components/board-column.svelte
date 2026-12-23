<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import type { Snippet } from "svelte";
  import {
    placeText,
    type AssigneeLook,
    type Card,
    type CardStatus,
    type Column,
  } from "../models/board";
  import type { FocusStep } from "../models/card-focus";
  import BoardCard from "./board-card.svelte";

  interface Props {
    column: Column;
    /** The cards of this column, in board order. */
    cards: Card[];
    /** False while the board loads: the count then stays off. */
    isLoaded: boolean;
    /** The current names of a card's project and assignee, or null. */
    projectNameOf: (card: Card) => string | null;
    assigneeNameOf: (card: Card) => string | null;
    /** The picture data of a card's assignee, or null for its initials. */
    assigneeLookOf: (card: Card) => AssigneeLook | null;
    assigneePicture: Snippet<[AssigneeLook]>;
    /** True under All projects, where a card names the project it is in. */
    showProject: boolean;
    onopen: (cardId: string) => void;
    onedit: (cardId: string) => void;
    ondelete: (cardId: string) => void;
    onmove: (cardId: string, status: CardStatus) => void;
    onshift: (cardId: string, step: -1 | 1) => void;
    onfocusstep: (cardId: string, step: FocusStep) => void;
    /** The person asked for a new card that starts in this column. */
    onadd: () => void;
    /** The card that the card page shows, or null. */
    openCardId: string | null;
    /** A card id was dropped on this column. */
    ondrop: (cardId: string, status: CardStatus) => void;
  }

  let {
    column,
    cards,
    isLoaded,
    projectNameOf,
    assigneeNameOf,
    assigneeLookOf,
    assigneePicture,
    showProject,
    onopen,
    onedit,
    ondelete,
    onmove,
    onshift,
    onfocusstep,
    onadd,
    openCardId,
    ondrop,
  }: Props = $props();

  const headingId = $derived(`board-column-${column.status}`);

  function allowDrop(event: DragEvent): void {
    event.preventDefault();
    if (event.dataTransfer !== null) event.dataTransfer.dropEffect = "move";
  }

  function drop(event: DragEvent): void {
    event.preventDefault();
    const cardId = event.dataTransfer?.getData("text/plain") ?? "";
    if (cardId !== "") ondrop(cardId, column.status);
  }
</script>

<!-- The drop target is a pointer convenience; each move also has a button in
  the card's Actions list and the Alt+Arrow keys. -->
<section
  aria-labelledby={headingId}
  ondragover={allowDrop}
  ondrop={drop}
  class="flex min-w-0 flex-col gap-2 rounded-[10px] border border-hair bg-card p-2"
>
  <h3 id={headingId} class="text-ui font-bold text-fg">
    {column.label}{#if isLoaded}<span class="text-xs font-normal text-mut"
        >&nbsp;({cards.length})</span
      >{/if}
  </h3>
  {#if isLoaded && cards.length === 0}
    <p class="text-xs text-mut">No cards.</p>
  {/if}
  <ul class="flex flex-col gap-2">
    {#each cards as card (card.id)}
      <BoardCard
        {card}
        description={placeText(cards, card)}
        projectName={projectNameOf(card)}
        assigneeName={assigneeNameOf(card)}
        assigneeLook={assigneeLookOf(card)}
        {assigneePicture}
        {showProject}
        onopen={() => onopen(card.id)}
        onedit={() => onedit(card.id)}
        ondelete={() => ondelete(card.id)}
        onmove={(status) => onmove(card.id, status)}
        onshift={(step) => onshift(card.id, step)}
        onfocusstep={(step) => onfocusstep(card.id, step)}
        isOpen={card.id === openCardId}
      />
    {/each}
  </ul>
  <div data-add-column={column.status}>
    <button
      type="button"
      onclick={onadd}
      class="min-h-6 w-full rounded-md px-2 text-left text-ui text-mut hover:bg-s2 hover:text-fg"
    >
      <span aria-hidden="true">+&nbsp;</span>Add a card<span class="sr-only">
        to {column.label}</span
      >
    </button>
  </div>
</section>
