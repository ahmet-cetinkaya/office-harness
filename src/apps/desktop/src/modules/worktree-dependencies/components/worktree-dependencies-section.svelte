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
    WORKTREE_DEPENDENCIES_HELP_TEXT,
  } from "../models/worktree-dependencies";
  import type { WorktreeDependenciesController } from "../state/worktree-dependencies-controller";

  interface Props {
    controller: WorktreeDependenciesController;
  }

  let { controller }: Props = $props();

  const HEADING_ID = "worktree-dependencies-heading";
  const SUMMARY =
    "New own worktrees share the installed packages of the checkout.";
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

<SettingsCard
  title="Worktree dependencies"
  headingId={HEADING_ID}
  summary={SUMMARY}
>
  {#snippet details()}
    <p id={HELP_ID}>{WORKTREE_DEPENDENCIES_HELP_TEXT}</p>
  {/snippet}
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
      class="flex flex-col gap-3"
      oninput={() => (isSaved = false)}
      onsubmit={save}
    >
      <SwitchField
        label="Worktree dependencies"
        describedby={failure === null ? HELP_ID : `${HELP_ID} ${ERROR_ID}`}
        bind:checked={isOn}
      />
      <p class="text-ui text-mut">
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
        <p role="status" class="text-ui text-fg">{SAVED_TEXT}</p>
      {/if}
      <div class="flex justify-end">
        <Button type="submit" size="compact" disabled={isSaving}>Save</Button>
      </div>
    </form>
  {/if}
</SettingsCard>
