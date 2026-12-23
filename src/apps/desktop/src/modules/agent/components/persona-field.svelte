<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import SecretPlaceholderNote from "$shared/ui/secret-placeholder-note.svelte";
  import TextField from "$shared/ui/text-field.svelte";
  import {
    isNearPersonaLimit,
    personaCount,
    personaCountText,
  } from "../models/persona";
  import { visibleText } from "../models/task-text";

  interface Props {
    value: string;
    /** The id of the message that refuses this field's text, when it does. */
    errorId?: string;
  }

  let { value = $bindable(), errorId }: Props = $props();

  const count = $derived(personaCount(value));
  const isNear = $derived(isNearPersonaLimit(count));
  const visibleForm = $derived(visibleText(value));
  const showsVisibleForm = $derived(visibleForm !== value);

  // The count is spoken once the text passes 1,900, and then follows the text.
  const spokenCount = $derived(isNear ? personaCountText(count) : "");
</script>

<div class="flex flex-col gap-1">
  <TextField
    label="Persona"
    hint={`${personaCountText(count)}. Optional. Line breaks are allowed. A stored secret value is saved as its placeholder.`}
    isMultiline
    {errorId}
    bind:value
  />
  <p role="status" class="sr-only">{spokenCount}</p>
  <SecretPlaceholderNote text={value} />
  {#if showsVisibleForm}
    <p class="text-xs break-words whitespace-pre-wrap text-mut">
      Shown in visible form: {visibleForm}
    </p>
  {/if}
</div>
