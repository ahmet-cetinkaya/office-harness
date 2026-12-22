<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import Button from "$shared/ui/button.svelte";
  import DialogFooter from "$shared/ui/dialog-footer.svelte";
  import type { SetupStep } from "../models/setup-state";
  import { CREATING_TEXT } from "../models/setup-texts";
  import {
    isCliReady,
    type SetupController,
    type SetupSnapshot,
  } from "../state/setup-controller";

  interface Props {
    controller: SetupController;
    snapshot: SetupSnapshot;
    step: SetupStep;
  }

  let { controller, snapshot, step }: Props = $props();

  const isNextOff = $derived(
    snapshot.isCreating || (step === "cli" && !isCliReady(snapshot)),
  );
</script>

<DialogFooter>
  {#if step === "welcome"}
    <Button onclick={controller.start}>Start setup</Button>
  {:else}
    <Button
      variant="secondary"
      disabled={snapshot.isCreating}
      onclick={controller.back}
    >
      Back
    </Button>
    {#if step === "done"}
      <Button onclick={() => void controller.finish()}>
        Open the Office view
      </Button>
    {:else}
      <Button type="submit" disabled={isNextOff}>
        {snapshot.isCreating ? CREATING_TEXT : "Next"}
      </Button>
    {/if}
    {#if step === "project"}
      <Button
        variant="secondary"
        disabled={snapshot.isCreating}
        onclick={controller.skipStep}
      >
        Skip this step
      </Button>
    {/if}
  {/if}
  <Button variant="secondary" onclick={() => void controller.skipSetup()}>
    Skip setup
  </Button>
</DialogFooter>
