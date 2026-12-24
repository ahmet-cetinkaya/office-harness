<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { FIELD_CLASS } from "$shared/ui/field-class";
  import SelectField from "$shared/ui/select-field.svelte";
  import type { EnvironmentEntry } from "../models/agent";
  import {
    argumentsOf,
    COMMAND_PRESETS,
    composeCommand,
    isPlainShell,
    presetById,
    presetOfCommand,
  } from "../models/command-preset";
  import { PRESET_CHANGED_TEXT } from "../models/model-field-texts";
  import { withoutModelChoice } from "../models/model-options";
  import ModelChoiceFields from "./model-choice-fields.svelte";

  interface Props {
    /** The full command, program included. */
    value: string;
    /** Leads each label where one form holds more than one command. */
    title?: string;
    /** Replaces the hint of the field. */
    hint?: string;
    /** The id of the message that refuses the command, when it does. */
    errorId?: string;
    hasModelFields?: boolean;
    /** The flags and the variables of the office additions, where there are. */
    flags?: readonly string[];
    environment?: readonly EnvironmentEntry[];
    /** The agent of the form, when it exists already. */
    agentId?: string;
  }

  let {
    value = $bindable(),
    title,
    hint,
    errorId,
    hasModelFields = true,
    flags,
    environment,
    agentId,
  }: Props = $props();

  const CUSTOM_HINT = "The CLI program and its fixed arguments.";
  const SHELL_HINT =
    "This program is a shell. It runs every message that the office types as a command, also a sentence.";
  const presetOptions = COMMAND_PRESETS.map((preset) => ({
    value: preset.id,
    label: preset.label,
  }));
  const id = $props.id();
  const programId = `${id}-program`;
  const hintId = `${id}-hint`;

  let presetId = $state(presetOfCommand(value).id);
  let argumentsText = $state(argumentsOf(value));
  /** The last command of this field, to tell a change from outside. */
  let ownValue = value;
  let isChoiceReset = $state(false);
  const program = $derived(presetById(presetId).program);
  const shownHint = $derived(
    hint ??
      (program === null
        ? CUSTOM_HINT
        : `The program stays ${program}. Add arguments and flags after it.`),
  );
  const refusalIds = $derived(errorId === undefined ? "" : ` ${errorId}`);

  // A discard, or a change in another window, brings another command.
  $effect.pre(() => {
    if (value === ownValue) return;
    ownValue = value;
    presetId = presetOfCommand(value).id;
    argumentsText = argumentsOf(value);
    isChoiceReset = false;
  });

  function labelOf(name: string): string {
    return title === undefined ? name : `${title}: ${name.toLowerCase()}`;
  }

  function write(command: string): void {
    ownValue = command;
    value = command;
  }

  // Custom keeps the whole text; a preset puts its own program first and
  // keeps the arguments, but not the model and the level of another program
  // (0047/FR-004).
  function choosePreset(nextId: string): void {
    const nextProgram = presetById(nextId).program;
    const kept = argumentsOf(value);
    const next = program === null ? kept : withoutModelChoice(program, kept);
    presetId = nextId;
    isChoiceReset = nextProgram !== null && next !== kept;
    if (nextProgram === null) return;
    argumentsText = next;
    write(composeCommand(nextProgram, next));
  }

  function changeArguments(text: string): void {
    argumentsText = text;
    isChoiceReset = false;
    if (program !== null) write(composeCommand(program, text));
  }
</script>

<div class="flex flex-col gap-1">
  <label for={id} class="text-ui font-semibold text-fg"
    >{labelOf("Command")}</label
  >
  {#if program === null}
    <input
      {id}
      bind:value={() => value, write}
      type="text"
      autocomplete="off"
      spellcheck="false"
      aria-describedby={`${hintId}${refusalIds}`}
      aria-invalid={errorId === undefined ? undefined : "true"}
      class={`${FIELD_CLASS} font-mono`}
    />
  {:else}
    <div class={`${FIELD_CLASS} flex items-center gap-2 px-0 py-0 font-mono`}>
      <span
        id={programId}
        class="self-stretch content-center rounded-l-md border-r border-line bg-s2 px-2.5 text-fg select-none"
        >{program}</span
      >
      <input
        {id}
        bind:value={() => argumentsText, changeArguments}
        type="text"
        autocomplete="off"
        spellcheck="false"
        placeholder="arguments and flags"
        aria-describedby={`${programId} ${hintId}${refusalIds}`}
        aria-invalid={errorId === undefined ? undefined : "true"}
        class="min-w-0 flex-1 self-stretch rounded-r-md bg-transparent pr-2.5"
      />
    </div>
  {/if}
  <p id={hintId} class="text-xs text-mut">
    {isPlainShell(value) ? `${shownHint} ${SHELL_HINT}` : shownHint}
  </p>
</div>
<SelectField
  label={labelOf("Command preset")}
  options={presetOptions}
  bind:value={() => presetId, choosePreset}
/>
{#if hasModelFields && program !== null}
  <ModelChoiceFields
    {program}
    bind:argumentsText={() => argumentsText, changeArguments}
    modelLabel={labelOf("Model")}
    levelLabel={labelOf("Thinking level")}
    {flags}
    {environment}
    {agentId}
  />
{/if}
<!-- The live region stays in the page, so that its text is announced. -->
<p
  role="status"
  class={isChoiceReset && hasModelFields ? "text-xs text-mut" : "sr-only"}
>
  {isChoiceReset && hasModelFields ? PRESET_CHANGED_TEXT : ""}
</p>
