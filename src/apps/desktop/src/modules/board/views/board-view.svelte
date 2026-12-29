<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { tick, type Snippet } from "svelte";
  import Button from "$shared/ui/button.svelte";
  import FailureMessage from "$shared/ui/failure-message.svelte";
  import ProjectSwitcher from "$shared/ui/project-switcher.svelte";
  import ViewHeader from "$shared/ui/view-header.svelte";
  import { ConfirmDialog } from "../../agent";
  import BoardAnnouncer from "../components/board-announcer.svelte";
  import BoardColumn from "../components/board-column.svelte";
  import BoardColumns from "../components/board-columns.svelte";
  import CardPage from "../components/card-page.svelte";
  import CardForm from "../components/card-form.svelte";
  import {
    COLUMNS,
    cardsIn,
    deleteBodyText,
    isBoardEmpty,
    visibleCards,
    type AssigneeLook,
    type Card,
    type CardStatus,
  } from "../models/board";
  import {
    CARD_ITEM_ATTRIBUTE,
    CARD_TITLE_ATTRIBUTE,
    cardAfterStep,
    cardToRefocus,
    focusAfterDelete,
    movedCardAfterFocus,
    type FocusAfterDelete,
    type FocusStep,
  } from "../models/card-focus";
  import {
    INITIAL_BOARD,
    type BoardController,
    type Removal,
  } from "../state/board-controller";
  import type { CardPageStore, OpenCard } from "../state/card-page-state";

  interface Named {
    id: string;
    name: string;
  }

  interface Props {
    controller: BoardController;
    /** The open card and its typed text, which outlive this view. */
    page: CardPageStore;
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
    /** Why the window changed the choice for the person, or null (0115/FR-007). */
    choiceChangeText: string | null;
    /** Hands the open card page to the window, which gives it its region. */
    oncardpage: (page: Snippet | null) => void;
  }

  let {
    controller,
    page: pageStore,
    projects,
    agents,
    archivedAgents,
    assigneePicture,
    projectChoice,
    onprojectchoice,
    choiceChangeText,
    oncardpage,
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
  // closed.
  let formStatus = $state<CardStatus | null>(null);
  // svelte-ignore state_referenced_locally
  let openPage = $state.raw<OpenCard | null>(pageStore.snapshot.open);
  $effect(() => pageStore.subscribe((next) => (openPage = next.open)));
  let cardPagePart = $state<CardPage | null>(null);
  let cardToDeleteId = $state<string | null>(null);
  const isCardPageOpen = $derived(openPage !== null);
  $effect(() => {
    if (!isCardPageOpen) return;
    oncardpage(cardPage);
    return () => oncardpage(null);
  });
  // The board scrolls only as far as the newly shown card needs; a change of
  // that card does not scroll it (0104/FR-004, FR-012).
  const openCardId = $derived(openPage?.cardId ?? null);
  $effect(() => {
    const cardId = openCardId;
    if (cardId === null) return;
    // After the panel took its place and the board got narrower.
    const frame = requestAnimationFrame(() => {
      document
        .querySelector(`[${CARD_ITEM_ATTRIBUTE}="${CSS.escape(cardId)}"]`)
        ?.scrollIntoView({ block: "nearest", inline: "nearest" });
    });
    return () => cancelAnimationFrame(frame);
  });
  // Null once the card left the board: the page then shows the deleted state.
  const pageCard = $derived(
    openPage === null
      ? null
      : (snapshot.cards.find((card) => card.id === openPage?.cardId) ?? null),
  );
  const cardToDelete = $derived(
    snapshot.cards.find((card) => card.id === cardToDeleteId) ?? null,
  );

  const isShown = (cardId: string): boolean =>
    shownCards.some((card) => card.id === cardId);

  function openCardOf(card: Card, startsInEdit: boolean): OpenCard {
    return {
      cardId: card.id,
      title: card.title,
      startsInEdit,
      status: card.status,
      columnIds: cardsIn(shownCards, card.status).map((item) => item.id),
    };
  }

  // Showing another card is a way out of the open one (0104/FR-010).
  function openCardPage(cardId: string, startsInEdit: boolean): void {
    const card = snapshot.cards.find((candidate) => candidate.id === cardId);
    if (card === undefined) return;
    if (openPage === null) {
      return pageStore.open(openCardOf(card, startsInEdit));
    }
    if (openPage.cardId === cardId) {
      if (startsInEdit) cardPagePart?.startEdit();
      else cardPagePart?.focusTitle();
      return;
    }
    void pageStore.leave(() => pageStore.open(openCardOf(card, startsInEdit)));
  }

  // A saved edit may draw the card in another column, and a card that was
  // deleted while the page was open has no control to give focus back to, so
  // the view puts focus on the card or its neighbour after the page closes.
  function closeCardPage(): void {
    const page = openPage;
    if (page === null) return;
    void pageStore.leave(() => {
      pageStore.open(null);
      void focusCardOrNeighbour(page.cardId, page.status, page.columnIds);
    }, true);
  }

  const placeText = $derived.by(() => {
    if (pageCard === null) return "";
    const column = cardsIn(shownCards, pageCard.status);
    const place = column.findIndex((card) => card.id === pageCard.id) + 1;
    const label = COLUMNS.find((item) => item.status === pageCard.status);
    const name = label?.label ?? "";
    // The project choice can hide the open card from its column.
    return place === 0 ? name : `${place} of ${column.length} in ${name}`;
  });

  function cancelDelete(): void {
    const cardId = cardToDeleteId;
    cardToDeleteId = null;
    if (cardId === null) return;
    // A delete from the card page leaves the page as it was (0029/FR-004).
    if (openPage?.cardId === cardId) return focusPageIfLost();
    void focusCardOrNeighbour(cardId, null, []);
  }

  // The menu that asked for the delete is gone, so focus may have no place.
  function focusPageIfLost(): void {
    setTimeout(() => {
      if (document.activeElement === document.body) cardPagePart?.focusTitle();
    }, 0);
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

  function announceIfDeletedElsewhere(removal: Removal): void {
    if (removal.isOwn || removal.changer.kind !== "person") return;
    controller.announceDeletedElsewhere(removal.title);
  }

  async function moveFocusAfter(removal: Removal): Promise<void> {
    // The open page keeps its own region and shows the deleted state, so it
    // stays; focus moves when the person closes it. A delete of this window
    // closes the page.
    if (openPage?.cardId === removal.cardId && removal.isOwn) {
      pageStore.open(null);
    } else if (openPage?.cardId === removal.cardId) {
      announceIfDeletedElsewhere(removal);
      return;
    }
    const wasInDialog = removal.cardId === cardToDeleteId;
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
    // The dialogs close first, so the page's region is there to speak.
    await tick();
    replayAfterCount = null;
    announceIfDeletedElsewhere(removal);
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
    if (target !== null) focusCard(target);
  }

  function focusCard(cardId: string): void {
    document
      .querySelector<HTMLElement>(
        `[${CARD_TITLE_ATTRIBUTE}="${CSS.escape(cardId)}"]`,
      )
      ?.focus();
  }

  function stepFocus(cardId: string, step: FocusStep): void {
    const columns = COLUMNS.map((column) =>
      cardsIn(shownCards, column.status).map((card) => card.id),
    );
    const target = cardAfterStep(columns, cardId, step);
    if (target !== null) focusCard(target);
  }

  // The next or the previous card of the column where the card of the page is
  // now; at an end of the column the page stays (0090/FR-016).
  function cardBesidePage(step: "up" | "down"): string | null {
    if (pageCard === null) return null;
    const column = cardsIn(shownCards, pageCard.status).map((card) => card.id);
    return cardAfterStep([column], pageCard.id, step);
  }

  function stepCardPage(step: "up" | "down"): void {
    const target = cardBesidePage(step);
    if (target !== null) openCardPage(target, false);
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

<section aria-labelledby={HEADING_ID} class="flex min-h-0 flex-1 flex-col">
  <ViewHeader headingId={HEADING_ID} title="Tasks">
    {#snippet actions()}
      <ProjectSwitcher
        {projects}
        value={projectChoice}
        onchange={onprojectchoice}
      />
      <Button
        size="compact"
        onclick={() => (formStatus = DEFAULT_NEW_CARD_STATUS)}>New card</Button
      >
    {/snippet}
  </ViewHeader>
  <!-- The columns share the whole width of the region, however wide it is. -->
  <div class="flex min-h-0 flex-1 flex-col gap-3 p-3">
    {#if choiceChangeText !== null}
      <p data-choice-change class="text-ui text-fg">{choiceChangeText}</p>
    {/if}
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
    <BoardColumns onfocusin={trackFocus}>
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
          onopen={(cardId) => openCardPage(cardId, false)}
          onedit={(cardId) => openCardPage(cardId, true)}
          ondelete={(cardId) => (cardToDeleteId = cardId)}
          onmove={moveKeepingFocus}
          onshift={shiftKeepingFocus}
          onfocusstep={stepFocus}
          onadd={() => (formStatus = column.status)}
          openCardId={openPage?.cardId ?? null}
          ondrop={moveKeepingFocus}
        />
      {/each}
    </BoardColumns>
  </div>
</section>

{#snippet cardPage()}
  {#if openPage !== null}
    {@const page = openPage}
    {#if formStatus === null && cardToDelete === null}
      {@render announcer()}
    {/if}
    <!-- Another card is another page, with its own reads and its own text. -->
    {#key page.cardId}
      <CardPage
        bind:this={cardPagePart}
        {controller}
        store={pageStore}
        cardId={page.cardId}
        card={pageCard}
        place={placeText}
        {projects}
        {agents}
        {archivedAgents}
        projectName={pageCard === null ? null : projectNameOf(pageCard)}
        assigneeName={pageCard === null ? null : assigneeNameOf(pageCard)}
        ondelete={() => (cardToDeleteId = page.cardId)}
        canStep={(step) => cardBesidePage(step) !== null}
        onstep={stepCardPage}
        onclose={closeCardPage}
      />
    {/key}
  {/if}
{/snippet}

<!-- A modal dialog hides the page behind it from a screen reader, so the one
  region is mounted in the open dialog, or here when no dialog is open. -->
{#snippet announcer()}
  <BoardAnnouncer
    announcement={snapshot.announcement}
    count={snapshot.announcementCount}
    baseline={replayAfterCount ?? undefined}
  />
{/snippet}
{#if formStatus === null && openPage === null && cardToDelete === null}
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
    onclose={() => (formStatus = null)}
  />
{/if}
{#if cardToDelete !== null}
  <ConfirmDialog
    {announcer}
    text={{
      title: `Delete ${cardToDelete.title}?`,
      body:
        openPage?.cardId === cardToDelete.id &&
        pageStore.unsavedParts().length > 0
          ? `${deleteBodyText(cardToDelete)} The text that you have not saved goes too.`
          : deleteBodyText(cardToDelete),
      confirmLabel: "Delete",
      isDestructive: true,
    }}
    onconfirm={() => void confirmDelete()}
    oncancel={cancelDelete}
  />
{/if}
