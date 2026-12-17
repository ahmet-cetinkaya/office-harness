<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<!--
  The inline name field of a rename (FR-005): Enter saves, Escape or focus
  that leaves keeps the old name. The name the field opened with goes with
  the request, so a rename in another window wins: the field then shows the
  newer name in the reason, and the next try checks against it. A refusal
  shows its reason at the field and speaks it. The field keeps its keys
  from the tree around it.
-->
<script lang="ts">
  import { onMount } from "svelte";
  import { COMPACT_FIELD_CLASS } from "$shared/ui/field-class";
  import ReportButton from "$shared/ui/report-button.svelte";
  import type { RenameFailure } from "../state/rename-target";

  interface Props {
    /** The accessible name, such as "New name for team Web". */
    label: string;
    /** The name shown now; it follows a rename in another window. */
    currentName: string;
    rename: (name: string, expectedName: string) => Promise<RenameFailure>;
    /** The saved name, or null when the old name stays. */
    onclose: (savedName: string | null) => void;
    /** Focus left the field for another control: the old name stays, and
     * focus stays where the person put it. */
    onleave: () => void;
  }

  let { label, currentName, rename, onclose, onleave }: Props = $props();

  const FAILURE_ID = `rename-failure-${crypto.randomUUID()}`;
  /**
   * The text of a request that failed for a reason other than a refusal of
   * the name; only it is an error display (0072, Terms), the other reasons
   * name the name to change.
   */
  const REQUEST_FAILED_TEXT = "The request failed.";
  const REPORT_NAME = "The rename request did not go through.";

  // svelte-ignore state_referenced_locally
  let name = $state(currentName);
  // svelte-ignore state_referenced_locally
  let expectedName = currentName;
  let failure = $state<RenameFailure>(null);
  /** Counts the refusals, so the same reason is spoken again. */
  let failureCount = $state(0);
  let isSaving = false;
  let input = $state<HTMLInputElement>();

  onMount(() => {
    input?.focus();
    input?.select();
  });

  async function save(): Promise<void> {
    const trimmed = name.trim();
    if (trimmed === expectedName) {
      onclose(null);
      return;
    }
    if (isSaving) return;
    isSaving = true;
    try {
      const refusal = await rename(trimmed, expectedName);
      if (refusal === null) {
        onclose(trimmed);
        return;
      }
      expectedName = currentName;
      failure = refusal;
      failureCount += 1;
    } finally {
      isSaving = false;
    }
  }

  function onkeydown(event: KeyboardEvent): void {
    event.stopPropagation();
    if (event.key === "Enter") {
      event.preventDefault();
      void save();
    } else if (event.key === "Escape") {
      event.preventDefault();
      onclose(null);
    }
  }

  function onblur(): void {
    if (!isSaving) onleave();
  }
</script>

<span class="flex min-w-0 flex-1 flex-col gap-0.5">
  <input
    bind:this={input}
    bind:value={name}
    aria-label={label}
    aria-invalid={failure !== null}
    aria-describedby={failure === null ? undefined : FAILURE_ID}
    class="{COMPACT_FIELD_CLASS} w-full max-w-80 font-mono"
    {onkeydown}
    onclick={(event) => event.stopPropagation()}
    {onblur}
  />
  {#if failure !== null}
    <span id={FAILURE_ID} role="alert" class="text-xs text-bad">
      {#key failureCount}<span>{failure}</span>{/key}
    </span>
    {#if failure === REQUEST_FAILED_TEXT}
      <ReportButton name={REPORT_NAME} />
    {/if}
  {/if}
</span>
