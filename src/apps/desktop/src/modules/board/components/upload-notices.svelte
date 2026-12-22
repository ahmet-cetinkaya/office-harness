<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import FailureMessage from "$shared/ui/failure-message.svelte";

  interface Props {
    /** The files that the office has not answered for yet. */
    uploadingCount: number;
    /** The refusals of the last files, each with the file and the rule. */
    failures: string[];
  }

  let { uploadingCount, failures }: Props = $props();
</script>

{#each failures as failure, index (index)}
  <FailureMessage
    lead="A file was not added."
    message={failure}
    isReportable={false}
  />
{/each}
{#if uploadingCount > 0}
  <p role="status" class="text-ui text-mut">
    Adding {uploadingCount}
    {uploadingCount === 1 ? "file" : "files"}
  </p>
{/if}
