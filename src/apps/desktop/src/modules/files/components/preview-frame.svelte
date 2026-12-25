<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<!-- The isolated frame that shows untrusted markdown or html (0039/FR-006,
  0107/FR-005): no script runs and nothing loads or opens from it. -->
<script lang="ts">
  import { createFrameRedraws, PREVIEW_SANDBOX } from "../models/file-preview";

  interface Props {
    /** Built by `htmlPreviewDocument` or `markdownPreviewDocument`. */
    frameDocument: string;
    title: string;
    frameClass: string;
    /** Called once for each frame that loaded the document. */
    ondrawn?: () => void;
  }

  let {
    frameDocument,
    title,
    frameClass,
    ondrawn = () => {},
  }: Props = $props();

  // A link that names its own frame as target leaves the document: the app's
  // policy stops the load, so the frame is drawn again.
  let frameGeneration = $state(0);
  const loadedFrames = new WeakSet<Element>();
  const mayRedrawFrame = createFrameRedraws();

  function onFrameLoad(frame: Element): void {
    if (!loadedFrames.has(frame)) {
      loadedFrames.add(frame);
      ondrawn();
      return;
    }
    if (mayRedrawFrame(frameDocument)) frameGeneration += 1;
  }
</script>

{#key `${frameGeneration}:${frameDocument}`}
  <iframe
    onload={(event) => onFrameLoad(event.currentTarget)}
    {title}
    sandbox={PREVIEW_SANDBOX}
    referrerpolicy="no-referrer"
    srcdoc={frameDocument}
    class={frameClass}
  ></iframe>
{/key}
