<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<!--
  Renames the current session (0102/FR-006): "Rename" opens a field with the
  current name, Enter or Save saves it, Escape or Cancel keeps the old one.
  An empty name clears the name of the person.
-->
<script lang="ts">
  import { tick } from "svelte";
  import Button from "$shared/ui/button.svelte";
  import TextField from "$shared/ui/text-field.svelte";
  import type { FailureText } from "../state/office-controller";

  interface Props {
    name: string;
    /** Saves the name, null for none. Answers a refusal, or null. */
    onsave: (name: string | null) => Promise<FailureText>;
  }

  let { name, onsave }: Props = $props();

  const fieldId = $props.id();
  const failureId = `${fieldId}-failure`;

  let isEditing = $state(false);
  let isSaving = $state(false);
  let draft = $state("");
  let failure = $state<FailureText>(null);
  let form = $state<HTMLFormElement | null>(null);
  let renameButton = $state<HTMLButtonElement | null>(null);

  async function startEditing(): Promise<void> {
    draft = name;
    failure = null;
    isEditing = true;
    await tick();
    const input = form?.querySelector("input");
    input?.focus();
    input?.select();
  }

  async function stopEditing(): Promise<void> {
    isEditing = false;
    await tick();
    renameButton?.focus();
  }

  async function save(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    if (isSaving) return;
    isSaving = true;
    try {
      failure = await onsave(draft === "" ? null : draft);
    } finally {
      isSaving = false;
    }
    // A person who cancelled meanwhile is elsewhere already.
    if (failure === null && isEditing) await stopEditing();
  }

  function cancelOnEscape(event: KeyboardEvent): void {
    if (event.key !== "Escape") return;
    event.preventDefault();
    event.stopPropagation();
    void stopEditing();
  }
</script>

{#if isEditing}
  <form bind:this={form} class="flex basis-full flex-col gap-2" onsubmit={save}>
    <TextField
      label="Session name"
      hint="Leave it empty to let agents name the session."
      errorId={failure === null ? undefined : failureId}
      bind:value={draft}
      onkeydown={cancelOnEscape}
    />
    {#if failure !== null}
      <p id={failureId} role="alert" class="text-xs break-words text-bad">
        {failure}
      </p>
    {/if}
    <div class="flex flex-wrap gap-3">
      <Button size="compact" type="submit" disabled={isSaving}>Save</Button>
      <Button size="compact" variant="secondary" onclick={stopEditing}
        >Cancel</Button
      >
    </div>
  </form>
{:else}
  <Button
    size="compact"
    variant="secondary"
    bind:element={renameButton}
    onclick={startEditing}
  >
    Rename<span class="sr-only"> session</span>
  </Button>
{/if}
