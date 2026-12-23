<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import type { Snippet } from "svelte";
  import Button from "$shared/ui/button.svelte";
  import {
    changerText,
    columnLabel,
    countText,
    type AssigneeLook,
    initialsOf,
    moveTargets,
    neighbourStatus,
    shortChangerText,
    timeLook,
    type Card,
    type CardStatus,
  } from "../models/board";
  import { isOpeningClick, type Press } from "../models/card-click";
  import {
    CARD_ITEM_ATTRIBUTE,
    CARD_DRAG_TYPE,
    CARD_TITLE_ATTRIBUTE,
    focusStepOf,
    type FocusStep,
  } from "../models/card-focus";

  interface Props {
    card: Card;
    /** "Column, n of m", the description of the card for assistive tech. */
    description: string;
    /** The current names of the card's project and assignee, as text. */
    projectName: string | null;
    assigneeName: string | null;
    /** The picture of the assignee, or null to show its initials. */
    assigneeLook: AssigneeLook | null;
    /** Draws the picture of an assignee; the shell owns the art. */
    assigneePicture: Snippet<[AssigneeLook]>;
    /** True under All projects, where the muted line names the project. */
    showProject: boolean;
    onopen: () => void;
    onedit: () => void;
    ondelete: () => void;
    onmove: (status: CardStatus) => void;
    /** Alt+Left (-1) and Alt+Right (1) on the focused card. */
    onshift: (step: -1 | 1) => void;
    /** An arrow key, Home, or End on the focused card. */
    onfocusstep: (step: FocusStep) => void;
    /** True while the card page shows this card. */
    isOpen: boolean;
  }

  let {
    card,
    description,
    projectName,
    assigneeName,
    assigneeLook,
    assigneePicture,
    showProject,
    onopen,
    onedit,
    ondelete,
    onmove,
    onshift,
    onfocusstep,
    isOpen,
  }: Props = $props();

  const uid = $props.id();
  const menuId = `${uid}-actions`;
  const descriptionId = `${uid}-description`;
  const SHIFT_KEYS: Record<string, -1 | 1> = { ArrowLeft: -1, ArrowRight: 1 };
  /** Marks the Actions button and its list: a click there never opens. */
  const ACTIONS_ATTRIBUTE = "data-card-actions";
  /** `click.detail` of a click that a keyboard or a screen reader made. */
  const NO_POINTER_DETAIL = 0;

  let isMenuOpen = $state(false);
  let cardElement = $state<HTMLLIElement | null>(null);
  let titleButton = $state<HTMLButtonElement | null>(null);
  let actionsButton = $state<HTMLButtonElement | null>(null);
  // Not reactive: the press and the drag are read at the click, never drawn.
  let press: Press | null = null;
  let hasDragStarted = false;

  const hasMetaLine = $derived(
    assigneeName !== null ||
      (showProject && projectName !== null) ||
      card.commentCount > 0 ||
      card.attachmentCount > 0,
  );
  const changedTime = $derived(timeLook(card.changedAt, Date.now()));

  const previous = $derived(neighbourStatus(card.status, -1));
  const next = $derived(neighbourStatus(card.status, 1));
  const otherTargets = $derived(
    moveTargets(card).filter(
      (column) => column.status !== previous && column.status !== next,
    ),
  );

  function open(): void {
    isMenuOpen = false;
    // The details dialog gives focus back to the control that was focused
    // when it opened, so that control must be the card, not a menu item.
    titleButton?.focus();
    onopen();
  }

  function edit(): void {
    isMenuOpen = false;
    titleButton?.focus();
    onedit();
  }

  function remove(): void {
    isMenuOpen = false;
    titleButton?.focus();
    ondelete();
  }

  function moveTo(status: CardStatus): void {
    isMenuOpen = false;
    onmove(status);
  }

  function handleKeydown(event: KeyboardEvent): void {
    if (event.key === "Escape" && isMenuOpen) {
      event.stopPropagation();
      isMenuOpen = false;
      actionsButton?.focus();
      return;
    }
    if (event.key === "F2" && !event.altKey && !event.ctrlKey) {
      event.preventDefault();
      edit();
      return;
    }
    if (event.key === "Delete" && !isMenuOpen) {
      event.preventDefault();
      remove();
      return;
    }
    const focusStep = focusStepOf(event);
    if (focusStep !== null && !isMenuOpen) {
      // The page would scroll otherwise.
      event.preventDefault();
      onfocusstep(focusStep);
      return;
    }
    const step = SHIFT_KEYS[event.key];
    const isPlainAlt =
      event.altKey && !event.ctrlKey && !event.metaKey && !event.shiftKey;
    if (step === undefined || !isPlainAlt) return;
    // The web view would go back or forward in its history otherwise.
    event.preventDefault();
    onshift(step);
  }

  function hasSelectedTextInCard(): boolean {
    const selection = window.getSelection();
    if (selection === null || selection.isCollapsed) return false;
    return (
      cardElement?.contains(selection.anchorNode) === true ||
      cardElement?.contains(selection.focusNode) === true
    );
  }

  function recordPress(event: PointerEvent): void {
    press = { x: event.clientX, y: event.clientY, isOnCard: true };
    hasDragStarted = false;
  }

  function handleClick(event: MouseEvent): void {
    const target = event.target as Element;
    if (event.detail === NO_POINTER_DETAIL) {
      // Enter or Space on the title button, or a screen reader's activation.
      if (titleButton?.contains(target)) open();
      return;
    }
    if (press === null) return;
    const wasOpeningClick = isOpeningClick(
      press,
      {
        x: event.clientX,
        y: event.clientY,
        isOnCard: cardElement?.contains(target) === true,
        isInActions: target.closest(`[${ACTIONS_ATTRIBUTE}]`) !== null,
        hasDragStarted,
      },
      { hasTextInCard: hasSelectedTextInCard() },
    );
    press = null;
    if (wasOpeningClick) open();
  }

  function startDrag(event: DragEvent): void {
    hasDragStarted = true;
    if (event.dataTransfer === null) return;
    event.dataTransfer.setData("text/plain", card.id);
    event.dataTransfer.setData(CARD_DRAG_TYPE, card.id);
    event.dataTransfer.effectAllowed = "move";
  }
</script>

<!-- The keydown is for the keys of a focused control inside the card;
  every key move also has a button in the Actions list. The pointer handlers
  make the whole card a click target; the title button stays the one keyboard
  stop, and Enter on it comes through the click handler. -->
<li
  bind:this={cardElement}
  {...{ [CARD_ITEM_ATTRIBUTE]: card.id }}
  draggable="true"
  ondragstart={startDrag}
  onpointerdown={recordPress}
  onclick={handleClick}
  onkeydown={handleKeydown}
  class="flex cursor-pointer flex-col gap-1 rounded-[10px] border bg-card p-2 hover:bg-s2 focus-within:outline-2 focus-within:outline-offset-2 focus-within:outline-foc {isOpen
    ? 'border-pri shadow-[inset_0_0_0_2px_var(--pri)]'
    : 'border-line hover:border-fg'}"
>
  <div class="flex items-start gap-1">
    <button
      type="button"
      bind:this={titleButton}
      {...{ [CARD_TITLE_ATTRIBUTE]: card.id }}
      aria-current={isOpen ? "true" : undefined}
      aria-describedby={descriptionId}
      dir="auto"
      class="min-h-6 min-w-0 flex-1 rounded-md text-left text-ui font-medium [overflow-wrap:break-word] text-fg hover:underline"
    >
      {card.title}
    </button>
    <button
      type="button"
      bind:this={actionsButton}
      {...{ [ACTIONS_ATTRIBUTE]: "" }}
      aria-expanded={isMenuOpen}
      aria-controls={menuId}
      onclick={() => (isMenuOpen = !isMenuOpen)}
      class="inline-flex min-h-6 min-w-6 items-center justify-center rounded-md text-mut hover:bg-s2 hover:text-fg"
    >
      <svg
        aria-hidden="true"
        viewBox="0 0 16 16"
        class="size-4"
        fill="currentColor"
      >
        <circle cx="3" cy="8" r="1.5" />
        <circle cx="8" cy="8" r="1.5" />
        <circle cx="13" cy="8" r="1.5" />
      </svg>
      <span class="sr-only">Actions for {card.title}</span>
    </button>
  </div>
  <!-- The words of the card for assistive tech; the line below shows them short. -->
  <div id={descriptionId} class="sr-only">
    <p>{description}</p>
    {#if projectName !== null}<p dir="auto">Project: {projectName}</p>{/if}
    {#if assigneeName !== null}<p dir="auto">
        Assigned to: {assigneeName}
      </p>{/if}
    {#if card.excerpt}<p dir="auto">{card.excerpt}</p>{/if}
    {#if card.commentCount > 0}<p>
        {countText(card.commentCount, "comment")}
      </p>{/if}
    {#if card.attachmentCount > 0}<p>
        {countText(card.attachmentCount, "attachment")}
      </p>{/if}
    <p dir="auto">
      {changerText(card.changer)}{changedTime === null
        ? ""
        : `, ${changedTime.full}`}
    </p>
  </div>
  {#if card.excerpt}
    <p
      data-part="excerpt"
      aria-hidden="true"
      dir="auto"
      class="line-clamp-2 text-xs [overflow-wrap:anywhere] text-mut"
    >
      {card.excerpt}
    </p>
  {/if}
  {#if hasMetaLine}
    <div
      data-part="meta"
      aria-hidden="true"
      dir="auto"
      class="flex min-w-0 flex-wrap items-center gap-x-2 gap-y-1 text-xs text-mut"
    >
      {#if assigneeName !== null}
        <span
          data-part="assignee"
          class="inline-flex max-w-full min-w-0 items-center gap-1 font-medium text-fg"
        >
          {#if assigneeLook !== null}
            <span class="block w-[18px] shrink-0"
              >{@render assigneePicture(assigneeLook)}</span
            >
          {:else}
            <span
              class="inline-grid size-[18px] shrink-0 place-items-center rounded-full bg-pri text-[9px] font-bold text-pri-ink"
              >{initialsOf(assigneeName)}</span
            >
          {/if}
          <span class="min-w-0 [overflow-wrap:anywhere]">{assigneeName}</span>
        </span>
      {/if}
      {#if showProject && projectName !== null}
        <span
          data-part="project"
          title={projectName}
          class="block h-[19px] max-w-full min-w-0 truncate rounded-[10px] border border-line bg-s1 px-2 leading-[17px] text-fg"
          >{projectName}</span
        >
      {/if}
      {#if card.commentCount > 0}
        <span
          data-part="count"
          class="inline-flex max-w-full min-w-0 items-center gap-1 [overflow-wrap:anywhere]"
        >
          <svg viewBox="0 0 16 16" class="size-3.5" fill="currentColor"
            ><path d="M2 2h12v9H8l-3 3v-3H2z" /></svg
          >{countText(card.commentCount, "comment")}
        </span>
      {/if}
      {#if card.attachmentCount > 0}
        <span
          data-part="count"
          class="inline-flex max-w-full min-w-0 items-center gap-1 [overflow-wrap:anywhere]"
        >
          <svg viewBox="0 0 16 16" class="size-3.5" fill="currentColor"
            ><path d="M4 1h6l3 3v11H4z" /></svg
          >{countText(card.attachmentCount, "attachment")}
        </span>
      {/if}
    </div>
  {/if}
  <p
    data-part="changed"
    aria-hidden="true"
    dir="auto"
    class="min-w-0 text-xs [overflow-wrap:anywhere] text-mut"
  >
    {shortChangerText(card.changer)}{#if changedTime !== null}<span
        >,
        <time datetime={changedTime.iso} title={changedTime.full}
          >{changedTime.relative}</time
        ></span
      >{/if}
  </p>
  {#if isMenuOpen}
    <ul
      id={menuId}
      {...{ [ACTIONS_ATTRIBUTE]: "" }}
      class="flex flex-col gap-1"
    >
      <li>
        <Button variant="secondary" size="compact" onclick={open}>Open</Button>
      </li>
      <li>
        <Button variant="secondary" size="compact" onclick={edit}>Edit</Button>
      </li>
      {#if previous !== null}
        <li>
          <Button
            variant="secondary"
            size="compact"
            onclick={() => moveTo(previous)}
          >
            Move to previous column ({columnLabel(previous)})
          </Button>
        </li>
      {/if}
      {#if next !== null}
        <li>
          <Button
            variant="secondary"
            size="compact"
            onclick={() => moveTo(next)}
          >
            Move to next column ({columnLabel(next)})
          </Button>
        </li>
      {/if}
      {#each otherTargets as column (column.status)}
        <li>
          <Button
            variant="secondary"
            size="compact"
            onclick={() => moveTo(column.status)}
          >
            Move to {column.label}
          </Button>
        </li>
      {/each}
      <li>
        <Button variant="danger" size="compact" onclick={remove}>Delete</Button>
      </li>
    </ul>
  {/if}
</li>
