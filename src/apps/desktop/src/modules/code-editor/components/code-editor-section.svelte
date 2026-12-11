<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { onMount } from "svelte";
  import Button from "$shared/ui/button.svelte";
  import FailureMessage from "$shared/ui/failure-message.svelte";
  import SelectField from "$shared/ui/select-field.svelte";
  import SettingsCard from "$shared/ui/settings-card.svelte";
  import TextField from "$shared/ui/text-field.svelte";
  import { toCoreRequestError, type CoreClient } from "../../../core/api";
  import {
    choiceOf,
    CODE_EDITOR_HELP_TEXT,
    CUSTOM_CHOICE,
    EDITOR_CHOICES,
    programOf,
  } from "../models/code-editor";
  import { createCodeEditorService } from "../services/code-editor-service";

  interface Props {
    client: CoreClient;
  }

  let { client }: Props = $props();

  const HEADING_ID = "code-editor-heading";
  const SUMMARY = "The program that Open with editor runs.";
  const SAVED_TEXT = "Code editor was saved.";
  const HELP_ID = "code-editor-help";
  const ERROR_ID = "code-editor-error";
  const REQUEST_FAILED = "The office did not answer.";

  // The section mounts for one window, so the client is a first value.
  // svelte-ignore state_referenced_locally
  const service = createCodeEditorService(client);
  let choice = $state<string | null>(null);
  let customText = $state("");
  let failure = $state<string | null>(null);
  let isSaving = $state(false);
  let isSaved = $state(false);

  function describe(rejection: unknown): string {
    return toCoreRequestError(rejection).message || REQUEST_FAILED;
  }

  onMount(async () => {
    try {
      const program = await service.read();
      choice = choiceOf(program);
      if (choice === CUSTOM_CHOICE) customText = program;
    } catch (rejection) {
      failure = describe(rejection);
    }
  });

  async function save(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    if (choice === null) return;
    isSaving = true;
    try {
      await service.write(programOf(choice, customText));
      failure = null;
      isSaved = true;
    } catch (rejection) {
      failure = describe(rejection);
    }
    isSaving = false;
  }
</script>

<SettingsCard title="Code editor" headingId={HEADING_ID} summary={SUMMARY}>
  {#snippet details()}
    <p id={HELP_ID}>{CODE_EDITOR_HELP_TEXT}</p>
  {/snippet}
  {#if choice === null && failure === null}
    <p role="status" class="text-mut">Loading the code editor setting.</p>
  {:else if choice === null}
    <FailureMessage
      lead="The code editor setting did not load."
      message={failure ?? ""}
    />
  {:else}
    <form
      class="flex flex-col gap-3"
      oninput={() => (isSaved = false)}
      onchange={() => (isSaved = false)}
      onsubmit={save}
    >
      <SelectField
        label="Code editor"
        bind:value={choice}
        options={[...EDITOR_CHOICES]}
        errorId={failure === null ? undefined : ERROR_ID}
      />
      {#if choice === CUSTOM_CHOICE}
        <TextField
          label="Program"
          bind:value={customText}
          hint="A program name or a full path, without arguments."
          errorId={failure === null ? undefined : ERROR_ID}
          isMono
        />
      {/if}
      {#if failure !== null}
        <FailureMessage
          id={ERROR_ID}
          lead="Code editor was not saved."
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
