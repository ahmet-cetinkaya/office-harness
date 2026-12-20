<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { untrack } from "svelte";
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

  // The count is spoken when the text passes 1,900, not on each key after it.
  let spokenCount = $state("");
  $effect(() => {
    const text = isNear ? untrack(() => personaCountText(count)) : "";
    spokenCount = text;
  });
</script>

<div class="flex flex-col gap-1">
  <TextField
    label="Persona"
    hint={`${personaCountText(count)}. Optional. Line breaks are allowed.`}
    isMultiline
    {errorId}
    bind:value
  />
  <p role="status" class="sr-only">{spokenCount}</p>
  {#if showsVisibleForm}
    <p class="text-xs break-words whitespace-pre-wrap text-mut">
      Shown in visible form: {visibleForm}
    </p>
  {/if}
</div>
