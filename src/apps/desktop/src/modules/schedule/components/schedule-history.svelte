<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import Button from "$shared/ui/button.svelte";
  import Dialog from "$shared/ui/dialog.svelte";
  import DialogFooter from "$shared/ui/dialog-footer.svelte";
  import FailureMessage from "$shared/ui/failure-message.svelte";
  import {
    changeText,
    dueText,
    NO_CHANGES_TEXT,
    NO_HISTORY_TEXT,
    resultText,
    viaText,
    type Schedule,
  } from "../models/schedule";
  import type { HistorySnapshot } from "../state/schedules-controller";

  interface Props {
    schedule: Schedule;
    history: HistorySnapshot | null;
    onclose: () => void;
  }

  let { schedule, history, onclose }: Props = $props();
</script>

<Dialog title={`History of ${schedule.name}`} size="wide" {onclose}>
  <div class="flex min-h-0 flex-1 flex-col gap-3 overflow-y-auto">
    <h3 class="text-ui font-semibold text-fg">Changes</h3>
    <p class="text-ui text-mut">The last 50 changes, newest first.</p>
    {#if history !== null && !history.isLoading && history.failure === null}
      {#if history.changes.length === 0}
        <p class="text-ui text-mut">{NO_CHANGES_TEXT}</p>
      {:else}
        <ul class="flex flex-col gap-2" aria-label="Changes">
          {#each history.changes as change, index (index)}
            <li class="rounded-[10px] border border-hair p-3 text-ui text-fg">
              <span class="break-words">{changeText(change)}</span>
              <span class="text-mut">, {dueText(change.at)}</span>
            </li>
          {/each}
        </ul>
      {/if}
    {/if}
    <h3 class="text-ui font-semibold text-fg">Runs</h3>
    <p class="text-ui text-mut">The last 20 runs, newest first.</p>
    {#if history === null || history.isLoading}
      <p role="status" class="text-mut">Loading the history.</p>
    {:else if history.failure !== null}
      <FailureMessage
        lead="The history did not load."
        message={history.failure}
      />
    {:else if history.runs.length === 0}
      <p class="text-ui text-mut">{NO_HISTORY_TEXT}</p>
    {:else}
      <ul class="flex flex-col gap-2">
        {#each history.runs as run (run.id)}
          <li class="rounded-[10px] border border-hair p-3">
            <dl
              class="grid grid-cols-[max-content_1fr] gap-x-4 gap-y-1 text-ui text-fg"
            >
              <dt class="font-medium">Due</dt>
              <dd>{dueText(run.due)}</dd>
              <dt class="font-medium">Started</dt>
              <dd>{dueText(run.started)}</dd>
              <dt class="font-medium">By</dt>
              <dd>{viaText(run.via)}</dd>
              <dt class="font-medium">Result</dt>
              <dd>{resultText(run.result)}</dd>
              {#if run.temp}
                <dt class="font-medium">Temp</dt>
                <dd class="break-words">{run.temp.name}</dd>
              {/if}
              {#if run.reason !== null}
                <dt class="font-medium">Reason</dt>
                <dd class="break-words">{run.reason}</dd>
              {/if}
            </dl>
          </li>
        {/each}
      </ul>
    {/if}
    <DialogFooter
      ><Button variant="secondary" onclick={onclose}>Close</Button
      ></DialogFooter
    >
  </div>
</Dialog>
