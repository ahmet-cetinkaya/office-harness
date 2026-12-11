<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import {
    EMPTY_FOLDER_TEXT,
    ROOT_PATH,
    visibleLine,
  } from "../models/file-view";
  import type { FileViewState } from "../state/file-view.svelte";
  import PartMessage from "./part-message.svelte";

  interface Props {
    fileView: FileViewState;
  }

  let { fileView }: Props = $props();

  const files = $derived(fileView.view.files);
  const viewed = $derived(files.viewed);
  const folder = $derived(files.folders[files.selectedPath ?? ROOT_PATH]);
</script>

<div class="flex min-h-0 min-w-0 flex-col gap-3">
  {#if viewed !== null}
    <h3 class="font-mono text-ui break-all text-fg">
      {visibleLine(viewed.path)}
    </h3>
    <p class="text-fg">{viewed.message}</p>
  {:else if folder !== undefined}
    <PartMessage
      phase={folder.phase}
      failure={folder.failure}
      loadingText="Loading the folder."
      failureLead="The folder did not load."
      emptyText={EMPTY_FOLDER_TEXT}
      onrefresh={fileView.refresh}
    />
    {#if folder.phase === "ready"}
      <p class="text-mut">Choose a file to open it in a tab.</p>
      {#if folder.more > 0 && files.selectedPath !== null}
        <p class="text-mut">{folder.more} more not shown</p>
      {/if}
    {/if}
  {/if}
</div>
