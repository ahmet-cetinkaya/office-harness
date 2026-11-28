<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { tick } from "svelte";
  import Button from "$shared/ui/button.svelte";
  import FailureMessage from "$shared/ui/failure-message.svelte";
  import BoardAnnouncer from "../components/board-announcer.svelte";
  import BoardColumn from "../components/board-column.svelte";
  import CardDetails from "../components/card-details.svelte";
  import CardForm from "../components/card-form.svelte";
  import {
    COLUMNS,
    cardsIn,
    isBoardEmpty,
    placeText,
    type CardStatus,
  } from "../models/board";
  import {
    CARD_ITEM_ATTRIBUTE,
    CARD_TITLE_ATTRIBUTE,
    cardToRefocus,
    movedCardAfterFocus,
  } from "../models/card-focus";
  import {
    INITIAL_BOARD,
    type BoardController,
  } from "../state/board-controller";

  interface Props {
    controller: BoardController;
    /** Leaves the view for the panel. */
    onback: () => void;
  }

  let { controller, onback }: Props = $props();

  const HEADING_ID = "board-heading";
  const DEFAULT_NEW_CARD_STATUS: CardStatus = "todo";

  // The controller's snapshot is a plain value, so the view keeps the last
  // seen one in runes state; the effect's cleanup stops the subscription.
  let snapshot = $state(INITIAL_BOARD);
  $effect(() => controller.subscribe((next) => (snapshot = next)));

  // The controller learns that the view is open, so the app can mount the live
  // region for the board while it is.
  $effect(() => {
    void controller.open();
    return () => controller.close();
  });

  // The column that the open form starts in, or null while it is closed.
  let formStatus = $state<CardStatus | null>(null);
  let detailsCardId = $state<string | null>(null);
  const detailsCard = $derived(
    snapshot.cards.find((card) => card.id === detailsCardId) ?? null,
  );

  // The card that the person moved by key or menu keeps focus: a move draws it
  // again in its new column, which would drop focus to the page.
  let movedCardId: string | null = null;

  function focusedCardId(): string | null {
    const item = document.activeElement?.closest(`[${CARD_ITEM_ATTRIBUTE}]`);
    return item?.getAttribute(CARD_ITEM_ATTRIBUTE) ?? null;
  }

  async function restoreFocus(): Promise<void> {
    await tick();
    const target = cardToRefocus(movedCardId, focusedCardId());
    if (target === null) return;
    document
      .querySelector<HTMLElement>(
        `[${CARD_TITLE_ATTRIBUTE}="${CSS.escape(target)}"]`,
      )
      ?.focus();
  }

  $effect(() => {
    void snapshot.cards;
    void restoreFocus();
  });

  function trackFocus(): void {
    movedCardId = movedCardAfterFocus(movedCardId, focusedCardId());
  }

  function moveKeepingFocus(cardId: string, status: CardStatus): void {
    movedCardId = cardId;
    void controller.moveCard(cardId, status);
  }

  function shiftKeepingFocus(cardId: string, step: -1 | 1): void {
    movedCardId = cardId;
    void controller.shiftCard(cardId, step);
  }

  // The controller sends nothing for the card's own column and says so.
  function dropCard(cardId: string, status: CardStatus): void {
    void controller.moveCard(cardId, status);
  }
</script>

<section aria-labelledby={HEADING_ID} class="flex flex-col gap-4">
  <div class="flex flex-wrap items-center justify-between gap-3">
    <h2
      id={HEADING_ID}
      tabindex="-1"
      class="text-xl font-semibold text-neutral-900 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-blue-700"
    >
      Board
    </h2>
    <div class="flex flex-wrap gap-3">
      <Button onclick={() => (formStatus = DEFAULT_NEW_CARD_STATUS)}
        >New card</Button
      >
      <Button variant="secondary" onclick={onback}>Back to the panel</Button>
    </div>
  </div>

  {#if snapshot.alreadyThere !== null}
    <p class="text-neutral-900">{snapshot.alreadyThere}</p>
  {/if}

  {#if snapshot.phase === "loading"}
    <p role="status" class="text-neutral-700">Loading the board.</p>
  {:else if snapshot.phase === "failed"}
    <FailureMessage
      lead="The board did not load."
      message={snapshot.failure ?? ""}
    />
    <div>
      <Button variant="secondary" onclick={() => void controller.load()}>
        Try again
      </Button>
    </div>
  {:else if isBoardEmpty(snapshot.cards, snapshot.phase === "ready")}
    <p class="text-neutral-700">
      The board has no cards yet. Use New card to add the first one.
    </p>
  {/if}

  <!-- A focus change anywhere in the board ends or keeps the focus rule. -->
  <div
    role="presentation"
    onfocusin={trackFocus}
    class="grid grid-cols-1 gap-4 md:grid-cols-4"
  >
    {#each COLUMNS as column (column.status)}
      <BoardColumn
        {column}
        cards={cardsIn(snapshot.cards, column.status)}
        isLoaded={snapshot.phase === "ready"}
        onopen={(cardId) => (detailsCardId = cardId)}
        onmove={moveKeepingFocus}
        onshift={shiftKeepingFocus}
        onadd={() => (formStatus = column.status)}
        ondrop={dropCard}
      />
    {/each}
  </div>
</section>

<!-- A modal dialog hides the page behind it from a screen reader, so the one
  region is mounted in the open dialog, or here when no dialog is open. -->
{#snippet announcer()}
  <BoardAnnouncer
    announcement={snapshot.announcement}
    count={snapshot.announcementCount}
  />
{/snippet}
{#if formStatus === null && detailsCard === null}
  {@render announcer()}
{/if}
{#if formStatus !== null}
  <CardForm
    initialStatus={formStatus}
    {announcer}
    onsave={controller.createCard}
    onclose={() => (formStatus = null)}
  />
{/if}
{#if detailsCard !== null}
  <CardDetails
    {controller}
    card={detailsCard}
    description={placeText(snapshot.cards, detailsCard)}
    {announcer}
    onclose={() => (detailsCardId = null)}
  />
{/if}
