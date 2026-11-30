<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { tick } from "svelte";
  import Button from "$shared/ui/button.svelte";
  import FailureMessage from "$shared/ui/failure-message.svelte";
  import ProjectSwitcher from "$shared/ui/project-switcher.svelte";
  import { ConfirmDialog } from "../../agent";
  import BoardAnnouncer from "../components/board-announcer.svelte";
  import BoardColumn from "../components/board-column.svelte";
  import CardDetails from "../components/card-details.svelte";
  import CardForm from "../components/card-form.svelte";
  import {
    COLUMNS,
    cardsIn,
    isBoardEmpty,
    placeText,
    visibleCards,
    type Card,
    type CardStatus,
  } from "../models/board";
  import {
    CARD_ITEM_ATTRIBUTE,
    CARD_TITLE_ATTRIBUTE,
    cardToRefocus,
    focusAfterDelete,
    movedCardAfterFocus,
  } from "../models/card-focus";
  import {
    INITIAL_BOARD,
    type BoardController,
    type Removal,
  } from "../state/board-controller";

  interface Named {
    id: string;
    name: string;
  }

  interface Props {
    controller: BoardController;
    /** The projects and agents of the office, for the form and the names. */
    projects: Named[];
    agents: Named[];
    /** The project choice shared with the panel: a project id, or null for
     * All projects (0029/FR-007). */
    projectChoice: string | null;
    onprojectchoice: (choice: string | null) => void;
    /** Leaves the view for the panel. */
    onback: () => void;
  }

  let {
    controller,
    projects,
    agents,
    projectChoice,
    onprojectchoice,
    onback,
  }: Props = $props();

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

  const nameOf = (list: Named[], id: string | null): string | null =>
    list.find((item) => item.id === id)?.name ?? null;
  const projectNameOf = (card: Card): string | null =>
    nameOf(projects, card.projectId);
  const assigneeNameOf = (card: Card): string | null =>
    nameOf(agents, card.assigneeId);

  // The cards that the project choice shows; counts and places count these.
  const shownCards = $derived(visibleCards(snapshot.cards, projectChoice));
  const hasNoCardsHere = $derived(
    projectChoice !== null &&
      snapshot.phase === "ready" &&
      shownCards.length === 0,
  );
  $effect(() =>
    controller.setProjectFilter({
      choice: projectChoice,
      label: nameOf(projects, projectChoice),
    }),
  );

  // The column that the open new-card form starts in, or null while it is
  // closed; the card that the open edit form changes, as it was shown.
  let formStatus = $state<CardStatus | null>(null);
  let editedCard = $state<Card | null>(null);
  let detailsCardId = $state<string | null>(null);
  let cardToDeleteId = $state<string | null>(null);
  const detailsCard = $derived(
    snapshot.cards.find((card) => card.id === detailsCardId) ?? null,
  );
  const cardToDelete = $derived(
    snapshot.cards.find((card) => card.id === cardToDeleteId) ?? null,
  );

  function edit(cardId: string): void {
    const card = snapshot.cards.find((candidate) => candidate.id === cardId);
    if (card === undefined) return;
    detailsCardId = null;
    editedCard = { ...card };
  }

  // The card whose delete the person confirmed keeps the focus rule until the
  // delete is answered; the dialogs gave focus back to its title button.
  let deletingCardId: string | null = null;

  async function confirmDelete(): Promise<void> {
    const card = cardToDelete;
    if (card === null) return;
    deletingCardId = card.id;
    // The dialog closes first, so a refusal is spoken in the page's region.
    cardToDeleteId = null;
    await controller.deleteCard(card.id);
    deletingCardId = null;
  }

  async function moveFocusAfter(removal: Removal): Promise<void> {
    const wasFocused =
      focusedCardId() === removal.cardId || deletingCardId === removal.cardId;
    if (!wasFocused) return;
    // Read before anything is announced: the announcement publishes a board
    // without the removed card.
    const card = snapshot.cards.find((item) => item.id === removal.cardId);
    const status = card?.status ?? "todo";
    const columnIds = cardsIn(shownCards, status).map((item) => item.id);
    const target = focusAfterDelete(columnIds, removal.cardId);
    if (!removal.isOwn && removal.changer.kind === "person") {
      controller.announceDeletedElsewhere(removal.title);
    }
    await tick();
    // After the dialog that closed gave its focus back.
    setTimeout(() => {
      const selector =
        target.kind === "card"
          ? `[${CARD_TITLE_ATTRIBUTE}="${CSS.escape(target.id)}"]`
          : `[data-add-column="${status}"] button`;
      document.querySelector<HTMLElement>(selector)?.focus();
    }, 0);
  }
  $effect(() =>
    controller.subscribeRemovals((removal) => void moveFocusAfter(removal)),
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
    <div class="flex flex-wrap items-end gap-3">
      <ProjectSwitcher
        {projects}
        value={projectChoice}
        onchange={onprojectchoice}
      />
      <Button onclick={() => (formStatus = DEFAULT_NEW_CARD_STATUS)}
        >New card</Button
      >
      <Button variant="secondary" onclick={onback}>Back to the panel</Button>
    </div>
  </div>

  {#if snapshot.alreadyThere !== null}
    <p class="text-neutral-900">{snapshot.alreadyThere}</p>
  {/if}
  {#if snapshot.hiddenText !== null}
    <p class="text-neutral-900">{snapshot.hiddenText}</p>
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
  {:else if hasNoCardsHere}
    <p class="text-neutral-700">This project has no cards.</p>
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
        cards={cardsIn(shownCards, column.status)}
        isLoaded={snapshot.phase === "ready"}
        {projectNameOf}
        {assigneeNameOf}
        onopen={(cardId) => (detailsCardId = cardId)}
        onedit={edit}
        ondelete={(cardId) => (cardToDeleteId = cardId)}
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
{#if formStatus === null && editedCard === null && detailsCard === null}
  {@render announcer()}
{/if}
{#if formStatus !== null}
  <CardForm
    initialStatus={formStatus}
    initialProjectId={projectChoice}
    {projects}
    {agents}
    {announcer}
    oncreate={controller.createCard}
    onupdate={controller.updateCard}
    onloadnote={controller.loadDetails}
    onclose={() => (formStatus = null)}
  />
{/if}
{#if editedCard !== null}
  <CardForm
    card={editedCard}
    {projects}
    {agents}
    {announcer}
    oncreate={controller.createCard}
    onupdate={controller.updateCard}
    onloadnote={controller.loadDetails}
    onclose={() => (editedCard = null)}
  />
{/if}
{#if detailsCard !== null}
  <CardDetails
    {controller}
    card={detailsCard}
    description={placeText(shownCards, detailsCard)}
    projectName={projectNameOf(detailsCard)}
    assigneeName={assigneeNameOf(detailsCard)}
    {announcer}
    onedit={() => edit(detailsCard.id)}
    ondelete={() => {
      cardToDeleteId = detailsCard.id;
      detailsCardId = null;
    }}
    onclose={() => (detailsCardId = null)}
  />
{/if}
{#if cardToDelete !== null}
  <ConfirmDialog
    text={{
      title: `Delete ${cardToDelete.title}?`,
      body: "The card leaves the board in every window. It cannot be undone.",
      confirmLabel: "Delete",
      isDestructive: true,
    }}
    onconfirm={() => void confirmDelete()}
    oncancel={() => (cardToDeleteId = null)}
  />
{/if}
