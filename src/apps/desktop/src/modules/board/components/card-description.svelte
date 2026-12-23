<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { tick, untrack } from "svelte";
  import Button from "$shared/ui/button.svelte";
  import FailureMessage from "$shared/ui/failure-message.svelte";
  import type { CardPageStore, TextDraft } from "../state/card-page-state";
  import MarkdownEditor from "./markdown-editor.svelte";
  import MarkdownView from "./markdown-view.svelte";

  interface Props {
    store: CardPageStore;
    /** The description that the office keeps, and the card version of it. */
    note: string;
    version: number;
    /** False while the page has not read the newest version of the card. */
    isNewestRead: boolean;
    draft: TextDraft | null;
    onFiles: (files: File[]) => void;
    onOpenLink: (address: string) => void;
    /** Puts the text on the clipboard. */
    oncopy: (text: string) => void;
  }

  let {
    store,
    note,
    version,
    isNewestRead,
    draft,
    onFiles,
    onOpenLink,
    oncopy,
  }: Props = $props();

  const EMPTY_TEXT = "Write a description";

  const uid = $props.id();
  const labelId = `${uid}-label`;
  const failureId = `${uid}-failure`;

  // A kept text opens for writing again when the page is drawn anew.
  // svelte-ignore state_referenced_locally
  let isEditing = $state(draft !== null);
  // svelte-ignore state_referenced_locally
  let openedNote = $state(draft?.text ?? note);
  // svelte-ignore state_referenced_locally
  let editorText = draft?.text ?? note;
  let editorKey = $state(0);
  let isFocusedOnOpen = $state(false);
  let group = $state<HTMLElement | null>(null);
  let isPressed = false;
  // The text and the card version that the person sees while nothing is typed,
  // which the next typing starts from (0029/FR-005).
  // svelte-ignore state_referenced_locally
  let seen = { note, version };
  const isClean = $derived(draft === null);

  const hasFocus = (): boolean =>
    group?.contains(document.activeElement) === true;

  // The editor reads its text once, so another text needs a fresh editor.
  function openWith(text: string, takesFocus: boolean): void {
    // Focus waits on the group while the editor loads, so that no key and no
    // Escape is lost to the page.
    if (takesFocus) group?.focus();
    openedNote = text;
    editorText = text;
    isFocusedOnOpen = takesFocus;
    editorKey += 1;
    isEditing = true;
  }

  export function start(): void {
    if (isEditing) {
      group?.querySelector<HTMLElement>("[contenteditable]")?.focus();
      return;
    }
    openWith(draft?.text ?? note, true);
  }

  // A change of another shows in the editor while the person typed nothing,
  // also once the typing is undone.
  $effect(() => {
    const latest = { note, version };
    if (!isClean) return;
    untrack(() => {
      seen = latest;
      if (!isEditing || latest.note === editorText) return;
      openWith(latest.note, hasFocus());
    });
  });

  function type(markdown: string | null): void {
    editorText = markdown ?? openedNote;
    store.typeDescription(seen, editorText);
  }

  async function keep(): Promise<void> {
    await store.saveDescription();
    await tick();
    if (store.snapshot.description === null && !hasFocus()) isEditing = false;
  }

  // Focus that goes to another place in the window saves; a switch to another
  // program leaves the focused element in place and saves nothing.
  function leaveByFocus(): void {
    setTimeout(() => {
      const target = document.activeElement;
      if (hasFocus() || target?.closest("dialog") != null) return;
      if (isEditing) void keep();
    }, 0);
  }

  function handleKeys(event: KeyboardEvent): void {
    if (event.key !== "Enter" || !(event.ctrlKey || event.metaKey)) return;
    event.preventDefault();
    event.stopPropagation();
    void keep();
  }

  // A control of the group goes away when its job is done, so focus stays on
  // the group.
  function act(action: () => void): void {
    group?.focus();
    action();
  }

  function drop(): void {
    store.discardDescription();
    openWith(note, true);
  }

  // A click on a link opens it, and a selection is for copying.
  function handleClick(event: MouseEvent): void {
    isPressed = false;
    if (isEditing) return;
    if ((event.target as Element).closest("a") !== null) return;
    if (window.getSelection()?.isCollapsed === false) return;
    start();
  }

  // Editing starts after the focus has arrived: the editor gives up its claim
  // on the focus when it sees the focus move while it loads.
  function handleFocus(event: FocusEvent): void {
    if (event.target !== group || isPressed || isEditing) return;
    setTimeout(() => {
      if (document.activeElement === group && !isEditing) start();
    }, 0);
  }
</script>

<section
  class="flex flex-col gap-2 border-t border-hair pt-3"
  aria-labelledby={labelId}
>
  <h3 id={labelId} class="text-xs font-semibold text-mut">Description</h3>
  <!-- The group takes a click and keyboard focus to start writing, with no
    Edit step. Its keys are those of the editor inside it. -->
  <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
  <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
  <!-- svelte-ignore a11y_click_events_have_key_events -->
  <div
    bind:this={group}
    role="group"
    aria-labelledby={labelId}
    data-part="description"
    tabindex={isEditing ? -1 : 0}
    class="-mx-2.5 rounded-lg px-2.5 py-1.5 {isEditing
      ? 'outline-none!'
      : 'min-h-18 cursor-text hover:bg-s2/60'}"
    onpointerdown={() => (isPressed = true)}
    onclick={handleClick}
    onfocus={handleFocus}
    onfocusout={leaveByFocus}
    onkeydowncapture={handleKeys}
  >
    {#if isEditing}
      {#key editorKey}
        <MarkdownEditor
          markdown={openedNote}
          {labelId}
          errorId={draft?.failure ? failureId : undefined}
          placeholder={EMPTY_TEXT}
          {isFocusedOnOpen}
          onChange={type}
          {onFiles}
          {onOpenLink}
        />
      {/key}
    {:else if note === ""}
      <p class="text-ui text-mut">{EMPTY_TEXT}</p>
    {:else}
      <div data-part="body">
        <MarkdownView body={note} {onOpenLink} />
      </div>
    {/if}
    {#if draft !== null}
      <!-- A WebKit view does not focus a clicked button: without this, focus
        would fall to the page and save the text before the click arrives. -->
      <div
        role="presentation"
        class="mt-2 flex flex-col gap-2"
        onpointerdown={(event) => event.preventDefault()}
      >
        {#if draft.failure?.kind === "conflict"}
          <div
            id={failureId}
            class="flex flex-col gap-2 rounded-md border border-bad bg-bad-bg p-3 text-ui text-fg"
          >
            <p>{draft.failure.reason}</p>
            {#if note === draft.start}
              <p>The description is the same as before.</p>
            {:else}
              <p>The description now:</p>
              <blockquote class="border-l-2 border-line pl-2">
                <MarkdownView body={note} {onOpenLink} />
              </blockquote>
            {/if}
            <div class="flex flex-wrap gap-2">
              <Button
                size="compact"
                disabled={!isNewestRead}
                onclick={() =>
                  act(() => void store.saveOverTheirs(version).then(keep))}
                >Save mine over it</Button
              >
              <Button
                size="compact"
                variant="secondary"
                onclick={() => act(drop)}>Take theirs</Button
              >
              <Button
                size="compact"
                variant="secondary"
                onclick={() => oncopy(draft.text)}>Copy mine</Button
              >
            </div>
          </div>
        {:else if draft.failure}
          <FailureMessage
            lead="The description was not saved."
            message={draft.failure.reason}
            id={failureId}
            isAnnounced={false}
          />
          <div class="flex flex-wrap gap-2">
            {#if draft.failure.kind === "not_stored"}
              <Button size="compact" onclick={() => act(() => void keep())}
                >Try again</Button
              >
            {/if}
            <Button
              size="compact"
              variant="secondary"
              onclick={() => oncopy(draft.text)}>Copy text</Button
            >
            <Button size="compact" variant="secondary" onclick={() => act(drop)}
              >Undo changes</Button
            >
          </div>
        {:else}
          <div class="flex flex-wrap items-center gap-2">
            <Button size="compact" onclick={() => act(() => void keep())}
              >Save</Button
            >
            <Button size="compact" variant="secondary" onclick={() => act(drop)}
              >Undo changes</Button
            >
          </div>
        {/if}
      </div>
    {/if}
  </div>
</section>
