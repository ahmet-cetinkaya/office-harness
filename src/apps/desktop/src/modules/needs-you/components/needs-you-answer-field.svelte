<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { onMount } from "svelte";
  import Button from "$shared/ui/button.svelte";
  import FailureMessage from "$shared/ui/failure-message.svelte";
  import { FIELD_CLASS } from "$shared/ui/field-class";
  import { answerHint, type NeedsYouRow } from "../models/needs-you";
  import type { AnswerOutcome } from "../state/needs-you-controller";

  interface Props {
    row: NeedsYouRow;
    /** The text in the field; the owner keeps it when the field closes. */
    draft: string;
    ondraft: (text: string) => void;
    /** Sends the text as it is; the owner closes the field when it was taken. */
    onsend: (text: string) => Promise<AnswerOutcome>;
    /** Closes the field and keeps the draft. */
    onclose: () => void;
    /** False for a field that shows again and was not asked for. */
    hasFocusOnOpen?: boolean;
  }

  let {
    row,
    draft,
    ondraft,
    onsend,
    onclose,
    hasFocusOnOpen = true,
  }: Props = $props();

  const id = $props.id();
  const descriptionId = `${id}-description`;
  const hintId = `${id}-hint`;

  let refusal = $state<string | null>(null);
  let isSending = $state(false);
  let field = $state<HTMLTextAreaElement | null>(null);

  const hint = $derived(
    answerHint({
      draft,
      isSending,
      refusal,
      isAsleep: row.answer.isAsleep,
    }),
  );

  onMount(() => {
    if (hasFocusOnOpen) field?.focus();
  });

  function oninput(event: Event & { currentTarget: HTMLTextAreaElement }) {
    refusal = null;
    ondraft(event.currentTarget.value);
  }

  async function send(): Promise<void> {
    if (isSending || draft === "") return;
    isSending = true;
    refusal = null;
    const outcome = await onsend(draft);
    isSending = false;
    if (outcome.kind === "refused") refusal = outcome.message;
  }

  // Enter sends and never adds a line break; the answer is one line.
  function onkeydown(event: KeyboardEvent): void {
    if (event.isComposing) return;
    if (event.key === "Enter") {
      event.preventDefault();
      void send();
    } else if (event.key === "Escape") {
      event.preventDefault();
      onclose();
    }
  }
</script>

<div class="flex flex-col gap-1">
  <label for={id} class="sr-only">Answer to {row.agentName}</label>
  <span id={descriptionId} class="sr-only">{row.answer.fieldDescription}</span>
  <div class="flex items-start gap-2">
    <textarea
      {id}
      bind:this={field}
      value={draft}
      rows="1"
      spellcheck="false"
      aria-describedby="{descriptionId} {hintId}"
      aria-invalid={refusal === null ? undefined : "true"}
      class="{FIELD_CLASS} field-sizing-content min-w-0 flex-1 resize-none break-words"
      {oninput}
      {onkeydown}></textarea>
    <Button
      disabled={draft === "" || isSending}
      onclick={() => void send()}
      describedby={hintId}
    >
      Send
    </Button>
  </div>
  {#if hint.lead === null}
    <p id={hintId} role="status" class="text-xs text-mut">{hint.text}</p>
  {:else}
    <FailureMessage
      id={hintId}
      lead={hint.lead}
      message={hint.text}
      isReportable={false}
    />
  {/if}
</div>
