<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import Button from "$shared/ui/button.svelte";
  import {
    placeText,
    type Card,
    type CardStatus,
    type Column,
  } from "../models/board";
  import BoardCard from "./board-card.svelte";

  interface Props {
    column: Column;
    /** The cards of this column, in board order. */
    cards: Card[];
    /** False while the board loads: the count then stays off. */
    isLoaded: boolean;
    onopen: (cardId: string) => void;
    onmove: (cardId: string, status: CardStatus) => void;
    onshift: (cardId: string, step: -1 | 1) => void;
    /** The person asked for a new card that starts in this column. */
    onadd: () => void;
    /** A card id was dropped on this column. */
    ondrop: (cardId: string, status: CardStatus) => void;
  }

  let {
    column,
    cards,
    isLoaded,
    onopen,
    onmove,
    onshift,
    onadd,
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
  class="flex min-w-0 flex-col gap-3 rounded-md border border-neutral-400 bg-neutral-50 p-3"
>
  <h3 id={headingId} class="text-base font-semibold text-neutral-900">
    {column.label}{#if isLoaded}<span class="font-normal text-neutral-700"
        >&nbsp;({cards.length})</span
      >{/if}
  </h3>
  {#if isLoaded && cards.length === 0}
    <p class="text-sm text-neutral-700">No cards.</p>
  {/if}
  <ul class="flex flex-col gap-2">
    {#each cards as card (card.id)}
      <BoardCard
        {card}
        description={placeText(cards, card)}
        onopen={() => onopen(card.id)}
        onmove={(status) => onmove(card.id, status)}
        onshift={(step) => onshift(card.id, step)}
      />
    {/each}
  </ul>
  <Button variant="secondary" onclick={onadd}>
    Add a card to {column.label}
  </Button>
</section>
