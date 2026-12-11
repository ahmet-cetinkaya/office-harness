<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { onMount } from "svelte";
  import Button from "$shared/ui/button.svelte";
  import FailureMessage from "$shared/ui/failure-message.svelte";
  import { toCoreRequestError, type CoreClient } from "../../../core/api";
  import { EDITOR_NOT_SET_TEXT } from "../models/code-editor";
  import {
    createCodeEditorService,
    type EditorLauncher,
  } from "../services/code-editor-service";

  interface Props {
    client: CoreClient;
    launch: EditorLauncher;
    /** The folder to open, or null while it is not known. */
    folder: string | null;
  }

  let { client, launch, folder }: Props = $props();

  const HINT_ID = "open-in-editor-hint";
  const REQUEST_FAILED = "The code editor did not start.";
  const OPENED_TEXT = "The folder opened in the code editor.";

  // svelte-ignore state_referenced_locally
  const service = createCodeEditorService(client);
  let isSet = $state<boolean | null>(null);
  let failure = $state<string | null>(null);
  let isOpened = $state(false);
  const isDisabled = $derived(isSet !== true || folder === null);

  onMount(async () => {
    try {
      isSet = (await service.read()) !== "";
    } catch {
      // Unknown: the button stays usable, and the core says what is wrong.
      isSet = true;
    }
  });

  async function open(): Promise<void> {
    if (isDisabled || folder === null) return;
    failure = null;
    isOpened = false;
    try {
      await launch(folder);
      isOpened = true;
    } catch (rejection) {
      failure = toCoreRequestError(rejection).message || REQUEST_FAILED;
    }
  }
</script>

<!-- The button joins the header row; each note takes a line of its own. -->
<div class="contents">
  <Button
    size="compact"
    variant="secondary"
    disabled={isDisabled}
    describedby={isSet === false ? HINT_ID : undefined}
    onclick={open}>Open with editor</Button
  >
  {#if isSet === false}
    <p id={HINT_ID} class="basis-full text-ui text-mut">
      {EDITOR_NOT_SET_TEXT}
    </p>
  {/if}
  {#if failure !== null}
    <div class="basis-full">
      <FailureMessage lead="The folder did not open." message={failure} />
    </div>
  {/if}
  {#if isOpened}
    <p role="status" class="basis-full text-ui text-mut">{OPENED_TEXT}</p>
  {/if}
</div>
