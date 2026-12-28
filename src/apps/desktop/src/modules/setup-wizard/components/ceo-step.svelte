<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import FailureMessage from "$shared/ui/failure-message.svelte";
  import FolderField from "$shared/ui/folder-field.svelte";
  import TextField from "$shared/ui/text-field.svelte";
  import { pickFolder } from "../../../core/api";
  import {
    argumentsOf,
    composeCommand,
    isActive,
    ModelChoiceFields,
    presetOfCommand,
  } from "../../agent";
  import { isFolderRefusal } from "../models/ceo-refusal";
  import { ceoOf } from "../models/made-things";
  import { ceoCommandOf, emptySetup } from "../models/setup-state";
  import type {
    SetupController,
    SetupSnapshot,
  } from "../state/setup-controller";
  import ClaudeCallsNote from "./claude-calls-note.svelte";
  import StructureLine from "./structure-line.svelte";

  interface Props {
    controller: SetupController;
    snapshot: SetupSnapshot;
  }

  let { controller, snapshot }: Props = $props();

  const ERROR_ID = "setup-ceo-error";
  const values = $derived((snapshot.state ?? emptySetup()).values);
  const ceoCommand = $derived(ceoCommandOf(values));
  const program = $derived(presetOfCommand(ceoCommand).program);
  const ceo = $derived(
    snapshot.office === null ? null : ceoOf(snapshot.office),
  );
  // The office sends one sentence; it names the folder when that is refused.
  const isFolderRefused = $derived(
    isFolderRefusal(snapshot.failure?.message ?? ""),
  );
  // A fixed text of the controller, never one of the office (0072/FR-005).
  const failureLead = $derived(snapshot.failure?.lead ?? "");
</script>

{#snippet refusal()}
  {#if snapshot.failure !== null}
    <FailureMessage
      id={ERROR_ID}
      lead={failureLead}
      message={snapshot.failure.message}
    />
  {/if}
{/snippet}

{#if ceo !== null && !snapshot.isCreating}
  <p class="text-ui text-fg [overflow-wrap:anywhere]">
    This office has a CEO: <strong>{ceo.name}</strong>. The setup makes no
    second one.
  </p>
  {@render refusal()}
{:else}
  <TextField
    label="Name"
    errorId={snapshot.failure !== null && !isFolderRefused
      ? ERROR_ID
      : undefined}
    bind:value={
      () => values.ceoName, (ceoName) => controller.changeValues({ ceoName })
    }
  />
  {#if !isFolderRefused}{@render refusal()}{/if}
  <FolderField
    label="Working folder"
    hint="An absolute path to the folder that the CEO works in."
    {pickFolder}
    errorId={isFolderRefused ? ERROR_ID : undefined}
    bind:value={
      () => values.folder, (folder) => controller.changeValues({ folder })
    }
  />
  {#if isFolderRefused}{@render refusal()}{/if}
  <p class="text-ui text-fg [overflow-wrap:anywhere]">
    Command: <code class="font-mono">{ceoCommand}</code>
  </p>
  {#if program !== null}
    <ModelChoiceFields
      {program}
      bind:argumentsText={
        () => argumentsOf(ceoCommand),
        (argumentsText) =>
          controller.changeValues({
            ceoCommand: composeCommand(program, argumentsText),
          })
      }
    />
  {/if}
{/if}
{#if ceo !== null && isActive(ceo.status)}
  <p class="text-ui text-mut">It runs already.</p>
{:else}
  <label class="flex min-h-6 items-center gap-2 text-ui font-medium text-fg">
    <input
      type="checkbox"
      bind:checked={
        () => values.startCeo,
        (startCeo) => controller.changeValues({ startCeo })
      }
    />
    Start the CEO when setup ends
  </label>
  {#if program === "claude"}
    <ClaudeCallsNote />
  {/if}
{/if}
<StructureLine canChangeStructure={snapshot.canChangeStructure} />
