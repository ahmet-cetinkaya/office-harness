<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import type { Snippet } from "svelte";
  import Button from "$shared/ui/button.svelte";
  import Dialog from "$shared/ui/dialog.svelte";
  import FailureMessage from "$shared/ui/failure-message.svelte";
  import { changerText, type Card } from "../models/board";
  import type {
    BoardController,
    DetailsOutcome,
  } from "../state/board-controller";

  interface Props {
    controller: BoardController;
    card: Card;
    /** "Column, n of m". */
    description: string;
    projectName: string | null;
    assigneeName: string | null;
    /** The board's live region, which this dialog holds while it is open. */
    announcer: Snippet;
    onedit: () => void;
    ondelete: () => void;
    onclose: () => void;
  }

  let {
    controller,
    card,
    description,
    projectName,
    assigneeName,
    announcer,
    onedit,
    ondelete,
    onclose,
  }: Props = $props();

  // The note is read when the dialog opens, not kept in the list (0027 D6).
  let outcome = $state<DetailsOutcome | null>(null);
  // svelte-ignore state_referenced_locally
  const cardId = card.id;
  $effect(() => {
    void controller.loadDetails(cardId).then((read) => (outcome = read));
  });
</script>

<Dialog title={card.title} {onclose}>
  {@render announcer()}
  <p class="text-sm text-neutral-700">{description}</p>
  {#if projectName !== null}
    <p class="text-sm text-neutral-700">Project: {projectName}</p>
  {/if}
  {#if assigneeName !== null}
    <p class="text-sm text-neutral-700">Assigned to: {assigneeName}</p>
  {/if}
  <p class="text-sm text-neutral-700">{changerText(card.changer)}</p>
  {#if outcome === null}
    <p role="status" class="text-neutral-700">Loading the note.</p>
  {:else if "failure" in outcome}
    <FailureMessage lead="The note did not load." message={outcome.failure} />
  {:else if outcome.card.note === ""}
    <p class="text-sm text-neutral-700">This card has no note.</p>
  {:else}
    <p
      dir="auto"
      class="text-sm [overflow-wrap:anywhere] whitespace-pre-wrap text-neutral-900"
    >
      {outcome.card.note}
    </p>
  {/if}
  <div class="flex flex-wrap gap-3">
    <Button onclick={onedit}>Edit</Button>
    <Button variant="danger" onclick={ondelete}>Delete</Button>
    <Button variant="secondary" onclick={onclose}>Close</Button>
  </div>
</Dialog>
