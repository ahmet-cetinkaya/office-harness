<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { onMount, tick, untrack } from "svelte";
  import Button from "$shared/ui/button.svelte";
  import FailureMessage from "$shared/ui/failure-message.svelte";
  import TextField from "$shared/ui/text-field.svelte";
  import {
    CANCEL_TEXT,
    DIRECTION_ENTERED_TEXT,
    EDIT_HINT,
    EDIT_HINT_ESCAPED,
    LINE_BREAK_TEXT,
    SAVE_TEXT,
    convertInput,
    editLabel,
    hasLineBreak,
    insertPasted,
    openField,
    save as textOfField,
    type FieldMode,
    type WaitingEntry,
  } from "../models/waiting-entry";

  interface Props {
    entry: WaitingEntry;
    /**
     * Sends the new text for the entry as the field opened on it; resolves
     * to null when it was saved, else the refusal.
     */
    onsave: (opened: WaitingEntry, text: string) => Promise<string | null>;
    oncancel: () => void;
    /** Closes the field after a save. */
    onsaved: () => void;
    /** Speaks a text through the list's announcer. */
    onannounce: (text: string) => void;
  }

  let { entry, onsave, oncancel, onsaved, onannounce }: Props = $props();

  const PASTE_INPUT_TYPE = "insertFromPaste";
  const DROP_INPUT_TYPE = "insertFromDrop";
  const PLAIN_TEXT = "text/plain";

  // The field opens on the entry as it is now; later list changes must not
  // rewrite what the person typed. A save names this version, so an entry
  // that changed meanwhile is refused (FR-005), not overwritten.
  let openedEntry = $state(untrack(() => entry));
  const opened = untrack(() => openField(entry.text));
  let field = $state(opened.field);
  let mode = $state<FieldMode>(opened.mode);
  let hasLineBreakRefusal = $state(false);
  let failure = $state<string | null>(null);
  let isSaving = $state(false);
  let root = $state<HTMLDivElement | null>(null);

  const id = $props.id();
  const lineBreakId = `${id}-line-break`;

  onMount(() => root?.querySelector("input")?.focus());

  function showField(input: HTMLInputElement, text: string, caret: number) {
    // The bound value reaches the input only after the next update, and the
    // caret must be set on the new text.
    input.value = text;
    field = text;
    input.setSelectionRange(caret, caret);
  }

  /** Stops a text with a line break; the field names the reason. */
  function stopsLineBreak(event: Event, text: string): boolean {
    if (!hasLineBreak(text)) return false;
    event.preventDefault();
    hasLineBreakRefusal = true;
    return true;
  }

  function insertAtSelection(input: HTMLInputElement, pasted: string) {
    const selection = {
      start: input.selectionStart ?? input.value.length,
      end: input.selectionEnd ?? input.value.length,
    };
    const inserted = insertPasted(input.value, selection, pasted, mode);
    showField(input, inserted.field, inserted.caret);
  }

  // In escaped mode the raw text would read `\\server` as one backslash, so
  // the insert is made here from the loaded text.
  function takePasted(
    event: Event & { currentTarget: HTMLInputElement },
    pasted: string,
  ) {
    if (stopsLineBreak(event, pasted)) return;
    if (mode !== "escaped") return;
    event.preventDefault();
    insertAtSelection(event.currentTarget, pasted);
  }

  function onpaste(
    event: ClipboardEvent & { currentTarget: HTMLInputElement },
  ) {
    takePasted(event, event.clipboardData?.getData(PLAIN_TEXT) ?? "");
  }

  function ondrop(event: DragEvent & { currentTarget: HTMLInputElement }) {
    takePasted(event, event.dataTransfer?.getData(PLAIN_TEXT) ?? "");
  }

  // The fallback for a path that skips the paste and drop events. Without
  // the text there is nothing to load, so the browser inserts it.
  function onbeforeinput(
    event: InputEvent & { currentTarget: HTMLInputElement },
  ) {
    const isPasteOrDrop =
      event.inputType === PASTE_INPUT_TYPE ||
      event.inputType === DROP_INPUT_TYPE;
    if (!isPasteOrDrop) return;
    const text = event.data ?? event.dataTransfer?.getData(PLAIN_TEXT) ?? "";
    if (text !== "") takePasted(event, text);
  }

  // No real direction character stays in the field on any path.
  function convertDirection(input: HTMLInputElement) {
    const converted = convertInput(
      input.value,
      mode,
      input.selectionStart ?? input.value.length,
    );
    if (converted.field === input.value && converted.mode === mode) return;
    mode = converted.mode;
    showField(input, converted.field, converted.caret);
    if (converted.hasModeChanged) onannounce(DIRECTION_ENTERED_TEXT);
  }

  function oninput(event: Event & { currentTarget: HTMLInputElement }) {
    hasLineBreakRefusal = false;
    const isComposing = event instanceof InputEvent && event.isComposing;
    if (!isComposing) convertDirection(event.currentTarget);
  }

  function oncompositionend(
    event: CompositionEvent & { currentTarget: HTMLInputElement },
  ) {
    convertDirection(event.currentTarget);
  }

  // Every later save of the old version would be refused too, so the field
  // shows the entry as it is now and the next save names that version.
  function reopen(current: WaitingEntry) {
    openedEntry = current;
    const reopened = openField(current.text);
    mode = reopened.mode;
    field = reopened.field;
  }

  async function submit() {
    if (isSaving) return;
    isSaving = true;
    failure = await onsave(openedEntry, textOfField(field, mode));
    isSaving = false;
    if (failure === null) {
      onsaved();
      return;
    }
    // The refusal brought the fresh list; it reaches this field's props on
    // the next update.
    await tick();
    if (entry.version !== openedEntry.version) reopen(entry);
  }

  function onkeydown(event: KeyboardEvent) {
    if (event.isComposing) return;
    if (event.key === "Enter") {
      event.preventDefault();
      void submit();
    } else if (event.key === "Escape") {
      event.preventDefault();
      oncancel();
    }
  }
</script>

<div bind:this={root} data-action="edit" class="flex flex-col gap-2">
  <TextField
    label={editLabel(entry)}
    bind:value={field}
    hint={mode === "escaped" ? EDIT_HINT_ESCAPED : EDIT_HINT}
    errorId={hasLineBreakRefusal ? lineBreakId : undefined}
    {onpaste}
    {ondrop}
    {onbeforeinput}
    {oninput}
    {oncompositionend}
    {onkeydown}
  />
  {#if hasLineBreakRefusal}
    <FailureMessage
      id={lineBreakId}
      lead="Not inserted:"
      message={LINE_BREAK_TEXT}
      isReportable={false}
    />
  {/if}
  {#if failure !== null}
    <FailureMessage
      lead="The text was not saved."
      message={failure}
      isAnnounced={false}
    />
  {/if}
  <div class="flex gap-2">
    <Button size="compact" disabled={isSaving} onclick={() => void submit()}>
      {SAVE_TEXT}
    </Button>
    <Button size="compact" variant="secondary" onclick={oncancel}>
      {CANCEL_TEXT}
    </Button>
  </div>
</div>
