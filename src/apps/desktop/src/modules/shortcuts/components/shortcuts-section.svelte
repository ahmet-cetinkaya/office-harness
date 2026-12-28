<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { tick } from "svelte";
  import Button from "$shared/ui/button.svelte";
  import FailureMessage from "$shared/ui/failure-message.svelte";
  import SettingsCard from "$shared/ui/settings-card.svelte";
  import { toCoreRequestError, type CoreClient } from "../../../core/api";
  import {
    isMacPlatform,
    lostKeysText,
    saveOverrides,
    SHORTCUT_ACTIONS,
    shortcutFromEvent,
    shortcutState,
    type ShortcutAction,
  } from "../../../core/shortcuts";
  import {
    changeKeys,
    resetKeys,
    turnOff,
    type ShortcutChange,
  } from "../models/shortcut-change";

  interface Props {
    client: CoreClient;
  }

  let { client }: Props = $props();

  const HEADING_ID = "shortcuts-heading";
  const HELP_ID = "shortcuts-help";
  const SUMMARY = "Change the keys of an action. Changes apply at once.";
  const REQUEST_FAILED = "The request failed.";
  const isMac = isMacPlatform();

  /** The action whose new keys the next key press gives, or null. */
  let recordingId = $state<string | null>(null);
  let recorder = $state<HTMLButtonElement | null>(null);
  /** The Change button of each action, which takes focus back after a recording. */
  // Every action starts with null: a bound prop with a fallback refuses undefined.
  let changeButtons = $state<Record<string, HTMLButtonElement | null>>(
    Object.fromEntries(SHORTCUT_ACTIONS.map((action) => [action.id, null])),
  );
  /** What did not change; the action is null for all shortcuts together. */
  let problem = $state<{ actionId: string | null; message: string } | null>(
    null,
  );
  let problemPlace = $state<HTMLElement | null>(null);
  let savedText = $state<string | null>(null);
  let isSaving = $state(false);

  const bindings = $derived($shortcutState.bindings);
  const overrides = $derived($shortcutState.overrides);

  // The table can be longer than the window, so the reason comes into view.
  $effect(() => {
    if (problem !== null) problemPlace?.scrollIntoView({ block: "nearest" });
  });

  function savedMessage(action: ShortcutAction, keys: string): string {
    if (keys === "") return `"${action.title}" has no keys now.`;
    return `"${action.title}" now uses ${keys}.`;
  }

  function failureOf(actionId: string | null, rejection: unknown) {
    const message = toCoreRequestError(rejection).message || REQUEST_FAILED;
    return { actionId, message };
  }

  async function apply(
    action: ShortcutAction,
    change: ShortcutChange,
  ): Promise<void> {
    savedText = null;
    if (change.kind === "refused") {
      problem = { actionId: action.id, message: change.problem };
      return;
    }
    isSaving = true;
    try {
      await saveOverrides(client, change.overrides);
      problem = null;
      savedText = savedMessage(action, change.text);
    } catch (rejection) {
      problem = failureOf(action.id, rejection);
    } finally {
      isSaving = false;
    }
  }

  async function startRecording(actionId: string): Promise<void> {
    problem = null;
    savedText = null;
    recordingId = actionId;
    await tick();
    recorder?.focus();
  }

  async function stopRecording(actionId: string): Promise<void> {
    recordingId = null;
    await tick();
    changeButtons[actionId]?.focus();
  }

  /**
   * Takes the next key press as the new keys. The press stops here, so no
   * app shortcut runs while the person picks keys. Esc alone cancels, and
   * Tab alone leaves as everywhere else, which cancels too.
   */
  function record(event: KeyboardEvent, action: ShortcutAction): void {
    const hasCommandModifier = event.ctrlKey || event.altKey || event.metaKey;
    if (event.key === "Tab" && !hasCommandModifier) return;
    event.preventDefault();
    event.stopPropagation();
    if (event.repeat) return;
    if (event.key === "Escape" && !hasCommandModifier && !event.shiftKey) {
      void stopRecording(action.id);
      return;
    }
    const shortcut = shortcutFromEvent(event);
    if (shortcut === null || isSaving) return;
    void saveRecorded(
      action,
      changeKeys(action.id, shortcut, bindings, overrides, isMac),
    );
  }

  /** Saves first, so the Change button is enabled again when it takes focus back. */
  async function saveRecorded(
    action: ShortcutAction,
    change: ShortcutChange,
  ): Promise<void> {
    await apply(action, change);
    await stopRecording(action.id);
  }

  async function resetAll(): Promise<void> {
    problem = null;
    savedText = null;
    isSaving = true;
    try {
      await saveOverrides(client, {});
      savedText = "Every shortcut has its default keys again.";
    } catch (rejection) {
      problem = failureOf(null, rejection);
    } finally {
      isSaving = false;
    }
  }
</script>

{#snippet failure(message: string)}
  <div bind:this={problemPlace}>
    <FailureMessage lead="The shortcut did not change." {message} />
  </div>
{/snippet}

<SettingsCard title="Shortcuts" headingId={HEADING_ID} summary={SUMMARY}>
  {#snippet details()}
    <p id={HELP_ID}>
      Every shortcut except the region keys also works in a focused terminal,
      and the agent does not get its keys. Changes apply at once. Keys that a
      CLI, the system, or a screen reader needs cannot be chosen.
    </p>
  {/snippet}
  <p role="status" class="text-ui text-fg">{savedText ?? ""}</p>
  <table class="w-full text-left text-ui text-fg">
    <thead>
      <tr>
        <th scope="col" class="py-1 pr-4 font-semibold">Action</th>
        <th scope="col" class="py-1 pr-4 font-semibold">Keys</th>
        <th scope="col" class="py-1 font-semibold">Change</th>
      </tr>
    </thead>
    <tbody>
      {#each bindings as binding (binding.action.id)}
        {@const action = binding.action}
        {@const lostText = lostKeysText(binding)}
        <tr class="border-t border-hair align-top">
          <th scope="row" class="py-2 pr-4 font-normal">{action.title}</th>
          <td class="py-2 pr-4">
            {#if binding.shortcut === null}
              <span class="text-mut">None</span>
            {:else}
              <kbd class="font-mono font-medium">{binding.label}</kbd>
            {/if}
            {#if lostText !== null}
              <p class="text-mut">{lostText}</p>
            {/if}
          </td>
          <td class="flex flex-wrap gap-2 py-2">
            {#if recordingId === action.id}
              <button
                bind:this={recorder}
                type="button"
                class="rounded border border-pri px-3 py-1 text-fg"
                onkeydown={(event) => record(event, action)}
                onblur={() => (recordingId = null)}
              >
                Press the new keys for {action.title}, or Esc to cancel
              </button>
            {:else}
              <Button
                variant="secondary"
                disabled={isSaving}
                describedby={HELP_ID}
                bind:element={changeButtons[action.id]}
                onclick={() => void startRecording(action.id)}
              >
                Change<span class="sr-only"> {action.title}</span>
              </Button>
              <Button
                variant="secondary"
                disabled={isSaving || binding.isDefault}
                onclick={() =>
                  void apply(
                    action,
                    resetKeys(action.id, bindings, overrides, isMac),
                  )}
              >
                Reset<span class="sr-only"> {action.title}</span>
              </Button>
              {#if action.kind !== "focus"}
                <Button
                  variant="secondary"
                  disabled={isSaving || binding.shortcut === null}
                  onclick={() =>
                    void apply(action, turnOff(action.id, overrides))}
                >
                  Turn off<span class="sr-only"> {action.title}</span>
                </Button>
              {/if}
            {/if}
          </td>
        </tr>
        {#if problem?.actionId === action.id}
          <tr>
            <td colspan="3" class="pb-2">{@render failure(problem.message)}</td>
          </tr>
        {/if}
      {/each}
    </tbody>
  </table>
  {#if problem?.actionId === null}
    {@render failure(problem.message)}
  {/if}
  <div class="flex justify-end">
    <Button
      variant="secondary"
      disabled={isSaving || Object.keys(overrides).length === 0}
      onclick={() => void resetAll()}
    >
      Reset all shortcuts
    </Button>
  </div>
</SettingsCard>
