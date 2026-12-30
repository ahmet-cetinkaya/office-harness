<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<!-- How the graph feels: three values that the window keeps (0119/FR-014). -->
<script lang="ts">
  import Button from "$shared/ui/button.svelte";
  import * as Popover from "$shared/ui/popover";
  import {
    DEFAULT_STRENGTHS,
    STRENGTH_NAMES,
    STRENGTH_RANGES,
    STRENGTH_STEP,
    type GraphStrengths,
  } from "../models/graph-strengths";

  interface Props {
    strengths: GraphStrengths;
    onchange: (strengths: GraphStrengths) => void;
    triggerClass: string;
  }

  let { strengths, onchange, triggerClass }: Props = $props();

  const uid = $props.id();
  const isDefault = $derived(
    STRENGTH_NAMES.every((name) => strengths[name] === DEFAULT_STRENGTHS[name]),
  );
</script>

<Popover.Root>
  <Popover.Trigger
    class={triggerClass}
    aria-label="Graph settings"
    title="Graph settings"
  >
    <svg
      aria-hidden="true"
      viewBox="0 0 20 20"
      class="h-[15px] w-[15px] fill-none stroke-current stroke-[1.6]"
      stroke-linecap="round"
      stroke-linejoin="round"
    >
      <path
        d="M3 6h7M14 6h3M12 4a2 2 0 1 1 0 4 2 2 0 0 1 0-4zM3 14h3M10 14h7M8 12a2 2 0 1 1 0 4 2 2 0 0 1 0-4z"
      />
    </svg>
  </Popover.Trigger>
  <Popover.Content align="start" side="right" aria-label="Graph settings">
    {#each STRENGTH_NAMES as name (name)}
      {@const { label, least, most } = STRENGTH_RANGES[name]}
      {@const id = `${uid}-${name}`}
      <div class="flex items-center gap-2">
        <label for={id} class="w-16">{label}</label>
        <input
          {id}
          type="range"
          min={least}
          max={most}
          step={STRENGTH_STEP}
          value={strengths[name]}
          aria-valuetext={strengths[name].toFixed(1)}
          class="min-h-6 min-w-0 flex-1 accent-pri"
          oninput={(event) =>
            onchange({
              ...strengths,
              [name]: event.currentTarget.valueAsNumber,
            })}
        />
        <span aria-hidden="true" class="w-6 text-right text-mut"
          >{strengths[name].toFixed(1)}</span
        >
      </div>
    {/each}
    <div>
      <Button
        variant="secondary"
        size="compact"
        disabled={isDefault}
        onclick={() => onchange(DEFAULT_STRENGTHS)}
      >
        Reset
      </Button>
    </div>
  </Popover.Content>
</Popover.Root>
