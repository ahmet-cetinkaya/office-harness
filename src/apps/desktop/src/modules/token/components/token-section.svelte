<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { onMount } from "svelte";
  import Button from "$shared/ui/button.svelte";
  import Dialog from "$shared/ui/dialog.svelte";
  import FailureMessage from "$shared/ui/failure-message.svelte";
  import SettingsCard from "$shared/ui/settings-card.svelte";
  import {
    REGENERATE_CONSEQUENCE,
    REGENERATE_FAILED_LEAD,
    REGENERATE_QUESTION,
    REGENERATE_SUMMARY,
    REGENERATED_TEXT,
  } from "../models/token";
  import {
    INITIAL_TOKEN,
    type TokenController,
  } from "../state/token-controller";

  interface Props {
    controller: TokenController;
  }

  let { controller }: Props = $props();

  const HEADING_ID = "token-heading";

  let snapshot = $state(INITIAL_TOKEN);
  let isAsking = $state(false);
  let confirmButton = $state<HTMLButtonElement | null>(null);

  onMount(() => controller.subscribe((next) => (snapshot = next)));

  function confirm(): void {
    isAsking = false;
    void controller.regenerate();
  }
</script>

<SettingsCard
  title="Office token"
  headingId={HEADING_ID}
  summary={REGENERATE_SUMMARY}
>
  <div>
    <Button
      variant="secondary"
      disabled={snapshot.isRegenerating}
      onclick={() => (isAsking = true)}>Regenerate token…</Button
    >
  </div>
  <!-- Always in the page, so that a screen reader hears the result. -->
  <p role="status" class="text-ui text-fg">
    {snapshot.isRegenerated ? REGENERATED_TEXT : ""}
  </p>
  {#if snapshot.failure !== null}
    <FailureMessage lead={REGENERATE_FAILED_LEAD} message={snapshot.failure} />
  {/if}
</SettingsCard>

{#if isAsking}
  <Dialog
    title={REGENERATE_QUESTION}
    onclose={() => (isAsking = false)}
    initialFocus={confirmButton}
  >
    <p class="text-mut">{REGENERATE_CONSEQUENCE} Press Escape to cancel.</p>
    <div class="flex flex-wrap gap-3">
      <Button variant="danger" bind:element={confirmButton} onclick={confirm}>
        Regenerate token
      </Button>
      <Button variant="secondary" onclick={() => (isAsking = false)}>
        Cancel
      </Button>
    </div>
  </Dialog>
{/if}
