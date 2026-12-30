<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<!-- How to get a model for a program that has none (0120/FR-010). -->
<script lang="ts">
  import { writeText } from "@tauri-apps/plugin-clipboard-manager";
  import Button from "$shared/ui/button.svelte";
  import type { ModelProgram } from "../models/meaning";
  import {
    LM_STUDIO_EMPTY_TEXT,
    PULL_COMMAND,
    PULL_SIZE_TEXT,
  } from "../models/meaning-text";

  interface Props {
    /** A program without a model that can embed. */
    program: ModelProgram;
  }

  let { program }: Props = $props();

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

{#if program.program === "ollama"}
  <p>
    Ollama has no model for this yet. Run this command in a terminal on the
    computer of this Ollama ({PULL_SIZE_TEXT}), then look for the models again.
  </p>
  <div class="flex flex-wrap items-center gap-2">
    <code
      class="min-w-0 rounded-md border border-hair bg-card px-2 py-1 font-mono [overflow-wrap:anywhere] select-text"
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
  <p>{LM_STUDIO_EMPTY_TEXT}</p>
{:else}
  <p>
    The program at <span class="[overflow-wrap:anywhere]"
      >{program.address}</span
    > names no model.
  </p>
{/if}
