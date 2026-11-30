<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import Button from "$shared/ui/button.svelte";
  import {
    changerText,
    columnLabel,
    moveTargets,
    neighbourStatus,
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

  // The shared Button has no expanded state; the disclosure sets it here so
  // that no shared element changes.
  $effect(() => {
    actionsButton?.setAttribute("aria-expanded", String(isMenuOpen));
    actionsButton?.setAttribute("aria-controls", menuId);
  });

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
  class="flex flex-col gap-2 rounded-md border border-neutral-400 bg-white p-3"
>
  <button
    type="button"
    bind:this={titleButton}
    {...{ [CARD_TITLE_ATTRIBUTE]: card.id }}
    aria-describedby={descriptionId}
    onclick={open}
    dir="auto"
    class="min-h-11 rounded-md text-left text-sm font-medium [overflow-wrap:anywhere] text-neutral-900 hover:underline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-blue-700"
  >
    {card.title}
  </button>
  <div id={descriptionId} class="flex flex-col gap-1 text-sm text-neutral-700">
    <p>{description}</p>
    {#if projectName !== null}<p dir="auto">Project: {projectName}</p>{/if}
    {#if assigneeName !== null}<p dir="auto">
        Assigned to: {assigneeName}
      </p>{/if}
    <p dir="auto">{changerText(card.changer)}</p>
  </div>
  <div>
    <Button
      variant="secondary"
      bind:element={actionsButton}
      onclick={() => (isMenuOpen = !isMenuOpen)}
    >
      Actions<span class="sr-only"> for {card.title}</span>
    </Button>
  </div>
  {#if isMenuOpen}
    <ul id={menuId} class="flex flex-col gap-2">
      <li><Button variant="secondary" onclick={open}>Open</Button></li>
      <li><Button variant="secondary" onclick={edit}>Edit</Button></li>
      {#if previous !== null}
        <li>
          <Button variant="secondary" onclick={() => moveTo(previous)}>
            Move to previous column ({columnLabel(previous)})
          </Button>
        </li>
      {/if}
      {#if next !== null}
        <li>
          <Button variant="secondary" onclick={() => moveTo(next)}>
            Move to next column ({columnLabel(next)})
          </Button>
        </li>
      {/if}
      {#each otherTargets as column (column.status)}
        <li>
          <Button variant="secondary" onclick={() => moveTo(column.status)}>
            Move to {column.label}
          </Button>
        </li>
      {/each}
      <li><Button variant="danger" onclick={remove}>Delete</Button></li>
    </ul>
  {/if}
</li>
