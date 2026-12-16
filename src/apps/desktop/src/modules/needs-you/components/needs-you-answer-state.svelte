<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { writeText } from "@tauri-apps/plugin-clipboard-manager";
  import Button from "$shared/ui/button.svelte";
  import FailureMessage from "$shared/ui/failure-message.svelte";
  import {
    CLIPBOARD_PROBLEM_TEXT,
    COPY_TEXT,
    PUT_IN_FIELD_TEXT,
    type NeedsYouRow,
  } from "../models/needs-you";

  interface Props {
    row: NeedsYouRow;
    /** True while Answer is offered and the field holds a draft, so the text is not put in unasked. */
    canPutInField: boolean;
    onputinfield: (text: string) => void;
  }

  let { row, canPutInField, onputinfield }: Props = $props();

  let copyProblem = $state<string | null>(null);

  const { answer } = $derived(row);

  async function copy(text: string): Promise<void> {
    try {
      await writeText(text);
      copyProblem = null;
    } catch {
      copyProblem = CLIPBOARD_PROBLEM_TEXT;
    }
  }
</script>

{#if answer.stateText !== null}
  <div class="flex flex-col gap-1">
    <p class="text-acc">{answer.stateText}</p>
    {#if answer.quoteNote !== null}
      <p class="text-xs text-mut">{answer.quoteNote}</p>
    {/if}
    {#if answer.wakeText !== null}
      <p class="text-xs text-mut">{answer.wakeText}</p>
    {/if}
    {#if answer.undeliveredText !== null}
      {@const undelivered = answer.undeliveredText}
      <textarea
        readonly
        rows="2"
        aria-label="Undelivered answer to {row.agentName}"
        class="w-full resize-none rounded-md border border-line bg-input px-2.5 py-1 text-ui text-fg"
        value={undelivered}></textarea>
      <div class="flex gap-2">
        <Button
          variant="secondary"
          size="compact"
          onclick={() => void copy(undelivered)}
        >
          {COPY_TEXT}
        </Button>
        {#if canPutInField}
          <Button
            variant="secondary"
            size="compact"
            onclick={() => onputinfield(undelivered)}
          >
            {PUT_IN_FIELD_TEXT}
          </Button>
        {/if}
      </div>
      {#if copyProblem !== null}
        <FailureMessage lead="Not copied:" message={copyProblem} />
      {/if}
    {/if}
  </div>
{/if}
