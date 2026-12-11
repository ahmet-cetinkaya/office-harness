<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import Button from "$shared/ui/button.svelte";
  import FailureMessage from "$shared/ui/failure-message.svelte";
  import {
    createFrameRedraws,
    htmlPreviewDocument,
    LIVE_INTERVAL_MS,
    markdownPreviewDocument,
    PREVIEW_SANDBOX,
  } from "../models/file-preview";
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

  interface Props {
    /** Kept by the shell while the tab stays open, so a reveal lasts (0039 A1). */
    filePreview: FilePreviewState;
    agentName: string;
    path: string;
  }

  let { filePreview, agentName, path }: Props = $props();

  const preview = $derived(filePreview.preview);
  const kind = $derived(previewKindOf(path));
  const name = $derived(path.slice(path.lastIndexOf("/") + 1));
  const isText = $derived(preview.read?.state === "text");
  const frameDocument = $derived.by(() => {
    if (!isText || kind === "plain") return null;
    return kind === "markdown"
      ? markdownPreviewDocument(preview.text)
      : htmlPreviewDocument(preview.text);
  });
  const lines = $derived(
    isText && kind === "plain" ? contentLines(preview.text) : [],
  );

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
  <div>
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
    <!-- Focusable, so the keyboard can scroll it. -->
    <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
    <div
      role="region"
      aria-label="File content"
      tabindex="0"
      class="min-h-0 flex-1 overflow-auto rounded-md border border-hair bg-card"
    >
      <table class="border-collapse font-mono text-ui text-fg">
        <tbody>
          {#each lines as line, index (index)}
            <tr>
              <th
                scope="row"
                class="px-3 text-right align-top font-normal text-mut select-none"
              >
                {index + 1}
              </th>
              <td class="pr-3 whitespace-pre">{line}</td>
            </tr>
          {/each}
        </tbody>
      </table>
    </div>
  {/if}
</section>
