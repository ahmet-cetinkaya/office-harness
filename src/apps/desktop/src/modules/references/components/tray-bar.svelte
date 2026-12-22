<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { tick, untrack } from "svelte";
  import Button from "$shared/ui/button.svelte";
  import FailureMessage from "$shared/ui/failure-message.svelte";
  import TextField from "$shared/ui/text-field.svelte";
  import { trayCountText } from "../models/tray";

  interface Props {
    count: number;
    isOpen: boolean;
    /** The id of the list that Show and Hide controls. */
    listId: string;
    /** Why the last add was refused, or null. */
    refusal: string | null;
    /** The words that go before the references. */
    message: string;
    /** Why Send is not offered, or null when it is. */
    sendBlock: string | null;
    /** "Waiting, place <n>, <reason>" while a message of this tray waits, or null. */
    waitingText: string | null;
    /** The last outcome of a send, as text, or null. */
    outcome: string | null;
    ontoggle: () => void;
    onsend: () => void;
  }

  let {
    count,
    isOpen,
    listId,
    refusal,
    message = $bindable(),
    sendBlock,
    waitingText,
    outcome,
    ontoggle,
    onsend,
  }: Props = $props();

  let bar = $state<HTMLElement | null>(null);
  let toggle = $state<HTMLButtonElement | null>(null);

  // Send and its field go while a message waits. The focus that was on one of
  // them moves to the control that stays, not to the top of the window.
  $effect.pre(() => {
    if (sendBlock === null) return;
    if (!untrack(() => bar)?.contains(document.activeElement)) return;
    void tick().then(() => {
      if (document.activeElement === document.body) toggle?.focus();
    });
  });

  function onMessageKeydown(event: KeyboardEvent): void {
    if (event.key !== "Enter") return;
    event.preventDefault();
    onsend();
  }
</script>

<div bind:this={bar} class="border-b border-hair px-3 py-1.5">
  <div class="flex min-h-6 items-center gap-2 text-ui">
    <span class="font-medium text-fg">{trayCountText(count)}</span>
    <button
      bind:this={toggle}
      type="button"
      aria-expanded={isOpen}
      aria-controls={listId}
      onclick={ontoggle}
      class="min-h-6 rounded-md border border-line px-2 text-xs text-fg hover:bg-s2"
    >
      {isOpen ? "Hide" : "Show"}
    </button>
    {#if sendBlock === null}
      <Button size="compact" onclick={onsend}>Send</Button>
    {/if}
  </div>
  {#if sendBlock === null}
    <div class="mt-1">
      <TextField
        label="Message to the agent"
        hint="Optional. It goes before the references."
        bind:value={message}
        onkeydown={onMessageKeydown}
      />
    </div>
  {:else}
    <p class="mt-1 text-xs text-mut">{sendBlock}</p>
  {/if}
  {#if waitingText !== null}
    <p class="mt-1 text-ui font-medium text-fg">{waitingText}</p>
  {/if}
  {#if outcome !== null}
    <p class="mt-1 text-ui text-fg">{outcome}</p>
  {/if}
  {#if refusal !== null}
    <FailureMessage
      lead="The reference was not added."
      message={refusal}
      isReportable={false}
    />
  {/if}
</div>
