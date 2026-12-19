<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { onMount } from "svelte";
  import Button from "$shared/ui/button.svelte";
  import Dialog from "$shared/ui/dialog.svelte";
  import DialogFooter from "$shared/ui/dialog-footer.svelte";
  import FailureMessage from "$shared/ui/failure-message.svelte";
  import SelectField from "$shared/ui/select-field.svelte";
  import SettingsCard from "$shared/ui/settings-card.svelte";
  import TextField from "$shared/ui/text-field.svelte";
  import { toCoreRequestError, type CoreClient } from "../../../core/api";
  import {
    appearanceFromForm,
    appearanceSummary,
    CURSOR_STYLES,
    DEFAULT_APPEARANCE,
    FONT_FAMILY_MAX_CHARACTERS,
    FONT_SIZE_MAX,
    FONT_SIZE_MIN,
    formOf,
    LINE_HEIGHT_MAX,
    LINE_HEIGHT_MIN,
    type AppearanceForm,
    type TerminalAppearance,
  } from "../models/terminal-appearance";
  import {
    loadAppearance,
    saveAppearance,
    terminalAppearance,
  } from "../services/appearance-store";

  interface Props {
    client: CoreClient;
  }

  let { client }: Props = $props();

  const HEADING_ID = "terminal-appearance-heading";
  const ERROR_ID = "terminal-appearance-error";
  const SUMMARY = "The font, text size, line height, and cursor of terminals.";
  const SAVED_TEXT = "The terminal appearance was saved.";
  const REQUEST_FAILED = "The server did not answer.";
  const CURSOR_OPTIONS = CURSOR_STYLES.map((style) => ({
    value: style,
    label: style.charAt(0).toUpperCase() + style.slice(1),
  }));

  let isLoaded = $state(false);
  /** The form of the open dialog; null while the dialog is closed (0049). */
  let form = $state<AppearanceForm | null>(null);
  let failure = $state<string | null>(null);
  let isSaving = $state(false);
  let isSaved = $state(false);

  onMount(async () => {
    await loadAppearance(client);
    isLoaded = true;
  });

  function openEditor(): void {
    form = formOf($terminalAppearance);
    failure = null;
    isSaved = false;
  }

  function closeEditor(): void {
    form = null;
    failure = null;
  }

  async function store(appearance: TerminalAppearance): Promise<void> {
    isSaving = true;
    try {
      await saveAppearance(client, appearance);
      closeEditor();
      isSaved = true;
    } catch (rejection) {
      failure = toCoreRequestError(rejection).message || REQUEST_FAILED;
    } finally {
      isSaving = false;
    }
  }

  async function save(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    if (form === null) return;
    const appearance = appearanceFromForm(form);
    if ("problem" in appearance) {
      failure = appearance.problem;
      return;
    }
    await store(appearance);
  }
</script>

<SettingsCard
  title="Terminal appearance"
  headingId={HEADING_ID}
  summary={SUMMARY}
>
  {#snippet details()}
    <p>
      The look applies at once to every open terminal. An empty font family uses
      the app's monospace font; a font that is not installed falls back to it.
      Text-edit keys such as Ctrl+Backspace, Shift with the arrows, and
      Ctrl+Shift+C and Ctrl+Shift+V (Cmd+C and Cmd+V on macOS) work in the
      terminal; the "Using the app" page in docs/ lists them.
    </p>
  {/snippet}
  {#if !isLoaded}
    <p role="status" class="text-mut">Loading the terminal appearance.</p>
  {:else}
    <p class="text-ui text-fg">{appearanceSummary($terminalAppearance)}</p>
    <p role="status" class="text-ui text-fg">{isSaved ? SAVED_TEXT : ""}</p>
    <div>
      <Button variant="secondary" onclick={openEditor}>Edit appearance…</Button>
    </div>
  {/if}
</SettingsCard>

{#if form !== null}
  <Dialog title="Terminal appearance" onclose={closeEditor}>
    <form
      class="flex flex-col gap-3"
      oninput={() => (isSaved = false)}
      onsubmit={save}
    >
      <TextField
        label="Font family"
        hint={`A CSS font list, at most ${FONT_FAMILY_MAX_CHARACTERS} characters. Empty uses the app's monospace font.`}
        bind:value={form.fontFamily}
      />
      <TextField
        label="Text size in pixels"
        hint={`A whole number from ${FONT_SIZE_MIN} to ${FONT_SIZE_MAX}.`}
        errorId={failure === null ? undefined : ERROR_ID}
        bind:value={form.fontSize}
      />
      <TextField
        label="Line height"
        hint={`A multiple of the text size, from ${LINE_HEIGHT_MIN} to ${LINE_HEIGHT_MAX}.`}
        errorId={failure === null ? undefined : ERROR_ID}
        bind:value={form.lineHeight}
      />
      <SelectField
        label="Cursor shape"
        options={CURSOR_OPTIONS}
        bind:value={form.cursorStyle}
      />
      {#if failure !== null}
        <FailureMessage
          id={ERROR_ID}
          lead="The terminal appearance was not saved."
          message={failure}
        />
      {/if}
      <DialogFooter>
        <Button type="submit" disabled={isSaving}>Save</Button>
        <Button
          variant="secondary"
          disabled={isSaving}
          onclick={() => store(DEFAULT_APPEARANCE)}>Reset to defaults</Button
        >
        <Button variant="secondary" onclick={closeEditor}>Cancel</Button>
      </DialogFooter>
    </form>
  </Dialog>
{/if}
