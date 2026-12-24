<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { onDestroy, onMount, tick } from "svelte";
  import Button from "$shared/ui/button.svelte";
  import FailureMessage from "$shared/ui/failure-message.svelte";
  import { VIEW_BODY_CLASS } from "$shared/ui/view-body-class";
  import ViewHeader from "$shared/ui/view-header.svelte";
  import { ConfirmDialog, confirmationText, statusText } from "../../agent";
  import {
    creatorNameText,
    durationText,
    endedText,
    keptText,
    NO_FINISHED_TEMPS_TEXT,
    NO_TEMPS_TEXT,
    quietText,
    reasonText,
    reportLine,
    rowName,
  } from "../models/temps";
  import {
    INITIAL_TEMPS,
    type TempsController,
  } from "../state/temps-controller";

  interface Props {
    controller: TempsController;
  }

  let { controller }: Props = $props();

  const POLL_INTERVAL_MS = 10_000;
  const uid = $props.id();
  const TEMPS_HEADING_ID = `${uid}-temps`;
  const FINISHED_HEADING_ID = `${uid}-finished`;

  let snapshot = $state(INITIAL_TEMPS);
  let endTarget = $state<{ id: string; name: string } | null>(null);

  $effect(() => controller.subscribe((next) => (snapshot = next)));
  onMount(() => void controller.open());
  onDestroy(() => controller.close());
  $effect(() => {
    const timer = setInterval(
      () => void controller.refresh(),
      POLL_INTERVAL_MS,
    );
    return () => clearInterval(timer);
  });

  // The acted-on row leaves the list, so focus moves to its heading.
  async function focusHeading(headingId: string): Promise<void> {
    await tick();
    document.getElementById(headingId)?.focus();
  }

  async function confirmEnd(): Promise<void> {
    if (endTarget === null) return;
    const { id } = endTarget;
    endTarget = null;
    await controller.end(id);
    await focusHeading(TEMPS_HEADING_ID);
  }

  async function dismiss(entryId: string): Promise<void> {
    await controller.dismiss(entryId);
    await focusHeading(FINISHED_HEADING_ID);
  }

  const VIEW_HEADING_ID = "temps-view-heading";
  const HEADING_CLASS = "text-xs text-mut";
  const FIELDS_CLASS =
    "grid grid-cols-[max-content_1fr] gap-x-3 gap-y-0.5 text-ui text-fg";
  const ROW_CLASS = "rounded-[10px] border border-hair p-3";
</script>

<div class="flex flex-col">
  <ViewHeader headingId={VIEW_HEADING_ID} title="Temps" />
  <div class={VIEW_BODY_CLASS}>
    {#if snapshot.phase === "loading"}
      <p role="status" class="text-ui text-mut">Loading the temps.</p>
    {/if}
    {#if snapshot.failure !== null}
      <FailureMessage
        lead="The temps did not load."
        message={snapshot.failure}
      />
    {/if}
    {#if snapshot.actionFailure !== null}
      <FailureMessage
        lead="The request was refused."
        message={snapshot.actionFailure}
      />
    {/if}

    <section aria-labelledby={TEMPS_HEADING_ID} class="flex flex-col gap-2">
      <h3 id={TEMPS_HEADING_ID} tabindex="-1" class={HEADING_CLASS}>Temps</h3>
      {#if snapshot.temps.length === 0}
        <p class="text-ui text-mut">{NO_TEMPS_TEXT}</p>
      {:else}
        <ul class="flex flex-col gap-2">
          {#each snapshot.temps as row (row.agent.id)}
            {@const rowId = `${uid}-row-${row.agent.id}`}
            <li>
              <article
                class={ROW_CLASS}
                aria-label={rowName(row, statusText(row.agent.status))}
                aria-describedby={`${rowId}-objective`}
              >
                <h4 class="text-ui font-semibold break-words text-fg">
                  {row.agent.name}
                </h4>
                <dl class={FIELDS_CLASS}>
                  <dt class="font-medium">Creator</dt>
                  <dd class="break-words">
                    {creatorNameText(row.creator_name)}
                  </dd>
                  <dt class="font-medium">Parent</dt>
                  <dd class="break-words">{row.parent_name ?? "none"}</dd>
                  <dt class="font-medium">Objective</dt>
                  <dd id={`${rowId}-objective`} class="break-words">
                    {row.agent.temp?.objective ?? ""}
                  </dd>
                  <dt class="font-medium">Status</dt>
                  <dd>{statusText(row.agent.status)}</dd>
                  <dt class="font-medium">Run time</dt>
                  <dd>{durationText(row.run_seconds)}</dd>
                  <dt class="font-medium">Quiet time</dt>
                  <dd>{quietText(row.quiet_seconds)}</dd>
                </dl>
                <div class="mt-2">
                  <Button
                    variant="secondary"
                    size="compact"
                    onclick={() =>
                      (endTarget = { id: row.agent.id, name: row.agent.name })}
                  >
                    End {row.agent.name}
                  </Button>
                </div>
              </article>
            </li>
          {/each}
        </ul>
      {/if}
    </section>

    <section aria-labelledby={FINISHED_HEADING_ID} class="flex flex-col gap-2">
      <h3 id={FINISHED_HEADING_ID} tabindex="-1" class={HEADING_CLASS}>
        Finished
      </h3>
      {#if snapshot.finished.length === 0}
        <p class="text-ui text-mut">{NO_FINISHED_TEMPS_TEXT}</p>
      {:else}
        <ul class="flex flex-col gap-2">
          {#each snapshot.finished as entry (entry.id)}
            {@const entryId = `${uid}-entry-${entry.id}`}
            {@const report = reportLine(entry)}
            <li>
              <article
                class={ROW_CLASS}
                aria-label={`${entry.name}, finished, created by ${entry.creator_name}`}
                aria-describedby={report === null
                  ? `${entryId}-objective`
                  : `${entryId}-objective ${entryId}-report`}
              >
                <h4 class="text-ui font-semibold break-words text-fg">
                  {entry.name}
                </h4>
                <dl class={FIELDS_CLASS}>
                  <dt class="font-medium">Objective</dt>
                  <dd id={`${entryId}-objective`} class="break-words">
                    {entry.objective}
                  </dd>
                  <dt class="font-medium">Reason</dt>
                  <dd class="break-words">{reasonText(entry.reason)}</dd>
                  {#if report !== null}
                    <dt class="font-medium">Report</dt>
                    <dd id={`${entryId}-report`} class="break-words">
                      {report}
                    </dd>
                  {/if}
                  <dt class="font-medium">Kept</dt>
                  <dd class="break-words">{keptText(entry)}</dd>
                  <dt class="font-medium">Ended</dt>
                  <dd>{endedText(entry.ended_at)}</dd>
                </dl>
                <div class="mt-2">
                  <Button
                    variant="secondary"
                    size="compact"
                    onclick={() => void dismiss(entry.id)}
                  >
                    Dismiss {entry.name}
                  </Button>
                </div>
              </article>
            </li>
          {/each}
        </ul>
      {/if}
    </section>
  </div>
</div>

{#if endTarget !== null}
  <ConfirmDialog
    text={confirmationText({ kind: "end_temp" }, endTarget.name)}
    onconfirm={() => void confirmEnd()}
    oncancel={() => (endTarget = null)}
  />
{/if}
