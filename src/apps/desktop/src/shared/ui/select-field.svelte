<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import {
    COMPACT_FIELD_CLASS,
    FIELD_CLASS,
    QUIET_FIELD_CLASS,
  } from "./field-class";
  import * as Select from "./select";

  interface Option {
    value: string;
    label: string;
    /** Text in the list that nobody can choose, such as a state. */
    isDisabled?: boolean;
  }

  interface Props {
    label: string;
    value: string;
    options: Option[];
    /** Runs with the new value after each change. The caller still binds. */
    onchange?: (value: string) => void;
    /** The id of the message that refuses this field's value, when it does. */
    errorId?: string;
    /** "compact" is the one-row field of the Office header, its label read by
     *  assistive technology only. "quiet" is a compact field without a
     *  box, for a property row. */
    size?: "default" | "compact" | "quiet";
    /** The id of the text that describes the field. */
    descriptionId?: string;
    /** What the closed field shows for a value that is not an option. */
    unlistedText?: string;
    isDisabled?: boolean;
    onopen?: () => void;
  }

  let {
    label,
    value = $bindable(),
    options,
    onchange,
    errorId,
    size = "default",
    descriptionId,
    unlistedText = "",
    isDisabled = false,
    onopen,
  }: Props = $props();

  const TRIGGER_CLASS = {
    default: FIELD_CLASS,
    compact: COMPACT_FIELD_CLASS,
    quiet: QUIET_FIELD_CLASS,
  };

  const id = $props.id();
  const labelId = `${id}-label`;
  let trigger = $state<HTMLButtonElement | null>(null);

  const chosenLabel = $derived(
    options.find((option) => option.value === value)?.label ?? unlistedText,
  );
  const describedBy = $derived(
    [descriptionId, errorId].filter((reference) => reference).join(" ") ||
      undefined,
  );
  // A modal dialog makes the rest of the window inert, so a list opened from
  // a field in a dialog must open inside that dialog to take input (0046/FR-005).
  const listParent = $derived(trigger?.closest("dialog") ?? "body");
</script>

<div class={size === "default" ? "flex flex-col gap-1" : undefined}>
  <label
    id={labelId}
    for={id}
    class={size === "default" ? "text-ui font-semibold text-fg" : "sr-only"}
    >{label}</label
  >
  <Select.Root
    type="single"
    bind:value
    items={options}
    disabled={isDisabled}
    onValueChange={(next) => onchange?.(next)}
    onOpenChange={(isOpen) => isOpen && onopen?.()}
  >
    <Select.Trigger
      bind:ref={trigger}
      {id}
      data-value={value}
      aria-describedby={describedBy}
      aria-invalid={errorId === undefined ? undefined : "true"}
      class={TRIGGER_CLASS[size]}>{chosenLabel}</Select.Trigger
    >
    <Select.Content aria-labelledby={labelId} portalProps={{ to: listParent }}>
      {#each options as option (option.value)}
        <Select.Item
          value={option.value}
          label={option.label}
          disabled={option.isDisabled}
        />
      {/each}
    </Select.Content>
  </Select.Root>
</div>
