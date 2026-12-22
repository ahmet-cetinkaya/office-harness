<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { onMount } from "svelte";
  import Button from "$shared/ui/button.svelte";
  import { FIELD_CLASS } from "$shared/ui/field-class";
  import { allowedAddress } from "../models/markdown";

  interface Props {
    /** Called with an address that a link may use. */
    onadd: (address: string) => void;
    oncancel: () => void;
  }

  let { onadd, oncancel }: Props = $props();

  const REFUSAL =
    "Only a web address (http or https) or a mail address (mailto) can be a link.";
  const uid = $props.id();

  let input = $state<HTMLInputElement | null>(null);
  let typed = $state("");
  let isRefused = $state(false);

  onMount(() => input?.focus());

  function add(): void {
    const address = allowedAddress(typed);
    if (address !== null) return onadd(address);
    isRefused = true;
    input?.focus();
  }

  // The field sits inside the form of the card, so Enter must not save it, and
  // Escape must not close the page.
  function handleKeys(event: KeyboardEvent): void {
    if (event.isComposing) return;
    if (event.key === "Enter") {
      event.preventDefault();
      add();
    } else if (event.key === "Escape") {
      event.preventDefault();
      event.stopPropagation();
      oncancel();
    }
  }
</script>

<div class="flex flex-col gap-1">
  <label for="{uid}-address" class="text-ui font-semibold text-fg"
    >Link address</label
  >
  <div class="flex flex-wrap gap-2">
    <input
      bind:this={input}
      bind:value={typed}
      id="{uid}-address"
      placeholder="https://"
      aria-invalid={isRefused ? "true" : undefined}
      aria-describedby={isRefused ? `${uid}-refusal` : undefined}
      onkeydown={handleKeys}
      class="{FIELD_CLASS} min-w-0 flex-1"
    />
    <Button variant="secondary" onclick={add}>Add link</Button>
    <Button variant="secondary" onclick={oncancel}>Cancel link</Button>
  </div>
  {#if isRefused}
    <p id="{uid}-refusal" role="alert" class="text-ui text-bad">{REFUSAL}</p>
  {/if}
</div>
