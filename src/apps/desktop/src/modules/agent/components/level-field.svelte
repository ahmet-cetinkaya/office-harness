<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import SelectField from "$shared/ui/select-field.svelte";
  import {
    levelNotes,
    levelsOf,
    levelText,
    PROGRAM_DEFAULT,
    type ModelSettings,
  } from "../models/model-field-texts";
  import { readModelChoice } from "../models/model-options";
  import FieldNotes from "./field-notes.svelte";

  interface Props {
    label: string;
    settings: ModelSettings;
    /** Gets the picked level, or null for the program default. */
    onpick: (level: string | null) => void;
  }

  let { label, settings, onpick }: Props = $props();

  const PROGRAM_DEFAULT_VALUE = "";
  const notesId = $props.id();
  const choice = $derived(
    readModelChoice(settings.program, settings.argumentsText),
  );
  const shownText = $derived(levelText(choice));
  // An option without a value is not the program default, so its text stands
  // for it and Program default can still be picked.
  const value = $derived(
    choice?.level == null ? PROGRAM_DEFAULT_VALUE : shownText,
  );
  const options = $derived([
    { value: PROGRAM_DEFAULT_VALUE, label: PROGRAM_DEFAULT },
    ...levelsOf(settings.program).map((level) => ({
      value: level,
      label: level,
    })),
  ]);

  function pick(picked: string): void {
    onpick(picked === PROGRAM_DEFAULT_VALUE ? null : picked);
  }
</script>

<div class="flex flex-col gap-1">
  <SelectField
    {label}
    {options}
    descriptionId={notesId}
    unlistedText={shownText}
    isDisabled={choice === null}
    bind:value={() => value, pick}
  />
  <FieldNotes id={notesId} notes={levelNotes(settings)} />
</div>
