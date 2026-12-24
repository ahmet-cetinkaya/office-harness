<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import SelectField from "$shared/ui/select-field.svelte";
  import { listingText } from "../models/model-list";
  import {
    asksForLevels,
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
    /** Runs when the list opens. */
    onopen: () => void;
  }

  let { label, settings, onpick, onopen }: Props = $props();

  const PROGRAM_DEFAULT_VALUE = "";
  const STATE_VALUE = "state of the list";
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
  const isAskShown = $derived(
    asksForLevels(settings.program) &&
      (settings.listing.isAsking || settings.listing.failure !== null),
  );
  const stateOptions = $derived(
    isAskShown
      ? [
          {
            value: STATE_VALUE,
            label: listingText(settings.program, settings.listing),
            isDisabled: true,
          },
        ]
      : [],
  );
  const options = $derived([
    { value: PROGRAM_DEFAULT_VALUE, label: PROGRAM_DEFAULT },
    ...levelsOf(settings).map(({ level, isDefault }) => ({
      value: level,
      label: isDefault ? `${level} (default of the model)` : level,
    })),
    ...stateOptions,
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
    onopen={() => asksForLevels(settings.program) && onopen()}
    bind:value={() => value, pick}
  />
  <FieldNotes id={notesId} notes={levelNotes(settings)} />
</div>
