<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import Button from "$shared/ui/button.svelte";
  import FailureMessage from "$shared/ui/failure-message.svelte";
  import { toCoreRequestError, type CoreClient } from "../../../core/api";
  import {
    compactNowAvailability,
    levelStateText,
    NO_RUNS_TEXT,
    ruleLineText,
    runRowText,
    SECTION_TITLE,
    waitingRunText,
    type CompactionView,
  } from "../models/compaction";
  import { compactionServiceOf } from "../services/compaction-service";

  interface Props {
    client: CoreClient;
    agentId: string;
    agentName: string;
  }

  let { client, agentId, agentName }: Props = $props();

  const service = $derived(compactionServiceOf(client));
  let view = $state<CompactionView | null>(null);
  let failure = $state<string | null>(null);
  let isAsking = $state(false);

  const availability = $derived(
    view === null ? null : compactNowAvailability(view),
  );
  const stateText = $derived(view === null ? null : levelStateText(view));

  $effect(() => {
    view = null;
    failure = null;
    return service.watch(agentId, (next) => (view = next));
  });

  async function compactNow(): Promise<void> {
    failure = null;
    isAsking = true;
    try {
      view = (await service.compactNow(agentId)).view;
    } catch (rejection) {
      failure = toCoreRequestError(rejection).message;
    } finally {
      isAsking = false;
    }
  }
</script>

{#if view !== null && availability !== null}
  <section
    aria-labelledby="compaction-heading"
    class="flex flex-col gap-2 border-t border-hair pt-3"
  >
    <h3 id="compaction-heading" class="text-[13px] font-semibold text-fg">
      {SECTION_TITLE}
    </h3>
    <p class="text-ui text-fg">{ruleLineText(view.rule)}</p>
    {#if stateText !== null}
      <p class="text-ui text-fg">{stateText}</p>
    {/if}
    {#if view.waiting_place !== null}
      <p class="text-ui text-fg">{waitingRunText(view.waiting_place)}</p>
    {/if}
    <div class="flex flex-wrap items-center gap-3">
      <Button
        size="compact"
        variant="secondary"
        disabled={availability.isDisabled || isAsking}
        describedby={availability.note === null
          ? undefined
          : "compact-now-note"}
        onclick={() => void compactNow()}
      >
        Compact<span class="sr-only"> {agentName}</span> now
      </Button>
      {#if availability.note !== null}
        <p id="compact-now-note" class="text-xs text-mut">
          {availability.note}
        </p>
      {/if}
    </div>
    {#if failure !== null}
      <FailureMessage
        lead="The compaction was not asked for."
        message={failure}
      />
    {/if}
    {#if view.runs.length === 0}
      <p class="text-ui text-mut">{NO_RUNS_TEXT}</p>
    {:else}
      <ul class="flex flex-col gap-1">
        {#each view.runs as run (run.id)}
          <li class="text-ui text-fg">{runRowText(run)}</li>
        {/each}
      </ul>
    {/if}
  </section>
{/if}
