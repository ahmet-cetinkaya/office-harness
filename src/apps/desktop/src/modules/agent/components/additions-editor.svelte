<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import Button from "$shared/ui/button.svelte";
  import FailureMessage from "$shared/ui/failure-message.svelte";
  import TextField from "$shared/ui/text-field.svelte";
  import type { Additions, AdditionsView } from "../models/agent";
  import {
    environmentLineText,
    formatEnvironment,
    formatFlags,
    parseEnvironment,
    parseFlags,
    parseStartupPrompt,
  } from "../services/additions-text";
  import type { FailureText } from "../state/office-controller";

  interface Props {
    additions: AdditionsView;
    isRunning: boolean;
    isBusy: boolean;
    onsave: (additions: Additions) => Promise<FailureText>;
    /** True while the fields differ from the saved values. */
    isDirty?: boolean;
  }

  let {
    additions,
    isRunning,
    isBusy,
    onsave,
    isDirty = $bindable(false),
  }: Props = $props();

  const hasAdditions = (view: AdditionsView): boolean =>
    view.flags.length > 0 ||
    view.env.length > 0 ||
    view.startup_prompt !== null;

  // Open at the start when something is saved, so that the saved values and
  // the next-session note show; the person's own toggling wins afterwards.
  // svelte-ignore state_referenced_locally
  let isOpen = $state(hasAdditions(additions));
  let flagsText = $state("");
  let environmentText = $state("");
  let promptText = $state("");
  let failure = $state<FailureText>(null);
  let isSaved = $state(false);

  // The saved values replace the draft: after this client's own save, and when
  // another client saves (the additions-changed event), so that the last save
  // wins and the editor shows what is stored.
  $effect(() => {
    flagsText = formatFlags(additions.flags);
    environmentText = formatEnvironment(additions.env);
    promptText = additions.startup_prompt ?? "";
  });

  $effect(() => {
    isDirty =
      flagsText !== formatFlags(additions.flags) ||
      environmentText !== formatEnvironment(additions.env) ||
      promptText !== (additions.startup_prompt ?? "");
  });

  async function save(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    isSaved = false;
    const environment = parseEnvironment(environmentText);
    if (!environment.ok) {
      failure = environment.message;
      return;
    }
    failure = await onsave({
      flags: parseFlags(flagsText),
      env: environment.entries,
      startup_prompt: parseStartupPrompt(promptText),
    });
    isSaved = failure === null;
  }
</script>

<h3 class="text-[13px] font-semibold text-fg">Office additions</h3>
<form aria-label="Office additions" onsubmit={save}>
  <details bind:open={isOpen} class="rounded-md border border-hair">
    <summary
      class="min-h-7 cursor-pointer px-3 py-1 text-ui font-medium text-fg"
    >
      Edit additions
    </summary>
    <div class="flex flex-col gap-4 border-t border-hair p-3">
      <p class="text-ui text-mut">
        office-harness adds these when it starts this agent. It never writes the
        CLI's own configuration files.
      </p>
      {#if isRunning}
        <p
          role="status"
          class="rounded-md border border-hair bg-s1 p-3 text-ui text-fg"
        >
          <strong>Applies to the next session.</strong>
          The running session keeps the values it started with. A change that you
          save takes effect when the next session starts.
        </p>
      {/if}
      <TextField
        label="Flags"
        hint="One argument for each line. A flag and its value are two lines."
        isMultiline
        bind:value={flagsText}
      />
      {#if additions.env.length > 0}
        <section aria-labelledby="saved-environment-heading">
          <h4
            id="saved-environment-heading"
            class="text-ui font-medium text-fg"
          >
            Saved environment variables
          </h4>
          <ul class="text-ui text-fg">
            <!-- Keyed by position: the office keeps two variables with one name. -->
            {#each additions.env as entry, position (position)}
              <li class="break-all whitespace-pre-wrap">
                {environmentLineText(entry)}
              </li>
            {/each}
          </ul>
        </section>
      {/if}
      <TextField
        label="Environment variables"
        hint="One NAME=value for each line. A bare NAME has no value: the CLI does not get it, so the login environment's value stays."
        isMultiline
        bind:value={environmentText}
      />
      <TextField
        label="Startup prompt"
        hint="Pasted into the terminal after the first output of a new session. It is never submitted for you."
        isMultiline
        bind:value={promptText}
      />
      {#if failure !== null}
        <FailureMessage
          lead="The additions were not saved."
          message={failure}
        />
      {/if}
      <div class="flex flex-wrap items-center gap-3">
        <Button size="compact" type="submit" disabled={isBusy}
          >Save additions</Button
        >
        {#if isSaved}
          <p role="status" class="text-ui text-fg">Additions saved.</p>
        {/if}
      </div>
    </div>
  </details>
</form>
