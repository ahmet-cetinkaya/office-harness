<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { FIELD_CLASS } from "$shared/ui/field-class";
  import SelectField from "$shared/ui/select-field.svelte";
  import {
    argumentsOf,
    COMMAND_PRESETS,
    composeCommand,
    presetById,
    presetOfCommand,
  } from "../models/command-preset";

  interface Props {
    /** The full command, program included. */
    value: string;
  }

  let { value = $bindable() }: Props = $props();

  const CUSTOM_HINT = "The CLI program and its fixed arguments.";
  const presetOptions = COMMAND_PRESETS.map((preset) => ({
    value: preset.id,
    label: preset.label,
  }));
  const id = $props.id();
  const programId = `${id}-program`;
  const hintId = `${id}-hint`;

  // The field mounts with the form, so the stored command is read once.
  let presetId = $state(presetOfCommand(value).id);
  let argumentsText = $state(argumentsOf(value));
  const program = $derived(presetById(presetId).program);
  const hint = $derived(
    program === null
      ? CUSTOM_HINT
      : `The program stays ${program}. Add arguments and flags after it.`,
  );

  // Custom keeps the whole text; a preset keeps the arguments and puts its
  // own program first (0047/FR-004).
  function choosePreset(nextId: string): void {
    const nextProgram = presetById(nextId).program;
    if (nextProgram === null) return;
    argumentsText = argumentsOf(value);
    value = composeCommand(nextProgram, argumentsText);
  }

  function typeArguments(): void {
    if (program !== null) value = composeCommand(program, argumentsText);
  }
</script>

<div class="flex flex-col gap-1">
  <label for={id} class="text-ui font-semibold text-fg">Command</label>
  {#if program === null}
    <input
      {id}
      bind:value
      type="text"
      autocomplete="off"
      spellcheck="false"
      aria-describedby={hintId}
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
        bind:value={argumentsText}
        oninput={typeArguments}
        type="text"
        autocomplete="off"
        spellcheck="false"
        placeholder="arguments and flags"
        aria-describedby={`${programId} ${hintId}`}
        class="min-w-0 flex-1 self-stretch rounded-r-md bg-transparent pr-2.5"
      />
    </div>
  {/if}
  <p id={hintId} class="text-xs text-mut">{hint}</p>
</div>
<SelectField
  label="Command preset"
  options={presetOptions}
  bind:value={presetId}
  onchange={choosePreset}
/>
