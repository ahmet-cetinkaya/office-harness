<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { onMount } from "svelte";
  import Button from "$shared/ui/button.svelte";
  import FailureMessage from "$shared/ui/failure-message.svelte";
  import SelectField from "$shared/ui/select-field.svelte";
  import SettingsCard from "$shared/ui/settings-card.svelte";
  import { toCoreRequestError, type CoreClient } from "../../../core/api";
  import {
    LANGUAGE_CHOICES,
    languageOf,
    listedTagOf,
    NO_LANGUAGE,
  } from "../models/agent-languages";
  import { createAgentLanguageService } from "../services/agent-language-service";

  interface Props {
    client: CoreClient;
  }

  let { client }: Props = $props();

  const HEADING_ID = "agent-language-heading";
  const ERROR_ID = "agent-language-error";
  const SUMMARY = "The language that agents use when they talk to you.";
  const LOADING_TEXT = "Loading the agent language.";
  const NOT_LISTED_TEXT =
    "Your system language is not in the list, so agents get no language. Pick one.";
  const UPDATE_NOTE =
    "Each running agent gets a briefing update, which takes one turn of it.";
  const NOT_SAVED_TEXT = "Not saved yet.";
  const SAVED_TEXT = "The agent language was saved.";
  const REQUEST_FAILED = "The office did not answer.";

  // The section mounts for one window, so the client is a first value.
  // svelte-ignore state_referenced_locally
  const service = createAgentLanguageService(client);
  let savedChoice = $state<string | null>(null);
  let choice = $state(NO_LANGUAGE);
  let systemLanguage = $state(NO_LANGUAGE);
  let failure = $state<string | null>(null);
  let isSaving = $state(false);
  let isSaved = $state(false);

  const languageInUse = $derived(
    languageOf(
      savedChoice === NO_LANGUAGE ? systemLanguage : (savedChoice ?? ""),
    ),
  );

  const saveState = $derived.by(() => {
    if (choice !== savedChoice) return NOT_SAVED_TEXT;
    return isSaved ? SAVED_TEXT : "";
  });

  function describe(rejection: unknown): string {
    return toCoreRequestError(rejection).message || REQUEST_FAILED;
  }

  onMount(async () => {
    try {
      // The report of this window may still be on its way to the office, so
      // what the window knows comes before the stored value.
      systemLanguage =
        listedTagOf(navigator.language) ?? (await service.readSystemLanguage());
      choice = await service.readChoice();
      savedChoice = choice;
    } catch (rejection) {
      failure = describe(rejection);
    }
  });

  async function save(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    const picked = choice;
    isSaving = true;
    try {
      await service.writeChoice(picked);
      savedChoice = picked;
      failure = null;
      isSaved = true;
    } catch (rejection) {
      failure = describe(rejection);
    }
    isSaving = false;
  }
</script>

<SettingsCard title="Agent language" headingId={HEADING_ID} summary={SUMMARY}>
  {#if savedChoice === null && failure === null}
    <p role="status" class="text-mut">{LOADING_TEXT}</p>
  {:else if savedChoice === null}
    <FailureMessage
      lead="The agent language did not load."
      message={failure ?? ""}
    />
  {:else}
    <form class="flex flex-col gap-3" onsubmit={save}>
      <SelectField
        label="Agent language"
        bind:value={choice}
        options={[...LANGUAGE_CHOICES]}
        onchange={() => (isSaved = false)}
        errorId={failure === null ? undefined : ERROR_ID}
      />
      <p class="text-ui text-fg">
        {#if languageInUse === undefined}
          {NOT_LISTED_TEXT}
        {:else}
          Agents talk to you in {languageInUse.englishName}.
        {/if}
      </p>
      <p class="text-xs text-mut">{UPDATE_NOTE}</p>
      {#if failure !== null}
        <FailureMessage
          id={ERROR_ID}
          lead="The agent language was not saved."
          message={failure}
        />
      {/if}
      <div class="flex items-center justify-end gap-3">
        <p role="status" class="text-ui text-fg">{saveState}</p>
        <Button
          type="submit"
          size="compact"
          disabled={isSaving || choice === savedChoice}>Save</Button
        >
      </div>
    </form>
  {/if}
</SettingsCard>
