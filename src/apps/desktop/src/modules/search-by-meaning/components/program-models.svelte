<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<!-- The models of one program to pick from, or how to get one (0120/FR-010). -->
<script lang="ts">
  import { writeText } from "@tauri-apps/plugin-clipboard-manager";
  import Button from "$shared/ui/button.svelte";
  import {
    distinctModels,
    isSamePick,
    type ModelProgram,
    type PickedModel,
  } from "../models/meaning";
  import {
    LM_STUDIO_EMPTY_TEXT,
    modelSizeText,
    PROGRAM_NAMES,
    PULL_COMMAND,
    PULL_SIZE_TEXT,
  } from "../models/meaning-text";

  interface Props {
    program: ModelProgram;
    picked: PickedModel | null;
    /** The name that the radio buttons of the whole dialog share. */
    groupName: string;
    onpick: (picked: PickedModel) => void;
  }

  let { program, picked, groupName, onpick }: Props = $props();

  let copyResult = $state("");
  async function copyCommand(): Promise<void> {
    try {
      await writeText(PULL_COMMAND);
      copyResult = "Copied";
    } catch {
      copyResult = "Not copied. Select the text to copy it.";
    }
  }
</script>

<fieldset class="flex min-w-0 flex-col gap-2 text-ui">
  <legend class="mb-1 [overflow-wrap:anywhere] font-semibold text-fg">
    {PROGRAM_NAMES[program.program]} at {program.address}
  </legend>
  {#each distinctModels(program.models) as { name, size_bytes } (name)}
    {@const pick = { address: program.address, model: name }}
    <label class="flex items-baseline gap-2 text-fg">
      <input
        type="radio"
        name={groupName}
        checked={isSamePick(picked, pick)}
        onchange={() => onpick(pick)}
      />
      <span class="min-w-0 [overflow-wrap:anywhere]">
        {name}
        {#if size_bytes !== null}
          <span class="text-mut">{modelSizeText(size_bytes)}</span>
        {/if}
      </span>
    </label>
  {/each}
  {#if program.models.length === 0}
    {#if program.program === "ollama"}
      <p class="text-fg">
        Ollama holds no model for a search by meaning. This command gets one ({PULL_SIZE_TEXT}).
        Run it in a terminal on the computer of this Ollama.
      </p>
      <div class="flex flex-wrap items-center gap-2">
        <code
          class="min-w-0 rounded-md border border-hair bg-card px-2 py-1 font-mono [overflow-wrap:anywhere] text-fg select-text"
          >{PULL_COMMAND}</code
        >
        <Button
          variant="secondary"
          size="compact"
          onclick={() => void copyCommand()}
        >
          Copy
        </Button>
        <span role="status" class="text-xs text-mut">{copyResult}</span>
      </div>
    {:else if program.program === "lm_studio"}
      <p class="text-fg">{LM_STUDIO_EMPTY_TEXT}</p>
    {:else}
      <p class="text-fg">This program names no model.</p>
    {/if}
  {/if}
</fieldset>
