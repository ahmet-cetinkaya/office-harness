<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import {
    emptyAgainstBaseText,
    NO_CONTENT_CHANGE_TEXT,
    stoppedText,
  } from "../models/branch-compare";
  import type { ReferenceDraft } from "../models/reference-draft";
  import type { FileViewState } from "../state/file-view.svelte";
  import ChangeRow from "./change-row.svelte";
  import ComparisonHeader from "./comparison-header.svelte";
  import DiffView from "./diff-view.svelte";
  import PartMessage from "./part-message.svelte";

  interface Props {
    fileView: FileViewState;
    onaddreferences: (drafts: ReferenceDraft[]) => void;
  }

  let { fileView, onaddreferences }: Props = $props();

  const comparison = $derived(fileView.view.comparison);
  const answer = $derived(comparison.answer);
</script>

{#if comparison.phase !== "ready" || answer === null}
  <PartMessage
    phase={comparison.phase}
    failure={comparison.failure}
    loadingText="Loading the comparison with the base."
    failureLead="The comparison did not load."
    emptyText=""
    onrefresh={fileView.refresh}
  />
{:else if answer.state !== "compared"}
  <p role="status" class="text-fg">{stoppedText(answer)}</p>
{:else}
  <div class="flex min-h-0 flex-1 flex-col gap-3">
    <ComparisonHeader {answer} />
    {#if answer.files.length === 0 && answer.more === 0}
      <p role="status" class="text-mut">{emptyAgainstBaseText(answer)}</p>
    {:else}
      <div
        class="grid min-h-0 flex-1 grid-rows-[fit-content(40%)_minmax(0,1fr)] gap-4 @3xl:grid-cols-[minmax(14rem,22rem)_minmax(0,1fr)] @3xl:grid-rows-1"
      >
        <div class="flex min-h-0 flex-col gap-2">
          <ul
            aria-label="Files changed against the base"
            class="min-h-0 flex-1 overflow-auto rounded-md border border-hair bg-card"
          >
            {#each answer.files as file (file.path)}
              <ChangeRow
                {file}
                isSelected={comparison.selectedPath === file.path}
                onopen={fileView.openComparisonFile}
              />
            {/each}
          </ul>
          {#if answer.more > 0}
            <p class="text-ui text-mut">{answer.more} more not shown</p>
          {/if}
        </div>
        <DiffView
          viewed={comparison.viewedDiff}
          idleText="Choose a changed file to see its diff."
          noChangeText={NO_CONTENT_CHANGE_TEXT}
          onreveal={fileView.revealDiff}
          canSelectLines
          source="against_base"
          commit={answer.merge_base}
          {onaddreferences}
          onselectionchange={fileView.setLivePaused}
        />
      </div>
    {/if}
  </div>
{/if}
