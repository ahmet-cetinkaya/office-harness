<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { onMount } from "svelte";
  import Button from "$shared/ui/button.svelte";
  import FailureMessage from "$shared/ui/failure-message.svelte";
  import SettingsCard from "$shared/ui/settings-card.svelte";
  import SwitchField from "$shared/ui/switch-field.svelte";
  import TextField from "$shared/ui/text-field.svelte";
  import {
    IDLE_MINUTES_MAX,
    IDLE_MINUTES_MIN,
    IDLE_SLEEP_HELP_TEXT,
    type IdleSleepForm,
  } from "../models/sleep";
  import type { SleepController } from "../state/sleep-controller";

  interface Props {
    controller: SleepController;
  }

  let { controller }: Props = $props();

  const HEADING_ID = "idle-sleep-heading";
  const ERROR_ID = "idle-sleep-error";
  const SUMMARY =
    "Put an agent to sleep when it stays idle; Wake continues its session.";
  const SAVED_TEXT = "Idle sleep was saved.";

  let form = $state<IdleSleepForm | null>(null);
  let failure = $state<string | null>(null);
  let isSaving = $state(false);
  let isSaved = $state(false);

  onMount(async () => {
    try {
      form = await controller.readForm();
    } catch (rejection) {
      failure = controller.describeFailure(rejection);
    }
  });

  async function save(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    if (form === null) return;
    isSaving = true;
    failure = await controller.saveForm(form);
    isSaving = false;
    isSaved = failure === null;
  }
</script>

<SettingsCard title="Idle sleep" headingId={HEADING_ID} summary={SUMMARY}>
  {#snippet details()}
    <p>{IDLE_SLEEP_HELP_TEXT}</p>
  {/snippet}
  {#if form === null && failure === null}
    <p role="status" class="text-mut">Loading the idle sleep setting.</p>
  {:else if form === null}
    <FailureMessage
      lead="The idle sleep setting did not load."
      message={failure ?? ""}
    />
  {:else}
    <form
      class="flex flex-col gap-3"
      oninput={() => (isSaved = false)}
      onsubmit={save}
    >
      <SwitchField label="Put idle agents to sleep" bind:checked={form.isOn} />
      {#if form.isOn}
        <TextField
          label="Idle time in minutes"
          hint={`A whole number of minutes from ${IDLE_MINUTES_MIN} to ${IDLE_MINUTES_MAX}.`}
          errorId={failure === null ? undefined : ERROR_ID}
          bind:value={form.minutes}
        />
      {/if}
      {#if failure !== null}
        <FailureMessage
          id={ERROR_ID}
          lead="Idle sleep was not saved."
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
