<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import Button from "$shared/ui/button.svelte";
  import {
    changerText,
    columnLabel,
    moveTargets,
    neighbourStatus,
    shortChangerText,
    type Card,
    type CardStatus,
  } from "../models/board";
  import {
    CARD_ITEM_ATTRIBUTE,
    CARD_TITLE_ATTRIBUTE,
  } from "../models/card-focus";

  interface Props {
    card: Card;
    /** "Column, n of m", the description of the card for assistive tech. */
    description: string;
    /** The current names of the card's project and assignee, as text. */
    projectName: string | null;
    assigneeName: string | null;
    /** True under All projects, where the muted line names the project. */
    showProject: boolean;
    onopen: () => void;
    onedit: () => void;
    ondelete: () => void;
    onmove: (status: CardStatus) => void;
    /** Alt+Left (-1) and Alt+Right (1) on the focused card. */
    onshift: (step: -1 | 1) => void;
  }

  let {
    card,
    description,
    projectName,
    assigneeName,
    showProject,
    onopen,
    onedit,
    ondelete,
    onmove,
    onshift,
  }: Props = $props();

  const uid = $props.id();
  const menuId = `${uid}-actions`;
  const descriptionId = `${uid}-description`;
  const SHIFT_KEYS: Record<string, -1 | 1> = { ArrowLeft: -1, ArrowRight: 1 };

  let isMenuOpen = $state(false);
  let titleButton = $state<HTMLButtonElement | null>(null);
  let actionsButton = $state<HTMLButtonElement | null>(null);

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
    const step = SHIFT_KEYS[event.key];
    const isPlainAlt =
      event.altKey && !event.ctrlKey && !event.metaKey && !event.shiftKey;
    if (step === undefined || !isPlainAlt) return;
    // The web view would go back or forward in its history otherwise.
    event.preventDefault();
    onshift(step);
  }

  function startDrag(event: DragEvent): void {
    if (event.dataTransfer === null) return;
    event.dataTransfer.setData("text/plain", card.id);
    event.dataTransfer.effectAllowed = "move";
  }
</script>

<!-- The keydown is the Alt+Arrow shortcut of a focused control inside the card;
  every key move also has a button in the Actions list. -->
<li
  {...{ [CARD_ITEM_ATTRIBUTE]: card.id }}
  draggable="true"
  ondragstart={startDrag}
  onkeydown={handleKeydown}
  class="flex flex-col gap-1 rounded-[10px] border border-hair bg-card p-2"
>
  <div class="flex items-start gap-1">
    <button
      type="button"
      bind:this={titleButton}
      {...{ [CARD_TITLE_ATTRIBUTE]: card.id }}
      aria-describedby={descriptionId}
      onclick={open}
      dir="auto"
      class="min-h-6 min-w-0 flex-1 rounded-md text-left text-ui font-medium [overflow-wrap:break-word] text-fg hover:underline"
    >
      {card.title}
    </button>
    <button
      type="button"
      bind:this={actionsButton}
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
    <p dir="auto">{changerText(card.changer)}</p>
  </div>
  <p
    aria-hidden="true"
    dir="auto"
    class="flex flex-wrap items-center gap-x-1 text-xs text-mut"
  >
    {#if assigneeName !== null}
      <span class="font-medium text-fg">{assigneeName}</span>
      <span>&middot;</span>
    {/if}
    {#if showProject && projectName !== null}
      <span class="inline-flex h-[19px] items-center rounded-[10px] bg-s2 px-2"
        >{projectName}</span
      >
      <span>&middot;</span>
    {/if}
    <span>{shortChangerText(card.changer)}</span>
  </p>
  {#if isMenuOpen}
    <ul id={menuId} class="flex flex-col gap-1">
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
