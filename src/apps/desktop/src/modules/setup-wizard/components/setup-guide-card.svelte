<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { untrack } from "svelte";
  import Button from "$shared/ui/button.svelte";
  import FailureMessage from "$shared/ui/failure-message.svelte";
  import SettingsCard from "$shared/ui/settings-card.svelte";
  import { setupStateText } from "../models/setup-steps";
  import { CARD_ACTIONS } from "../models/setup-texts";
  import type { SetupController } from "../state/setup-controller";

  interface Props {
    controller: SetupController;
  }

  let { controller }: Props = $props();

  const HEADING_ID = "setup-guide-heading";
  const SUMMARY =
    "The first steps of an office: the command line program, the CEO, a project, and the look.";

  let snapshot = $state.raw(untrack(() => controller.snapshot));
  $effect(() => controller.subscribe((next) => (snapshot = next)));
</script>

<SettingsCard title="Setup guide" headingId={HEADING_ID} summary={SUMMARY}>
  {#if snapshot.state !== null}
    <div class="flex flex-wrap items-center justify-between gap-3">
      <p class="text-ui text-fg">{setupStateText(snapshot.state)}</p>
      <Button
        variant="secondary"
        size="compact"
        onclick={controller.openFromCard}
      >
        {CARD_ACTIONS[snapshot.state.status]}
      </Button>
    </div>
  {:else if snapshot.loadFailure !== null}
    <FailureMessage
      lead="The setup state did not load."
      message={snapshot.loadFailure}
    />
    <div class="flex justify-end">
      <Button size="compact" onclick={() => void controller.connect()}>
        Try again
      </Button>
    </div>
  {:else}
    <p role="status" class="text-mut">Loading the setup state.</p>
  {/if}
</SettingsCard>
