<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { onMount } from "svelte";
  import Button from "$shared/ui/button.svelte";
  import FailureMessage from "$shared/ui/failure-message.svelte";
  import {
    AGENTS_CHANGE_STRUCTURE_HELP_TEXT,
    AGENTS_CHANGE_STRUCTURE_OFF_TEXT,
    AGENTS_CHANGE_STRUCTURE_ON_TEXT,
  } from "../models/limits";
  import type { HoldController } from "../state/hold-controller";

  interface Props {
    controller: HoldController;
  }

  let { controller }: Props = $props();

  const HEADING_ID = "agent-structure-heading";
  const HELP_ID = "agent-structure-help";
  const ERROR_ID = "agent-structure-error";
  const SAVED_TEXT = "The structure setting was saved.";

  let isOn = $state<boolean | null>(null);
  let failure = $state<string | null>(null);
  let isSaving = $state(false);
  let isSaved = $state(false);

  onMount(async () => {
    try {
      isOn = await controller.readAgentsChangeStructure();
    } catch (rejection) {
      failure = controller.describeFailure(rejection);
    }
  });

  async function save(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    if (isOn === null) return;
    isSaving = true;
    failure = await controller.saveAgentsChangeStructure(isOn);
    isSaving = false;
    isSaved = failure === null;
  }
</script>

<section aria-labelledby={HEADING_ID} class="flex flex-col gap-3">
  <h3 id={HEADING_ID} class="text-[13px] font-semibold text-fg">
    Office structure changed by agents
  </h3>
  {#if isOn === null && failure === null}
    <p role="status" class="text-mut">Loading the structure setting.</p>
  {:else if isOn === null}
    <FailureMessage
      lead="The structure setting did not load."
      message={failure ?? ""}
    />
  {:else}
    <form
      class="flex flex-col gap-3"
      oninput={() => (isSaved = false)}
      onsubmit={save}
    >
      <p id={HELP_ID} class="text-ui text-mut">
        {AGENTS_CHANGE_STRUCTURE_HELP_TEXT}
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
        Agents may change the office structure
      </label>
      <p class="text-ui text-fg">
        {isOn
          ? AGENTS_CHANGE_STRUCTURE_ON_TEXT
          : AGENTS_CHANGE_STRUCTURE_OFF_TEXT}
      </p>
      {#if failure !== null}
        <FailureMessage
          id={ERROR_ID}
          lead="The structure setting was not saved."
          message={failure}
        />
      {/if}
      {#if isSaved}
        <p role="status" class="text-ui text-fg">{SAVED_TEXT}</p>
      {/if}
      <div>
        <Button type="submit" size="compact" disabled={isSaving}>
          Save structure setting
        </Button>
      </div>
    </form>
  {/if}
</section>
