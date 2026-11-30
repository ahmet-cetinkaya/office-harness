<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { onMount } from "svelte";
  import Button from "$shared/ui/button.svelte";
  import FailureMessage from "$shared/ui/failure-message.svelte";
  import {
    SWITCH_OFF_TEXT,
    SWITCH_ON_TEXT,
    WORKTREE_DEPENDENCIES_HELP_TEXT,
  } from "../models/worktree-dependencies";
  import type { WorktreeDependenciesController } from "../state/worktree-dependencies-controller";

  interface Props {
    controller: WorktreeDependenciesController;
  }

  let { controller }: Props = $props();

  const HEADING_ID = "worktree-dependencies-heading";
  const SAVED_TEXT = "Worktree dependencies was saved.";
  const HELP_ID = "worktree-dependencies-help";
  const ERROR_ID = "worktree-dependencies-error";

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

<section aria-labelledby={HEADING_ID} class="flex flex-col gap-4">
  <h3 id={HEADING_ID} class="text-lg font-semibold text-fg">
    Worktree dependencies
  </h3>
  {#if isOn === null && failure === null}
    <p role="status" class="text-mut">
      Loading the worktree dependencies setting.
    </p>
  {:else if isOn === null}
    <FailureMessage
      lead="The worktree dependencies setting did not load."
      message={failure ?? ""}
    />
  {:else}
    <form
      class="flex flex-col gap-4"
      oninput={() => (isSaved = false)}
      onsubmit={save}
    >
      <p id={HELP_ID} class="text-sm text-mut">
        {WORKTREE_DEPENDENCIES_HELP_TEXT}
      </p>
      <label class="flex items-start gap-3 text-sm text-fg">
        <input
          type="checkbox"
          role="switch"
          aria-describedby={failure === null
            ? HELP_ID
            : `${HELP_ID} ${ERROR_ID}`}
          class="mt-0.5 size-5 shrink-0 accent-pri focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-foc"
          bind:checked={isOn}
        />
        Worktree dependencies
      </label>
      <p class="text-sm text-fg">
        {isOn ? SWITCH_ON_TEXT : SWITCH_OFF_TEXT}
      </p>
      {#if failure !== null}
        <FailureMessage
          id={ERROR_ID}
          lead="Worktree dependencies was not saved."
          message={failure}
        />
      {/if}
      {#if isSaved}
        <p role="status" class="text-sm text-fg">{SAVED_TEXT}</p>
      {/if}
      <div>
        <Button type="submit" disabled={isSaving}>Save</Button>
      </div>
    </form>
  {/if}
</section>
