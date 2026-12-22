<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { tick, untrack } from "svelte";
  import Button from "$shared/ui/button.svelte";
  import FailureMessage from "$shared/ui/failure-message.svelte";
  import TextField from "$shared/ui/text-field.svelte";
  import { ConfirmDialog } from "../../agent";
  import {
    firstLineOf,
    referenceSummary,
    removeAllQuestion,
    trayCountText,
    type MoveStep,
  } from "../models/tray";
  import { STALE_MARK_TEXT } from "../models/stale";
  import type { TrayStore } from "../state/trays.svelte";

  interface Props {
    /** Names the list, so the bar's Show and Hide can control it. */
    id: string;
    agentId: string;
    agentName: string;
    trays: TrayStore;
    /** Says a text for the window's live region to speak. */
    onannounce: (text: string) => void;
  }

  const MOVE_KEYS: Record<string, MoveStep> = { ArrowUp: -1, ArrowDown: 1 };
  const ITEM_SELECTOR = "[data-reference-id]";
  const AGENT_HEADING_SELECTOR = "#agent-heading";
  const ACTION_CLASS =
    "min-h-6 rounded-md border border-line px-2 text-xs text-fg hover:bg-s2";

  let { id, agentId, agentName, trays, onannounce }: Props = $props();

  const references = $derived(trays.trayOf(agentId));
  // A reference that a waiting message holds stays until its outcome.
  const removableCount = $derived(
    references.filter(
      ({ id: referenceId }) => !trays.isLocked(agentId, referenceId),
    ).length,
  );
  let list = $state<HTMLElement | null>(null);
  let isConfirmingRemoveAll = $state(false);
  /** The reference whose note is being edited, with the text in the field. */
  let editing = $state<{ id: string; note: string } | null>(null);
  let noteRefusal = $state<string | null>(null);

  // The list checks its references only while it is mounted, that is, shown.
  $effect(() => {
    const currentAgentId = agentId;
    return untrack(() => trays.watchStale(currentAgentId));
  });

  const noteErrorId = $derived(`${id}-note-error`);

  function itemOf(referenceId: string): HTMLElement | null {
    return (
      list?.querySelector<HTMLElement>(
        `[data-reference-id="${CSS.escape(referenceId)}"]`,
      ) ?? null
    );
  }

  async function move(referenceId: string, step: MoveStep): Promise<void> {
    trays.move(agentId, referenceId, step);
    await tick();
    itemOf(referenceId)?.focus();
  }

  // The removed row is gone, so focus goes to the row that took its place, to
  // the one before it, or to the agent heading when the tray is empty.
  async function remove(referenceId: string, index: number): Promise<void> {
    trays.remove(agentId, referenceId);
    await tick();
    const items = list?.querySelectorAll<HTMLElement>(ITEM_SELECTOR);
    const next = items?.[Math.min(index, (items?.length ?? 0) - 1)];
    (
      next ?? document.querySelector<HTMLElement>(AGENT_HEADING_SELECTOR)
    )?.focus();
  }

  function onItemKeydown(event: KeyboardEvent, referenceId: string): void {
    const step = MOVE_KEYS[event.key];
    if (!event.altKey || step === undefined) return;
    event.preventDefault();
    void move(referenceId, step);
  }

  // The pressed button goes, so the focus moves on to the field that opens.
  async function startEditing(
    referenceId: string,
    note: string,
  ): Promise<void> {
    editing = { id: referenceId, note };
    noteRefusal = null;
    await tick();
    itemOf(referenceId)?.querySelector("input")?.focus();
  }

  async function stopEditing(referenceId: string): Promise<void> {
    editing = null;
    noteRefusal = null;
    await tick();
    itemOf(referenceId)?.focus();
  }

  function saveNote(): void {
    if (editing === null) return;
    noteRefusal = trays.setNote(agentId, editing.id, editing.note);
    if (noteRefusal === null) void stopEditing(editing.id);
  }

  function onNoteKeydown(event: KeyboardEvent): void {
    if (event.key === "Enter") {
      event.preventDefault();
      saveNote();
    } else if (event.key === "Escape" && editing !== null) {
      event.stopPropagation();
      void stopEditing(editing.id);
    }
  }

  function removeAll(): void {
    const count = removableCount;
    trays.removeAll(agentId);
    isConfirmingRemoveAll = false;
    onannounce(`${trayCountText(count)} removed from the tray of ${agentName}`);
    document.querySelector<HTMLElement>(AGENT_HEADING_SELECTOR)?.focus();
  }
</script>

<div {id} class="border-b border-hair px-3 py-2">
  <ul
    bind:this={list}
    aria-label={`References of ${agentName}`}
    class="flex flex-col gap-2"
  >
    {#each references as reference, index (reference.id)}
      {@const summary = referenceSummary(reference)}
      {@const firstLine = firstLineOf(reference)}
      <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
      <!-- The keys come from the buttons and the field inside; the row only takes the focus back after a move. -->
      <li
        data-reference-id={reference.id}
        tabindex="-1"
        onkeydown={(event) => onItemKeydown(event, reference.id)}
        class="flex flex-col gap-1 rounded-md border border-hair p-2 text-ui"
      >
        <p class="font-mono font-medium break-all text-fg">{summary}</p>
        {#if trays.isStale(agentId, reference.id)}
          <p class="font-medium text-fg">{STALE_MARK_TEXT}</p>
        {/if}
        {#if firstLine !== null}
          <p class="truncate font-mono text-mut">{firstLine}</p>
        {/if}
        {#if editing?.id === reference.id}
          <TextField
            label="Note"
            bind:value={editing.note}
            errorId={noteRefusal === null ? undefined : noteErrorId}
            onkeydown={onNoteKeydown}
          />
          {#if noteRefusal !== null}
            <FailureMessage
              id={noteErrorId}
              lead="The note was not saved."
              message={noteRefusal}
              isReportable={false}
            />
          {/if}
          <div class="flex gap-2">
            <Button size="compact" onclick={saveNote}>Save note</Button>
            <Button
              size="compact"
              variant="secondary"
              onclick={() => void stopEditing(reference.id)}
            >
              Cancel
            </Button>
          </div>
        {:else}
          {#if reference.note !== ""}
            <p class="break-words text-fg">Note: {reference.note}</p>
          {/if}
          {#if trays.isLocked(agentId, reference.id)}
            <p class="text-mut">Waiting to be sent</p>
          {:else}
            <div class="flex flex-wrap gap-2">
              <button
                type="button"
                aria-label={`Edit note, ${summary}`}
                onclick={() => void startEditing(reference.id, reference.note)}
                class={ACTION_CLASS}
              >
                Edit note
              </button>
              <button
                type="button"
                aria-label={`Move up, ${summary}`}
                onclick={() => void move(reference.id, -1)}
                class={ACTION_CLASS}
              >
                Move up
              </button>
              <button
                type="button"
                aria-label={`Move down, ${summary}`}
                onclick={() => void move(reference.id, 1)}
                class={ACTION_CLASS}
              >
                Move down
              </button>
              <button
                type="button"
                aria-label={`Remove, ${summary}`}
                onclick={() => void remove(reference.id, index)}
                class={ACTION_CLASS}
              >
                Remove
              </button>
            </div>
          {/if}
        {/if}
      </li>
    {/each}
  </ul>
  {#if removableCount > 0}
    <div class="mt-2">
      <Button
        size="compact"
        variant="outline-danger"
        onclick={() => (isConfirmingRemoveAll = true)}
      >
        Remove all
      </Button>
    </div>
  {/if}
</div>

{#if isConfirmingRemoveAll}
  <ConfirmDialog
    text={removeAllQuestion(removableCount, agentName)}
    onconfirm={removeAll}
    oncancel={() => (isConfirmingRemoveAll = false)}
  />
{/if}
