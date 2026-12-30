<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<!-- The card "Search by meaning" of the Settings view (0120/FR-008). -->
<script lang="ts">
  import { onMount } from "svelte";
  import Button from "$shared/ui/button.svelte";
  import FailureMessage from "$shared/ui/failure-message.svelte";
  import SettingsCard from "$shared/ui/settings-card.svelte";
  import {
    failedText,
    HELP_TEXT,
    reasonText,
    spokenStateText,
    stateText,
  } from "../models/meaning-text";
  import type {
    MeaningController,
    MeaningSnapshot,
  } from "../state/meaning-controller";
  import MeaningDialog from "./meaning-dialog.svelte";

  interface Props {
    controller: MeaningController;
    /** Speaks a text through the window's one live region. */
    onannounce: (text: string) => void;
  }

  let { controller, onannounce }: Props = $props();

  let snapshot = $state.raw<MeaningSnapshot>({ overview: null, failure: null });
  let isDialogOpen = $state(false);
  let spoken: string | null = null;

  onMount(() => {
    const stop = controller.subscribe((next) => {
      snapshot = next;
      if (next.overview === null) return;
      const text = spokenStateText(next.overview);
      if (spoken !== null && spoken !== text) onannounce(text);
      spoken = text;
    });
    void controller.load();
    return stop;
  });

  const overview = $derived(snapshot.overview);
  const reason = $derived(overview === null ? null : reasonText(overview));
</script>

<SettingsCard
  title="Search by meaning"
  headingId="search-by-meaning-heading"
  summary={HELP_TEXT}
>
  {#if overview === null && snapshot.failure === null}
    <p role="status" class="text-mut">Loading the setting.</p>
  {:else if overview === null}
    <FailureMessage
      lead="The setting did not load."
      message={snapshot.failure ?? ""}
    />
    <div class="flex justify-end">
      <Button
        variant="secondary"
        size="compact"
        onclick={() => void controller.load()}
      >
        Try again
      </Button>
    </div>
  {:else}
    <div class="flex flex-col gap-1 text-ui">
      <p class="font-medium text-fg">{stateText(overview)}</p>
      {#if reason !== null}
        <p class="[overflow-wrap:anywhere] text-fg">{reason}</p>
      {/if}
      {#if overview.enabled}
        <p class="[overflow-wrap:anywhere] text-mut">
          {overview.model} at {overview.address}
        </p>
      {/if}
      {#if overview.failed > 0}
        <p class="text-fg">{failedText(overview.failed)}</p>
      {/if}
    </div>
    <div class="flex justify-end">
      <Button
        variant="secondary"
        size="compact"
        onclick={() => (isDialogOpen = true)}
      >
        {overview.enabled ? "Change" : "Set up"}
        <span class="sr-only">search by meaning</span>
      </Button>
    </div>
  {/if}
</SettingsCard>

{#if isDialogOpen && overview !== null}
  <MeaningDialog
    {controller}
    current={overview}
    onclose={() => (isDialogOpen = false)}
  />
{/if}
