<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import Button from "$shared/ui/button.svelte";
  import FailureMessage from "$shared/ui/failure-message.svelte";
  import {
    createFrameRedraws,
    hasPreviewChoice,
    htmlPreviewDocument,
    INITIAL_PREVIEW_VIEW,
    LIVE_INTERVAL_MS,
    markdownPreviewDocument,
    nextPreviewView,
    PREVIEW_SANDBOX,
    PREVIEW_VIEW_GROUP_NAME,
    PREVIEW_VIEWS,
    previewViewLabel,
    showsSourceLines,
    type PreviewView,
  } from "../models/file-preview";
  import {
    allowsLineSelection,
    fileRows,
    type LineReference,
  } from "../models/line-selection";
  import { fileDrafts, type ReferenceDraft } from "../models/reference-draft";
  import {
    BINARY_FILE_TEXT,
    contentLines,
    EMPTY_FILE_TEXT,
    formatLoadedAt,
    previewKindOf,
    SECRET_FILE_TEXT,
    tooLargeText,
    visibleLine,
  } from "../models/file-view";
  import type { FilePreviewState } from "../state/file-preview.svelte";
  import LineTable from "./line-table.svelte";

  interface Props {
    /** Kept by the shell while the tab stays open, so a reveal lasts (0039 A1). */
    filePreview: FilePreviewState;
    agentName: string;
    path: string;
    /** Takes the references of a line selection; the tray wires it. */
    onaddreferences?: (drafts: ReferenceDraft[]) => void;
  }

  let {
    filePreview,
    agentName,
    path,
    onaddreferences = () => {},
  }: Props = $props();

  const preview = $derived(filePreview.preview);
  const kind = $derived(previewKindOf(path));
  const name = $derived(path.slice(path.lastIndexOf("/") + 1));
  const isText = $derived(preview.read?.state === "text");
  // Rendered each time the tab mounts (0091/FR-005, PB-2).
  let view = $state<PreviewView>(INITIAL_PREVIEW_VIEW);
  let viewGroup = $state<HTMLElement | null>(null);
  const showsLines = $derived(showsSourceLines(kind, view));
  const frameDocument = $derived.by(() => {
    if (!isText || showsLines) return null;
    return kind === "markdown"
      ? markdownPreviewDocument(preview.text)
      : htmlPreviewDocument(preview.text);
  });
  const lines = $derived(
    isText && showsLines ? contentLines(preview.text) : [],
  );
  const rows = $derived(fileRows(lines));
  const canSelectLines = $derived(
    allowsLineSelection({
      phase: preview.phase,
      state: preview.read?.state ?? null,
      hasLines: lines.length > 0,
    }),
  );
  const hasViewChoice = $derived(
    isText && preview.text !== "" && hasPreviewChoice(kind),
  );

  function addReferences(references: LineReference[]): void {
    const origin = {
      path,
      source: "file" as const,
      commit: null,
      isSecret: preview.revealed,
    };
    onaddreferences(fileDrafts(origin, lines, references));
  }

  // Left and Right move and select, as the choice of the Changes part does.
  function moveView(event: KeyboardEvent): void {
    const target = nextPreviewView(view, event.key);
    if (target === null) return;
    event.preventDefault();
    view = target;
    const radios = viewGroup?.querySelectorAll<HTMLElement>('[role="radio"]');
    radios?.[PREVIEW_VIEWS.indexOf(target)]?.focus();
  }

  // A link that names its own frame as target leaves the file: the app's
  // policy stops the load, so the frame is drawn again from the file.
  let frameGeneration = $state(0);
  const loadedFrames = new WeakSet<Element>();

  const mayRedrawFrame = createFrameRedraws();

  function onFrameLoad(frame: Element): void {
    if (!loadedFrames.has(frame)) {
      loadedFrames.add(frame);
      return;
    }
    if (frameDocument !== null && mayRedrawFrame(frameDocument)) {
      frameGeneration += 1;
    }
  }

  // The live preview: the tab mounts while it shows, so only a shown tab
  // asks, and it asks at once when it shows (0039/FR-007).
  $effect(() => {
    const { load, reload } = filePreview;
    void load();
    const timer = setInterval(reload, LIVE_INTERVAL_MS);
    return () => clearInterval(timer);
  });
</script>

<section
  class="flex min-h-full flex-col gap-3 p-4"
  aria-labelledby="file-tab-heading"
>
  <!-- The gap keeps the focus mark of the name off the line below it. -->
  <div class="flex flex-col gap-1">
    <h1
      id="file-tab-heading"
      tabindex="-1"
      class="font-mono text-ui font-medium break-all text-fg"
    >
      {visibleLine(name)}
    </h1>
    <p class="text-ui break-all text-mut">
      {visibleLine(path)} of {agentName}
    </p>
    {#if preview.read !== null}
      <p class="text-ui text-mut">
        Loaded at {formatLoadedAt(preview.read.read_at)}
      </p>
    {/if}
  </div>
  {#if hasViewChoice}
    <div
      bind:this={viewGroup}
      role="radiogroup"
      aria-label={PREVIEW_VIEW_GROUP_NAME}
      class="flex gap-1"
    >
      {#each PREVIEW_VIEWS as choice (choice)}
        <button
          type="button"
          role="radio"
          aria-checked={view === choice}
          tabindex={view === choice ? 0 : -1}
          class="min-h-[26px] rounded-md border border-hair px-3 text-ui text-fg hover:bg-s2 aria-checked:border-pri aria-checked:bg-pri/15 aria-checked:font-medium"
          onclick={() => (view = choice)}
          onkeydown={moveView}
        >
          {previewViewLabel(choice)}
        </button>
      {/each}
    </div>
  {/if}
  {#if preview.phase === "loading"}
    <p role="status" class="text-mut">Loading the file.</p>
  {:else if preview.phase === "failed"}
    <div class="flex flex-col items-start gap-3">
      <FailureMessage
        lead="The file did not open."
        message={preview.failure ?? ""}
      />
      <Button variant="secondary" onclick={() => void filePreview.load()}
        >Refresh</Button
      >
    </div>
  {:else if preview.read?.state === "secret"}
    <p class="text-fg">{SECRET_FILE_TEXT}</p>
    <div>
      <Button onclick={() => void filePreview.reveal()}>Reveal</Button>
    </div>
  {:else if preview.read?.state === "too_large"}
    <p class="text-fg">{tooLargeText("This file", preview.read.size)}</p>
  {:else if preview.read?.state === "binary"}
    <p class="text-fg">{BINARY_FILE_TEXT}</p>
  {:else if preview.text === ""}
    <p role="status" class="text-mut">{EMPTY_FILE_TEXT}</p>
  {:else if frameDocument !== null}
    {#key `${frameGeneration}:${frameDocument}`}
      <iframe
        onload={(event) => onFrameLoad(event.currentTarget)}
        title={`Preview of ${visibleLine(name)}`}
        sandbox={PREVIEW_SANDBOX}
        referrerpolicy="no-referrer"
        srcdoc={frameDocument}
        class="min-h-[60vh] w-full flex-1 rounded-md border border-hair"
      ></iframe>
    {/key}
  {:else}
    <LineTable
      {rows}
      label="File content"
      layout="file"
      isSelectable={canSelectLines}
      onadd={addReferences}
    />
  {/if}
</section>
