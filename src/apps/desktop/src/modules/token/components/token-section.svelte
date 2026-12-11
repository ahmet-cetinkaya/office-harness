<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { onMount, tick } from "svelte";
  import Button from "$shared/ui/button.svelte";
  import Dialog from "$shared/ui/dialog.svelte";
  import DialogFooter from "$shared/ui/dialog-footer.svelte";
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
  let cancelButton = $state<HTMLButtonElement | null>(null);
  // The result is set a tick after mount: the reconnect mounts this section
  // again, and a status region mounted with its text is not announced.
  let isStatusRegionMounted = $state(false);

  onMount(() => {
    const unsubscribe = controller.subscribe((next) => (snapshot = next));
    void tick().then(() => (isStatusRegionMounted = true));
    // A result already there at mount was shown here after the reconnect, so
    // a later visit to Settings does not show it again.
    const isResultShownHere = controller.snapshot.isRegenerated;
    return () => {
      unsubscribe();
      if (isResultShownHere) controller.dismissResult();
    };
  });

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
    {isStatusRegionMounted && snapshot.isRegenerated ? REGENERATED_TEXT : ""}
  </p>
  {#if snapshot.failure !== null}
    <FailureMessage lead={REGENERATE_FAILED_LEAD} message={snapshot.failure} />
  {/if}
</SettingsCard>

{#if isAsking}
  <Dialog
    title={REGENERATE_QUESTION}
    onclose={() => (isAsking = false)}
    initialFocus={cancelButton}
  >
    <p class="text-mut">{REGENERATE_CONSEQUENCE} Press Escape to cancel.</p>
    <DialogFooter>
      <Button variant="danger" onclick={confirm}>Regenerate token</Button>
      <Button
        variant="secondary"
        bind:element={cancelButton}
        onclick={() => (isAsking = false)}
      >
        Cancel
      </Button>
    </DialogFooter>
  </Dialog>
{/if}
