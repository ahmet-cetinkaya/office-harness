<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { onMount } from "svelte";
  import Button from "$shared/ui/button.svelte";
  import FailureMessage from "$shared/ui/failure-message.svelte";
  import TextField from "$shared/ui/text-field.svelte";
  import {
    firstLimitProblem,
    LIMIT_MAX,
    LIMIT_MIN,
    LIMIT_SETTINGS,
    SCHEDULE_SETTINGS,
    STRUCTURE_SETTINGS,
    TEMP_SETTINGS,
  } from "../models/limits";
  import type { HoldController } from "../state/hold-controller";

  interface Props {
    controller: HoldController;
  }

  let { controller }: Props = $props();

  const HEADING_ID = "limits-heading";
  const ERROR_ID = "limits-error";
  const SAVED_TEXT = "The limits were saved.";

  let values = $state<Record<string, string> | null>(null);
  let failure = $state<string | null>(null);
  /** The limit whose value the client refused, so its field points at the error. */
  let invalidKey = $state<string | null>(null);
  let isSaving = $state(false);
  let isSaved = $state(false);

  onMount(async () => {
    try {
      values = await controller.readLimits();
    } catch (rejection) {
      failure = controller.describeFailure(rejection);
    }
  });

  async function save(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    if (values === null) return;
    const refused = firstLimitProblem(values);
    invalidKey = refused?.limit.key ?? null;
    if (refused !== null) {
      failure = `${refused.limit.label}: ${refused.problem}`;
      return;
    }
    isSaving = true;
    failure = await controller.saveLimits(values);
    isSaving = false;
    isSaved = failure === null;
  }
</script>

<section aria-labelledby={HEADING_ID} class="flex flex-col gap-3">
  <h3 id={HEADING_ID} class="text-[13px] font-semibold text-fg">Limits</h3>
  {#if values === null && failure === null}
    <p role="status" class="text-mut">Loading the limits.</p>
  {:else if values === null}
    <FailureMessage lead="The limits did not load." message={failure ?? ""} />
  {:else}
    <form
      class="flex max-w-xl flex-col gap-4 [&_input]:w-28"
      oninput={() => (isSaved = false)}
      onsubmit={save}
    >
      <p class="text-ui text-mut">
        Each limit counts the actions of agents within 60 seconds.
      </p>
      <div class="grid gap-x-4 gap-y-3 sm:grid-cols-2">
        {#each LIMIT_SETTINGS as limit (limit.key)}
          <TextField
            label={limit.label}
            hint={`Default ${limit.defaultValue}. A whole number from ${LIMIT_MIN} to ${LIMIT_MAX}.`}
            errorId={invalidKey === limit.key ? ERROR_ID : undefined}
            bind:value={values[limit.key]}
          />
        {/each}
      </div>
      <h4 class="text-[13px] font-semibold text-fg">Temporary agents</h4>
      <div class="grid gap-x-4 gap-y-3 sm:grid-cols-2">
        {#each TEMP_SETTINGS as setting (setting.key)}
          <TextField
            label={setting.label}
            hint={`Default ${setting.defaultValue}. A whole number from ${setting.min} to ${setting.max}.`}
            errorId={invalidKey === setting.key ? ERROR_ID : undefined}
            bind:value={values[setting.key]}
          />
        {/each}
      </div>
      <h4 class="text-[13px] font-semibold text-fg">Schedules</h4>
      <div class="grid gap-x-4 gap-y-3 sm:grid-cols-2">
        {#each SCHEDULE_SETTINGS as setting (setting.key)}
          <TextField
            label={setting.label}
            hint={`Default ${setting.defaultValue}. A whole number from ${setting.min} to ${setting.max}.`}
            errorId={invalidKey === setting.key ? ERROR_ID : undefined}
            bind:value={values[setting.key]}
          />
        {/each}
      </div>
      <h4 class="text-[13px] font-semibold text-fg">Office structure</h4>
      <div class="grid gap-x-4 gap-y-3 sm:grid-cols-2">
        {#each STRUCTURE_SETTINGS as setting (setting.key)}
          <TextField
            label={setting.label}
            hint={`Default ${setting.defaultValue}. A whole number from ${setting.min} to ${setting.max}.`}
            errorId={invalidKey === setting.key ? ERROR_ID : undefined}
            bind:value={values[setting.key]}
          />
        {/each}
      </div>
      {#if failure !== null}
        <FailureMessage
          id={ERROR_ID}
          lead="The limits were not saved."
          message={failure}
        />
      {/if}
      {#if isSaved}
        <p role="status" class="text-ui text-fg">{SAVED_TEXT}</p>
      {/if}
      <div>
        <Button type="submit" size="compact" disabled={isSaving}>
          Save limits
        </Button>
      </div>
    </form>
  {/if}
</section>
