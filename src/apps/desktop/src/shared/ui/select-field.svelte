<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { FIELD_CLASS } from "./field-class";

  interface Option {
    value: string;
    label: string;
  }

  interface Props {
    label: string;
    value: string;
    options: Option[];
    /** Runs with the new value after each change. The caller still binds. */
    onchange?: (value: string) => void;
    /** The id of the message that refuses this field's value, when it does. */
    errorId?: string;
  }

  let {
    label,
    value = $bindable(),
    options,
    onchange,
    errorId,
  }: Props = $props();

  const id = $props.id();
</script>

<div class="flex flex-col gap-1">
  <label for={id} class="text-sm font-medium text-neutral-900">{label}</label>
  <select
    {id}
    bind:value
    aria-describedby={errorId}
    aria-invalid={errorId === undefined ? undefined : "true"}
    class={FIELD_CLASS}
    onchange={() => onchange?.(value)}
  >
    {#each options as option (option.value)}
      <option value={option.value}>{option.label}</option>
    {/each}
  </select>
</div>
