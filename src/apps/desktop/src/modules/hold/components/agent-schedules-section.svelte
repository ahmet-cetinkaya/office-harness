<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { onMount } from "svelte";
  import Button from "$shared/ui/button.svelte";
  import FailureMessage from "$shared/ui/failure-message.svelte";
  import {
    AGENTS_MANAGE_SCHEDULES_HELP_TEXT,
    AGENTS_MANAGE_SCHEDULES_OFF_TEXT,
    AGENTS_MANAGE_SCHEDULES_ON_TEXT,
  } from "../models/limits";
  import type { HoldController } from "../state/hold-controller";

  interface Props {
    controller: HoldController;
  }

  let { controller }: Props = $props();

  const HEADING_ID = "agent-schedules-heading";
  const HELP_ID = "agent-schedules-help";
  const ERROR_ID = "agent-schedules-error";
  const SAVED_TEXT = "The schedule setting was saved.";

  let isOn = $state<boolean | null>(null);
  let failure = $state<string | null>(null);
  let isSaving = $state(false);
  let isSaved = $state(false);

  onMount(async () => {
    try {
      isOn = await controller.readAgentsManageSchedules();
    } catch (rejection) {
      failure = controller.describeFailure(rejection);
    }
  });

  async function save(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    if (isOn === null) return;
    isSaving = true;
    failure = await controller.saveAgentsManageSchedules(isOn);
    isSaving = false;
    isSaved = failure === null;
  }
</script>

<section aria-labelledby={HEADING_ID} class="flex flex-col gap-3">
  <h3 id={HEADING_ID} class="text-[13px] font-semibold text-fg">
    Schedules made by agents
  </h3>
  {#if isOn === null && failure === null}
    <p role="status" class="text-mut">Loading the schedule setting.</p>
  {:else if isOn === null}
    <FailureMessage
      lead="The schedule setting did not load."
      message={failure ?? ""}
    />
  {:else}
    <form
      class="flex flex-col gap-3"
      oninput={() => (isSaved = false)}
      onsubmit={save}
    >
      <p id={HELP_ID} class="text-ui text-mut">
        {AGENTS_MANAGE_SCHEDULES_HELP_TEXT}
      </p>
      <label class="flex items-start gap-3 text-ui text-fg">
        <input
          type="checkbox"
          role="switch"
          aria-describedby={failure === null
            ? HELP_ID
            : `${HELP_ID} ${ERROR_ID}`}
          class="mt-0.5 size-5 shrink-0 accent-pri"
          bind:checked={isOn}
        />
        Agents may manage schedules
      </label>
      <p class="text-ui text-fg">
        {isOn
          ? AGENTS_MANAGE_SCHEDULES_ON_TEXT
          : AGENTS_MANAGE_SCHEDULES_OFF_TEXT}
      </p>
      {#if failure !== null}
        <FailureMessage
          id={ERROR_ID}
          lead="The schedule setting was not saved."
          message={failure}
        />
      {/if}
      {#if isSaved}
        <p role="status" class="text-ui text-fg">{SAVED_TEXT}</p>
      {/if}
      <div>
        <Button type="submit" size="compact" disabled={isSaving}>
          Save schedule setting
        </Button>
      </div>
    </form>
  {/if}
</section>
