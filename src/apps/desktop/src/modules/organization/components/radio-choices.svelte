<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<!-- One question with mutually exclusive answers, as radio buttons. -->
<script lang="ts">
  import type { PlaceChoice } from "../models/place-choices";

  interface Props {
    legend: string;
    choices: readonly PlaceChoice[];
    value: string;
  }

  let { legend, choices, value = $bindable() }: Props = $props();

  const NAME = `choice-${crypto.randomUUID()}`;
</script>

<fieldset class="flex flex-col gap-2">
  <legend class="mb-1 text-ui font-medium text-fg">{legend}</legend>
  {#each choices as choice (choice.value)}
    <label class="flex items-center gap-2 text-ui text-fg">
      <input type="radio" name={NAME} value={choice.value} bind:group={value} />
      {choice.label}
    </label>
  {/each}
</fieldset>
