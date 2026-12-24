<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<!-- The document that explains an item (0107/FR-005, FR-006, FR-014). The border, the
  author, and the line about its buttons are outside the frame, so the document
  can neither change nor cover them. -->
<script lang="ts">
  import { untrack } from "svelte";
  import { hasDrawingNote, setDrawingNote } from "../../../core/api";
  import { isBoundShortcut, isMacPlatform } from "../../../core/shortcuts";
  import Button from "$shared/ui/button.svelte";
  import { hidePageScrollBars } from "$shared/ui/overlay-scroll-bars";
  import { visibleText } from "../../agent";
  import { PreviewFrame } from "../../files";
  import { fullScreenKeys, isFullScreenKey } from "../models/full-screen-key";
  import type { ItemDocument } from "../models/item-document";
  import { renderMarkdown } from "../services/markdown-render";
  import {
    createDocumentDrawing,
    type DocumentView,
  } from "../state/document-drawing";
  import MarkdownWorker from "../workers/markdown.worker?worker";

  interface Props {
    /** The caller keys the component by the document, so it never changes. */
    document: ItemDocument;
    authorName: string;
    /** False once the item changed or left; it ends the full screen. */
    isCurrent: boolean;
    read: (documentId: string) => Promise<string>;
  }

  let { document: kept, authorName, isCurrent, read }: Props = $props();

  const fileName = $derived(visibleText(kept.name));
  const copiedAt = $derived(new Date(kept.copied_at).toLocaleString());

  let view = $state<DocumentView>({ kind: "loading" });

  const drawing = untrack(() =>
    createDocumentDrawing({
      document: kept,
      read,
      renderMarkdown: (markdown) =>
        renderMarkdown(markdown, () => new MarkdownWorker()),
      notes: { has: hasDrawingNote, set: setDrawingNote },
      show: (next) => (view = next),
    }),
  );

  $effect(() => {
    void untrack(drawing.start);
    return () => void drawing.stop();
  });

  // A large document can still stop the window while it is first painted, so
  // the drawing has ended only after two frames.
  function onDrawn(): void {
    requestAnimationFrame(() =>
      requestAnimationFrame(() => void drawing.drawn()),
    );
  }

  const IS_MAC = isMacPlatform();
  const TERMINAL = ".xterm";
  let area = $state<HTMLDialogElement | null>(null);
  let toggle = $state<HTMLButtonElement | null>(null);
  let isFull = $state(false);
  // Holds the place of the area in the detail, so the detail does not scroll.
  let placeHeight = $state(0);

  function openFull(): void {
    if (area === null || isFull) return;
    placeHeight = area.offsetHeight;
    area.showModal();
    isFull = true;
    toggle?.focus();
  }

  function closeFull(): void {
    if (!isFull) return;
    area?.close();
    isFull = false;
    toggle?.focus();
  }

  $effect(() => {
    if (!isCurrent) untrack(closeFull);
  });

  $effect(() => (isFull ? hidePageScrollBars() : undefined));

  // The Escape of the full screen is not the one of the detail behind it.
  function onAreaKeys(event: KeyboardEvent): void {
    if (event.key !== "Escape" || !isFull) return;
    event.preventDefault();
    closeFull();
  }

  function onWindowKeys(event: KeyboardEvent): void {
    if (!isFullScreenKey(event, IS_MAC) || isBoundShortcut(event)) return;
    // The CLI in a terminal can use these keys itself.
    if (document.activeElement?.closest(TERMINAL) != null) return;
    if (document.querySelector("dialog[open]") !== null) return;
    event.preventDefault();
    openFull();
  }
</script>

<svelte:window onkeydown={onWindowKeys} />

<div style:min-height={isFull ? `${placeHeight}px` : null}>
  <!-- One element in both places: a frame that moves in the page loads again.
    While it is closed it is a part of the detail, not a dialog. WebKit lets Tab
    stop at a dialog, which has nothing to do there. -->
  <dialog
    bind:this={area}
    tabindex="-1"
    role={isFull ? undefined : "group"}
    aria-label={`Document ${fileName}`}
    onkeydown={onAreaKeys}
    oncancel={(event) => {
      event.preventDefault();
      closeFull();
    }}
    class="m-0 flex flex-col overflow-hidden border-line bg-card p-0 text-fg {isFull
      ? 'fixed inset-0 h-dvh max-h-none w-screen max-w-none border-0'
      : 'static h-auto w-full rounded-md border'}"
    data-part="item-document"
  >
    <div
      class="flex shrink-0 items-start gap-3 border-b border-line bg-s2 px-3 py-1 text-ui text-fg"
    >
      <div class="min-w-0 flex-1">
        <span class="block [overflow-wrap:anywhere]"
          >Written by {authorName} · {fileName} · {copiedAt}</span
        >
        <span class="block text-mut"
          >Buttons and links in this document do nothing</span
        >
      </div>
      <Button
        variant="secondary"
        size="compact"
        bind:element={toggle}
        title={isFull ? undefined : fullScreenKeys(IS_MAC)}
        onclick={isFull ? closeFull : openFull}
      >
        {#if isFull}
          Close <kbd
            aria-hidden="true"
            class="ml-1 rounded border border-line px-1 font-mono">Esc</kbd
          >
        {:else}
          Full screen
        {/if}
      </Button>
    </div>
    {#if view.kind === "shown"}
      <PreviewFrame
        frameDocument={view.frameDocument}
        title={`Document ${fileName} from ${authorName}`}
        frameClass={isFull
          ? "min-h-0 w-full flex-1"
          : "h-[60vh] min-h-[320px] w-full"}
        ondrawn={onDrawn}
      />
    {:else}
      <div class="flex min-h-[320px] flex-col items-start gap-3 p-3 text-ui">
        {#if view.kind === "loading"}
          <p role="status" class="text-mut">Loading the document</p>
        {:else if view.kind === "held"}
          <Button variant="secondary" onclick={() => void drawing.draw()}
            >Show the document</Button
          >
        {:else if view.kind === "missing"}
          <p class="[overflow-wrap:anywhere] text-fg">
            The document is missing: {fileName}
          </p>
        {:else}
          <p class="[overflow-wrap:anywhere] text-fg">
            The document cannot be shown: {fileName}
          </p>
        {/if}
      </div>
    {/if}
  </dialog>
</div>
