<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<!-- The document that explains an item (0107/FR-005, FR-006). The border, the
  author, and the line about its buttons are outside the frame, so the document
  can neither change nor cover them. -->
<script lang="ts">
  import { untrack } from "svelte";
  import { hasDrawingNote, setDrawingNote } from "../../../core/api";
  import Button from "$shared/ui/button.svelte";
  import { visibleText } from "../../agent";
  import { PreviewFrame } from "../../files";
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
    read: (documentId: string) => Promise<string>;
  }

  let { document: kept, authorName, read }: Props = $props();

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
</script>

<figure
  class="flex flex-col overflow-hidden rounded-md border border-line"
  data-part="item-document"
>
  <figcaption class="border-b border-line bg-s2 px-3 py-1 text-ui text-fg">
    <span class="block [overflow-wrap:anywhere]"
      >Written by {authorName} · {fileName} · {copiedAt}</span
    >
    <span class="block text-mut"
      >Buttons and links in this document do nothing</span
    >
  </figcaption>
  {#if view.kind === "shown"}
    <PreviewFrame
      frameDocument={view.frameDocument}
      title={`Document ${fileName} from ${authorName}`}
      frameClass="h-[60vh] min-h-[320px] w-full"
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
</figure>
