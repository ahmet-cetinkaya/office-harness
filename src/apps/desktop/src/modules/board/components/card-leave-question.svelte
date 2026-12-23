<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import Button from "$shared/ui/button.svelte";
  import Dialog from "$shared/ui/dialog.svelte";
  import DialogFooter from "$shared/ui/dialog-footer.svelte";
  import {
    closeAppWindow,
    confirmCloseQuestion,
    onCloseRequested,
    setUnsavedText,
  } from "../../../core/api";
  import { holdWindowForText } from "../services/app-window-close";
  import type { BoardController } from "../state/board-controller";
  import {
    type CardPageSnapshot,
    type CardPageStore,
    type UnsavedPart,
  } from "../state/card-page-state";

  interface Props {
    store: CardPageStore;
    controller: BoardController;
    /** Shows the Tasks view, where the card page is. */
    onkeep: () => void;
  }

  let { store, controller, onkeep }: Props = $props();

  const PART_TEXT: Record<UnsavedPart, string> = {
    title: "the title",
    description: "the description",
    comment: "a comment",
  };

  // svelte-ignore state_referenced_locally
  let page = $state.raw<CardPageSnapshot>(store.snapshot);
  $effect(() => store.subscribe((next) => (page = next)));
  // svelte-ignore state_referenced_locally
  let board = $state.raw(controller.snapshot);
  $effect(() => controller.subscribe((next) => (board = next)));

  // This component lives as long as the app, so the window is held from every
  // view and without a connection.
  $effect(() =>
    holdWindowForText(store, {
      setUnsavedText,
      confirmCloseQuestion,
      close: closeAppWindow,
      onCloseRequested,
    }),
  );

  let keepButton = $state<HTMLButtonElement | null>(null);

  function keepWriting(): void {
    store.keepWriting();
    onkeep();
  }

  const title = $derived(
    board.cards.find((card) => card.id === page.open?.cardId)?.title ??
      page.open?.title ??
      "",
  );
  const unsavedText = $derived(
    (page.question?.parts ?? []).map((part) => PART_TEXT[part]).join(" and "),
  );
</script>

{#if page.question !== null}
  <Dialog
    title={`Unsaved text in ${title}`}
    onclose={keepWriting}
    initialFocus={keepButton}
  >
    <p class="text-ui text-fg">Not saved: {unsavedText}.</p>
    <DialogFooter>
      {#if page.question.canSaveAndGo && page.question.isClose}
        <Button onclick={() => void store.saveAndGo()}>Save and close</Button>
      {/if}
      <Button
        bind:element={keepButton}
        variant="secondary"
        onclick={keepWriting}>Keep writing</Button
      >
      <Button variant="danger" onclick={store.discardAndGo}>Discard</Button>
    </DialogFooter>
  </Dialog>
{/if}
