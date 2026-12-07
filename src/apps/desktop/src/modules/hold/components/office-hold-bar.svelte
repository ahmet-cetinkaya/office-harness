<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import Button from "$shared/ui/button.svelte";
  import FailureMessage from "$shared/ui/failure-message.svelte";
  import { OFFICE_ON_HOLD_TEXT } from "../models/hold";
  import type { FailureText, HoldController } from "../state/hold-controller";
  import OfficeRecordDialog from "./office-record-dialog.svelte";

  interface Props {
    controller: HoldController;
    isOfficeHeld: boolean;
    /** The server's refusal of the last hold or release, or null. */
    failure: FailureText;
    /** True while a hold or release waits for the server. */
    isPending: boolean;
    ontoggle: () => void;
  }

  let { controller, isOfficeHeld, failure, isPending, ontoggle }: Props =
    $props();

  let isShowingRecord = $state(false);
</script>

<section aria-label="Office hold" class="flex flex-col gap-2">
  <div class="flex flex-wrap items-center gap-3">
    {#if isOfficeHeld}
      <p
        class="inline-flex min-h-6 items-center gap-2 rounded-md border border-acc bg-card px-3 text-ui font-semibold text-acc"
      >
        <span aria-hidden="true" class="size-2 rounded-full bg-acc"></span>
        {OFFICE_ON_HOLD_TEXT}
      </p>
    {/if}
    <Button
      variant="secondary"
      size="compact"
      disabled={isPending}
      onclick={ontoggle}
    >
      {isOfficeHeld ? "Release office" : "Hold office"}
    </Button>
    <Button
      variant="secondary"
      size="compact"
      onclick={() => (isShowingRecord = true)}
    >
      Office record
    </Button>
  </div>
  {#if failure !== null}
    <FailureMessage lead="The hold did not change." message={failure} />
  {/if}
</section>

{#if isShowingRecord}
  <OfficeRecordDialog {controller} onclose={() => (isShowingRecord = false)} />
{/if}
