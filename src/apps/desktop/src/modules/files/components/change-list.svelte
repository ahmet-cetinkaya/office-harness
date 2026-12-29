<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { NO_CHANGES_TEXT, NOT_REPOSITORY_TEXT } from "../models/file-view";
  import type { ReferenceDraft } from "../models/reference-draft";
  import type { FileViewState } from "../state/file-view.svelte";
  import ChangeChoice from "./change-choice.svelte";
  import ChangeRow from "./change-row.svelte";
  import ComparisonView from "./comparison-view.svelte";
  import DiffView from "./diff-view.svelte";
  import PartMessage from "./part-message.svelte";

  interface Props {
    fileView: FileViewState;
    onaddreferences: (drafts: ReferenceDraft[]) => void;
  }

  let { fileView, onaddreferences }: Props = $props();

  const changes = $derived(fileView.view.changes);
  const isAgainstBase = $derived(fileView.view.choice === "against_base");
</script>

<div class="flex min-h-0 flex-1 flex-col gap-3">
  {#if fileView.canCompare}
    <ChangeChoice
      selected={fileView.view.choice}
      onchoose={fileView.chooseChanges}
    />
  {/if}
  {#if isAgainstBase}
    <ComparisonView {fileView} {onaddreferences} />
  {:else if changes.phase === "ready"}
    <div
      class="grid min-h-0 flex-1 grid-rows-[fit-content(40%)_minmax(0,1fr)] gap-4 @3xl:grid-cols-[minmax(14rem,22rem)_minmax(0,1fr)] @3xl:grid-rows-1"
    >
      <div class="flex min-h-0 flex-col gap-2">
        <ul
          aria-label="Changed files"
          class="min-h-0 flex-1 overflow-auto rounded-md border border-hair bg-card"
        >
          {#each changes.files as file (file.path)}
            <ChangeRow
              {file}
              isSelected={changes.selectedPath === file.path}
              onopen={fileView.openChange}
            />
          {/each}
        </ul>
        {#if changes.more > 0}
          <p class="text-ui text-mut">{changes.more} more not shown</p>
        {/if}
      </div>
      <DiffView
        viewed={changes.viewedDiff}
        idleText="Choose a changed file to see its diff."
        onreveal={fileView.revealDiff}
        canSelectLines
        commit={changes.head}
        {onaddreferences}
        onselectionchange={fileView.setLivePaused}
      />
    </div>
  {:else}
    <PartMessage
      phase={changes.phase}
      failure={changes.failure}
      loadingText="Loading the changes."
      failureLead="The changes did not load."
      emptyText={changes.repository ? NO_CHANGES_TEXT : NOT_REPOSITORY_TEXT}
      onrefresh={fileView.refresh}
    />
  {/if}
</div>
