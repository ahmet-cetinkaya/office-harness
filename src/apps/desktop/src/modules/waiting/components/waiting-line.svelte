<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { tick } from "svelte";
  import Button from "$shared/ui/button.svelte";
  import {
    EDIT_TEXT,
    HIDE_WHOLE_TEXT,
    SHOW_WHOLE_TEXT,
    WITHDRAW_TEXT,
    describeEntry,
    type WaitingEntry,
  } from "../models/waiting-entry";
  import WaitingEdit from "./waiting-edit.svelte";

  interface Props {
    entry: WaitingEntry;
    /** The clock of the age; the list moves it every 30 seconds. */
    now: number;
    onwithdraw: (entry: WaitingEntry) => void;
    /** Sends the new text; resolves to null when it was saved, else the refusal. */
    onedit: (entry: WaitingEntry, text: string) => Promise<string | null>;
    onannounce: (text: string) => void;
  }

  let { entry, now, onwithdraw, onedit, onannounce }: Props = $props();

  let isExpanded = $state(false);
  // The entry as the field opened on it: a save names this version, so an
  // entry that changed meanwhile is refused (FR-005), not overwritten.
  let editedEntry = $state<WaitingEntry | null>(null);
  const isEditing = $derived(editedEntry !== null);
  let lineRoot = $state<HTMLDivElement | null>(null);

  const id = $props.id();
  const textId = `${id}-text`;
  const line = $derived(describeEntry(entry, now));

  // The field replaced the button, so focus returns to the control that
  // opened the field.
  async function closeEdit(): Promise<void> {
    editedEntry = null;
    await tick();
    lineRoot
      ?.querySelector<HTMLElement>('span[data-action="edit"] > button')
      ?.focus();
  }
</script>

<div
  bind:this={lineRoot}
  role="group"
  aria-label={line.ariaLabel}
  class="flex flex-col gap-1 px-3 py-1.5 text-ui text-fg"
>
  <div class="flex flex-wrap items-baseline gap-x-2">
    <span class="font-semibold">{line.place}.</span>
    <span class="font-medium">{line.kindLabel}</span>
    <span class="text-mut">from {line.senderText}</span>
    <span class="text-xs text-mut">{line.acceptedClock}, {line.age}</span>
  </div>
  {#if line.taskName !== null}
    <span class="text-mut">Task: {line.taskName}</span>
  {/if}
  {#if editedEntry !== null}
    {@const opened = editedEntry}
    <WaitingEdit
      {entry}
      onsave={(text) => onedit(opened, text)}
      oncancel={() => void closeEdit()}
      onsaved={() => void closeEdit()}
      {onannounce}
    />
  {:else}
    <p id={textId} class={["break-words", isExpanded && "whitespace-pre-wrap"]}>
      {isExpanded ? line.wholeText : line.lineText}
    </p>
  {/if}
  <p class="text-xs text-mut">{line.reasonText}</p>
  {#if !isEditing}
    <div class="flex flex-wrap gap-2">
      <span data-action="toggle" class="contents">
        <Button
          variant="secondary"
          size="compact"
          onclick={() => (isExpanded = !isExpanded)}
          describedby={textId}
        >
          {isExpanded ? HIDE_WHOLE_TEXT : SHOW_WHOLE_TEXT}
        </Button>
      </span>
      {#if !entry.beingTyped}
        <span data-action="withdraw" class="contents">
          <Button
            variant="secondary"
            size="compact"
            onclick={() => onwithdraw(entry)}
          >
            <span aria-hidden="true">{WITHDRAW_TEXT}</span>
            <span class="sr-only">{WITHDRAW_TEXT} place {line.place}</span>
          </Button>
        </span>
        {#if entry.editable}
          <span data-action="edit" class="contents">
            <Button
              variant="secondary"
              size="compact"
              onclick={() => (editedEntry = entry)}
            >
              <span aria-hidden="true">{EDIT_TEXT}</span>
              <span class="sr-only">{EDIT_TEXT} place {line.place}</span>
            </Button>
          </span>
        {/if}
      {/if}
    </div>
  {/if}
</div>
