<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { tick, type Snippet } from "svelte";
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
    columnLabel,
    isBoardEmpty,
    placeText,
    visibleCards,
    type AssigneeLook,
    type Card,
    type CardStatus,
  } from "../models/board";
  import {
    CARD_ITEM_ATTRIBUTE,
    CARD_TITLE_ATTRIBUTE,
    cardToRefocus,
    focusAfterDelete,
    movedCardAfterFocus,
    type FocusAfterDelete,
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
    agents: (Named & AssigneeLook)[];
    /** The archived agents: a card keeps its link and shows "archived" (0044). */
    archivedAgents: (Named & AssigneeLook)[];
    /** Draws the picture of an assignee; the shell owns the art. */
    assigneePicture: Snippet<[AssigneeLook]>;
    /** The project choice shared with the panel: a project id, or null for
     * All projects (0029/FR-007). */
    projectChoice: string | null;
    onprojectchoice: (choice: string | null) => void;
  }

  let {
    controller,
    projects,
    agents,
    archivedAgents,
    assigneePicture,
    projectChoice,
    onprojectchoice,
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
  const assigneeNameOf = (card: Card): string | null => {
    const archivedName = nameOf(archivedAgents, card.assigneeId);
    return archivedName === null
      ? nameOf(agents, card.assigneeId)
      : `${archivedName} (archived)`;
  };

  const assigneeLookOf = (card: Card): AssigneeLook | null =>
    [...agents, ...archivedAgents].find(
      (agent) => agent.id === card.assigneeId,
    ) ?? null;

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

  // The ids of the column that the edited card started in, as shown when the
  // form opened: where focus goes if the save takes the card out of view.
  let editedColumnIds: string[] = [];

  const isShown = (cardId: string): boolean =>
    shownCards.some((card) => card.id === cardId);

  function edit(cardId: string): void {
    const card = snapshot.cards.find((candidate) => candidate.id === cardId);
    if (card === undefined) return;
    detailsCardId = null;
    editedColumnIds = cardsIn(shownCards, card.status).map((item) => item.id);
    editedCard = { ...card };
  }

  // A dialog that opened from the details dialog has no control of the card
  // to give focus back to, and a saved edit may draw the card in another
  // column, so the view puts focus on the card after either one closes.
  function closeEdit(): void {
    const card = editedCard;
    editedCard = null;
    if (card === null) return;
    void focusCardOrNeighbour(card.id, card.status, editedColumnIds);
  }

  function cancelDelete(): void {
    const cardId = cardToDeleteId;
    cardToDeleteId = null;
    if (cardId === null) return;
    void focusCardOrNeighbour(cardId, null, []);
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

  function isInDialogOf(cardId: string): boolean {
    return [detailsCardId, editedCard?.id, cardToDeleteId].includes(cardId);
  }

  // Focus goes after the dialog that closed gave its own focus back.
  function focusLater(target: FocusAfterDelete, status: CardStatus): void {
    setTimeout(() => {
      const selector =
        target.kind === "card"
          ? `[${CARD_TITLE_ATTRIBUTE}="${CSS.escape(target.id)}"]`
          : `[data-add-column="${status}"] button`;
      document.querySelector<HTMLElement>(selector)?.focus();
    }, 0);
  }

  /** Focus on the card where it is drawn now; when the project choice hides
   * it, on its neighbour in the column it left, else that column's Add. */
  async function focusCardOrNeighbour(
    cardId: string,
    leftStatus: CardStatus | null,
    leftColumnIds: readonly string[],
  ): Promise<void> {
    await tick();
    if (isShown(cardId) || leftStatus === null) {
      focusLater({ kind: "card", id: cardId }, leftStatus ?? "todo");
      return;
    }
    focusLater(focusAfterDelete(leftColumnIds, cardId), leftStatus);
  }

  // The count of announcements that the page's region must still speak when
  // it mounts: an agent's delete of a card whose dialog was open is announced
  // while the dialog's own region leaves with it.
  let replayAfterCount = $state<number | null>(null);

  async function moveFocusAfter(removal: Removal): Promise<void> {
    const wasInDialog = isInDialogOf(removal.cardId);
    const wasFocused =
      focusedCardId() === removal.cardId ||
      deletingCardId === removal.cardId ||
      wasInDialog;
    if (!wasFocused) return;
    if (wasInDialog) replayAfterCount = snapshot.announcementCount;
    // Read before anything is announced: the announcement publishes a board
    // without the removed card.
    const card = snapshot.cards.find((item) => item.id === removal.cardId);
    const status = card?.status ?? "todo";
    const columnIds = cardsIn(shownCards, status).map((item) => item.id);
    const target = focusAfterDelete(columnIds, removal.cardId);
    // The form of the card is a copy, so it does not close by itself.
    if (editedCard?.id === removal.cardId) editedCard = null;
    // The dialogs close first, so the page's region is there to speak.
    await tick();
    replayAfterCount = null;
    if (!removal.isOwn && removal.changer.kind === "person") {
      controller.announceDeletedElsewhere(removal.title);
    }
    focusLater(target, status);
  }
  $effect(() =>
    controller.subscribeRemovals((removal) => void moveFocusAfter(removal)),
  );

  // The card that the person moved by key, menu or drop keeps focus: a move draws it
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

  // A pointer drop keeps focus on the card too (0027/FR-007). The controller
  // sends nothing for the card's own column and says so.
  function moveKeepingFocus(cardId: string, status: CardStatus): void {
    movedCardId = cardId;
    void controller.moveCard(cardId, status);
  }

  function shiftKeepingFocus(cardId: string, step: -1 | 1): void {
    movedCardId = cardId;
    void controller.shiftCard(cardId, step);
  }
</script>

<section aria-labelledby={HEADING_ID} class="flex flex-col gap-3">
  <div
    class="flex min-h-10 flex-wrap items-center justify-between gap-2 border-b border-hair"
  >
    <h1 id={HEADING_ID} tabindex="-1" class="text-ui font-bold text-fg">
      Tasks
    </h1>
    <div class="flex flex-wrap items-center gap-2">
      <ProjectSwitcher
        {projects}
        value={projectChoice}
        onchange={onprojectchoice}
      />
      <Button
        size="compact"
        onclick={() => (formStatus = DEFAULT_NEW_CARD_STATUS)}>New card</Button
      >
    </div>
  </div>

  {#if snapshot.alreadyThere !== null}
    <p class="text-ui text-fg">{snapshot.alreadyThere}</p>
  {/if}
  {#if snapshot.hiddenText !== null}
    <p class="text-ui text-fg">{snapshot.hiddenText}</p>
  {/if}

  {#if snapshot.phase === "loading"}
    <p role="status" class="text-ui text-mut">Loading the board.</p>
  {:else if snapshot.phase === "failed"}
    <FailureMessage
      lead="The board did not load."
      message={snapshot.failure ?? ""}
    />
    <div>
      <Button
        variant="secondary"
        size="compact"
        onclick={() => void controller.load()}
      >
        Try again
      </Button>
    </div>
  {:else if isBoardEmpty(snapshot.cards, snapshot.phase === "ready")}
    <p class="text-ui text-mut">
      The board has no cards yet. Use New card to add the first one.
    </p>
  {:else if hasNoCardsHere}
    <p class="text-ui text-mut">This project has no cards.</p>
  {/if}

  <!-- A focus change anywhere in the board ends or keeps the focus rule. -->
  <div
    role="presentation"
    onfocusin={trackFocus}
    class="grid grid-cols-1 gap-2 md:grid-cols-4"
  >
    {#each COLUMNS as column (column.status)}
      <BoardColumn
        {column}
        cards={cardsIn(shownCards, column.status)}
        isLoaded={snapshot.phase === "ready"}
        {projectNameOf}
        {assigneeNameOf}
        {assigneeLookOf}
        {assigneePicture}
        showProject={projectChoice === null}
        onopen={(cardId) => (detailsCardId = cardId)}
        onedit={edit}
        ondelete={(cardId) => (cardToDeleteId = cardId)}
        onmove={moveKeepingFocus}
        onshift={shiftKeepingFocus}
        onadd={() => (formStatus = column.status)}
        ondrop={moveKeepingFocus}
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
    baseline={replayAfterCount ?? undefined}
  />
{/snippet}
{#if formStatus === null && editedCard === null && detailsCard === null && cardToDelete === null}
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
    onclose={closeEdit}
  />
{/if}
{#if detailsCard !== null}
  <CardDetails
    {controller}
    card={detailsCard}
    description={isShown(detailsCard.id)
      ? placeText(shownCards, detailsCard)
      : columnLabel(detailsCard.status)}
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
    {announcer}
    text={{
      title: `Delete ${cardToDelete.title}?`,
      body: "The card leaves the board in every window. It cannot be undone.",
      confirmLabel: "Delete",
      isDestructive: true,
    }}
    onconfirm={() => void confirmDelete()}
    oncancel={cancelDelete}
  />
{/if}
