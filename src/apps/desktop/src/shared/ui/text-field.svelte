<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import type { Snippet } from "svelte";
  import type { HTMLInputAttributes } from "svelte/elements";
  import { FIELD_CLASS } from "./field-class";

  interface Props {
    label: string;
    value: string;
    hint?: string;
    /** The id of the message that refuses this field's value, when it does. */
    errorId?: string;
    /** The id of a further text that belongs to the field. */
    describedby?: string;
    /** More than one line of text, for example a prompt. */
    isMultiline?: boolean;
    /** Shows dots for the text, for a secret that is typed in (0026/FR-018). */
    isSecret?: boolean;
    /** Monospace text, for a CLI command or another literal. */
    isMono?: boolean;
    /** A control beside a one-line input, for example a folder picker button. */
    trailing?: Snippet;
    /** Event handlers of the one-line input, for a caller that guards what
     * is pasted, dropped, or typed into it. */
    onpaste?: HTMLInputAttributes["onpaste"];
    ondrop?: HTMLInputAttributes["ondrop"];
    onbeforeinput?: HTMLInputAttributes["onbeforeinput"];
    oninput?: HTMLInputAttributes["oninput"];
    oncompositionend?: HTMLInputAttributes["oncompositionend"];
    onkeydown?: HTMLInputAttributes["onkeydown"];
  }

  let {
    label,
    value = $bindable(),
    hint = "",
    errorId,
    describedby,
    isMultiline = false,
    isSecret = false,
    isMono = false,
    trailing,
    onpaste,
    ondrop,
    onbeforeinput,
    oninput,
    oncompositionend,
    onkeydown,
  }: Props = $props();

  const fieldClass = $derived(
    isMono ? `${FIELD_CLASS} font-mono` : FIELD_CLASS,
  );
  const id = $props.id();
  const hintId = `${id}-hint`;
  const describedBy = $derived(
    [hint === "" ? null : hintId, describedby ?? null, errorId ?? null]
      .filter((reference) => reference !== null)
      .join(" ") || undefined,
  );
</script>

{#snippet input(inputClass: string)}
  <input
    {id}
    bind:value
    type={isSecret ? "password" : "text"}
    autocomplete={isSecret ? "new-password" : "off"}
    spellcheck="false"
    aria-describedby={describedBy}
    aria-invalid={errorId === undefined ? undefined : "true"}
    class={inputClass}
    {onpaste}
    {ondrop}
    {onbeforeinput}
    {oninput}
    {oncompositionend}
    {onkeydown}
  />
{/snippet}

<div class="flex flex-col gap-1">
  <label for={id} class="text-ui font-semibold text-fg">{label}</label>
  {#if isMultiline}
    <textarea
      {id}
      bind:value
      rows="4"
      aria-describedby={describedBy}
      aria-invalid={errorId === undefined ? undefined : "true"}
      class={fieldClass}></textarea>
  {:else if trailing}
    <div class="flex gap-2">
      {@render input(`${fieldClass} min-w-0 flex-1`)}
      {@render trailing()}
    </div>
  {:else}
    {@render input(fieldClass)}
  {/if}
  {#if hint !== ""}
    <p id={hintId} class="text-xs text-mut">{hint}</p>
  {/if}
</div>
