<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<!-- The models of the programs of one place to pick from (0120/FR-008). -->
<script lang="ts">
  import {
    distinctModels,
    isSamePick,
    type ModelProgram,
    type PickedModel,
  } from "../models/meaning";
  import { modelSizeText, PROGRAM_NAMES } from "../models/meaning-text";
  import ChoiceRow from "./choice-row.svelte";
  import ModelInstructions from "./model-instructions.svelte";

  interface Props {
    programs: readonly ModelProgram[];
    picked: PickedModel | null;
    /** The id of the question that the models answer. */
    labelledby: string;
    onpick: (picked: PickedModel) => void;
  }

  let { programs, picked, labelledby, onpick }: Props = $props();

  const groupName = $props.id();
  const withModels = $derived(
    programs.filter(({ models }) => models.length > 0),
  );
  const withoutModels = $derived(
    programs.filter(({ models }) => models.length === 0),
  );
</script>

{#if withModels.length > 0}
  <div
    role="radiogroup"
    aria-labelledby={labelledby}
    class="flex flex-col gap-2"
  >
    {#each withModels as program (program.address)}
      {#each distinctModels(program.models) as { name, size_bytes } (name)}
        {@const pick = { address: program.address, model: name }}
        <ChoiceRow
          {groupName}
          checked={isSamePick(picked, pick)}
          onpick={() => onpick(pick)}
        >
          <span class="min-w-0 flex-1 [overflow-wrap:anywhere]">
            <span class="font-medium">{name}</span>
            <span class="block text-xs text-mut">
              {PROGRAM_NAMES[program.program]}{#if program.program === "other"}
                at {program.address}{/if}
            </span>
          </span>
          {#if size_bytes !== null}
            <span class="shrink-0 text-mut">{modelSizeText(size_bytes)}</span>
          {/if}
        </ChoiceRow>
      {/each}
    {/each}
  </div>
{/if}
{#each withoutModels as program (program.address)}
  <ModelInstructions {program} />
{/each}
