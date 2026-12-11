<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import Button from "./button.svelte";
  import FailureMessage from "./failure-message.svelte";
  import TextField from "./text-field.svelte";

  interface Props {
    label: string;
    value: string;
    hint?: string;
    /** The id of the message that refuses this field's value, when it does. */
    errorId?: string;
    /** Opens the system's folder dialog; null when the person closes it. */
    pickFolder: () => Promise<string | null>;
  }

  let {
    label,
    value = $bindable(),
    hint = "",
    errorId,
    pickFolder,
  }: Props = $props();

  const FOLDER_ICON_PATH =
    "M2.5 5.5A1.5 1.5 0 0 1 4 4h3.5l2 2H16a1.5 1.5 0 0 1 1.5 1.5v7A1.5 1.5 0 0 1 16 16H4a1.5 1.5 0 0 1-1.5-1.5z";
  const buttonName = $derived(`Choose folder for ${label}`);
  let hasPickFailed = $state(false);
  // A second click while the dialog is open is ignored. The button stays
  // enabled, because a disabled button would drop the keyboard focus.
  let isPicking = false;

  async function pick(): Promise<void> {
    if (isPicking) return;
    isPicking = true;
    hasPickFailed = false;
    try {
      const folder = await pickFolder();
      if (folder !== null) value = folder;
    } catch {
      // The reason is the app's own text on every system (0041 A5); the
      // field stays usable by hand.
      hasPickFailed = true;
    } finally {
      isPicking = false;
    }
  }

  // An edit by hand answers the failure, so its reason goes (0041/FR-005).
  $effect(() => {
    void value;
    hasPickFailed = false;
  });
</script>

<div class="flex flex-col gap-1">
  <TextField {label} {hint} {errorId} bind:value>
    {#snippet trailing()}
      <Button variant="secondary" title={buttonName} onclick={pick}>
        <svg
          aria-hidden="true"
          viewBox="0 0 20 20"
          class="h-4 w-4 fill-none stroke-current stroke-[1.6]"
          stroke-linecap="round"
          stroke-linejoin="round"
        >
          <path d={FOLDER_ICON_PATH} />
        </svg>
        <span class="sr-only">{buttonName}</span>
      </Button>
    {/snippet}
  </TextField>
  {#if hasPickFailed}
    <FailureMessage
      lead="The folder dialog failed."
      message="Type the path instead."
    />
  {/if}
</div>
