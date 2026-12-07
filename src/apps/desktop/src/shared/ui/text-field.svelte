<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { FIELD_CLASS } from "./field-class";

  interface Props {
    label: string;
    value: string;
    hint?: string;
    /** The id of the message that refuses this field's value, when it does. */
    errorId?: string;
    /** More than one line of text, for example a prompt. */
    isMultiline?: boolean;
    /** Shows dots for the text, for a secret that is typed in (0026/FR-018). */
    isSecret?: boolean;
    /** Monospace text, for a CLI command or another literal. */
    isMono?: boolean;
  }

  let {
    label,
    value = $bindable(),
    hint = "",
    errorId,
    isMultiline = false,
    isSecret = false,
    isMono = false,
  }: Props = $props();

  const fieldClass = $derived(
    isMono ? `${FIELD_CLASS} font-mono` : FIELD_CLASS,
  );
  const id = $props.id();
  const hintId = `${id}-hint`;
  const describedBy = $derived(
    [hint === "" ? null : hintId, errorId ?? null]
      .filter((reference) => reference !== null)
      .join(" ") || undefined,
  );
</script>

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
  {:else}
    <input
      {id}
      bind:value
      type={isSecret ? "password" : "text"}
      autocomplete={isSecret ? "new-password" : "off"}
      spellcheck="false"
      aria-describedby={describedBy}
      aria-invalid={errorId === undefined ? undefined : "true"}
      class={fieldClass}
    />
  {/if}
  {#if hint !== ""}
    <p id={hintId} class="text-xs text-mut">{hint}</p>
  {/if}
</div>
