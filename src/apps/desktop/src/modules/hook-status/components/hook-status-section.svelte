<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { onMount } from "svelte";
  import Button from "$shared/ui/button.svelte";
  import FailureMessage from "$shared/ui/failure-message.svelte";
  import SettingsCard from "$shared/ui/settings-card.svelte";
  import SwitchField from "$shared/ui/switch-field.svelte";
  import {
    SWITCH_OFF_TEXT,
    SWITCH_ON_TEXT,
    HOOK_STATUS_HELP_TEXT,
  } from "../models/hook-status";
  import type { HookStatusController } from "../state/hook-status-controller";

  interface Props {
    controller: HookStatusController;
  }

  let { controller }: Props = $props();

  const HEADING_ID = "hook-status-heading";
  const SUMMARY =
    "Claude agents report their status to the office through hooks.";
  const SAVED_TEXT = "Status from CLI hooks was saved.";
  const HELP_ID = "hook-status-help";
  const ERROR_ID = "hook-status-error";

  let isOn = $state<boolean | null>(null);
  let failure = $state<string | null>(null);
  let isSaving = $state(false);
  let isSaved = $state(false);

  onMount(async () => {
    try {
      isOn = await controller.readIsOn();
    } catch (rejection) {
      failure = controller.describeFailure(rejection);
    }
  });

  async function save(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    if (isOn === null) return;
    isSaving = true;
    failure = await controller.save(isOn);
    isSaving = false;
    isSaved = failure === null;
  }
</script>

<SettingsCard
  title="Status from CLI hooks"
  headingId={HEADING_ID}
  summary={SUMMARY}
>
  {#snippet details()}
    <p id={HELP_ID}>{HOOK_STATUS_HELP_TEXT}</p>
  {/snippet}
  {#if isOn === null && failure === null}
    <p role="status" class="text-mut">Loading the status setting.</p>
  {:else if isOn === null}
    <FailureMessage
      lead="The status setting did not load."
      message={failure ?? ""}
    />
  {:else}
    <form
      class="flex flex-col gap-3"
      oninput={() => (isSaved = false)}
      onsubmit={save}
    >
      <SwitchField
        label="Status from CLI hooks"
        describedby={failure === null ? HELP_ID : `${HELP_ID} ${ERROR_ID}`}
        bind:checked={isOn}
      />
      <p class="text-ui text-mut">
        {isOn ? SWITCH_ON_TEXT : SWITCH_OFF_TEXT}
      </p>
      {#if failure !== null}
        <FailureMessage
          id={ERROR_ID}
          lead="Status from CLI hooks was not saved."
          message={failure}
        />
      {/if}
      {#if isSaved}
        <p role="status" class="text-ui text-fg">{SAVED_TEXT}</p>
      {/if}
      <div class="flex justify-end">
        <Button type="submit" size="compact" disabled={isSaving}>Save</Button>
      </div>
    </form>
  {/if}
</SettingsCard>
