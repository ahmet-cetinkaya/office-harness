<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import SelectField from "$shared/ui/select-field.svelte";

  interface Props {
    label: string;
    /** The value that the office holds now. */
    value: string;
    options: { value: string; label: string }[];
    /** Sends the choice; answers whether the office kept it. */
    onchoose: (value: string) => Promise<boolean>;
  }

  let { label, value, options, onchoose }: Props = $props();

  // The field shows a choice at once, and goes back to what the office holds
  // when the choice was not kept.
  let shown = $derived(value);

  async function choose(next: string): Promise<void> {
    if (next === value) return;
    const isKept = await onchoose(next);
    if (!isKept) shown = value;
  }
</script>

<SelectField
  {label}
  {options}
  size="compact"
  bind:value={shown}
  onchange={(next) => void choose(next)}
/>
