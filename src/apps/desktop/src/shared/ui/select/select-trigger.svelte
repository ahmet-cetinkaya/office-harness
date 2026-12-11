<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { Select as SelectPrimitive } from "bits-ui";
  import { cn, type WithoutChild } from "../../utils";

  let {
    ref = $bindable(null),
    class: className,
    children,
    ...restProps
  }: WithoutChild<SelectPrimitive.TriggerProps> = $props();
</script>

<SelectPrimitive.Trigger
  bind:ref
  data-slot="select-trigger"
  class={cn(
    "flex w-full items-center justify-between gap-2 text-left whitespace-nowrap select-none disabled:cursor-not-allowed disabled:opacity-50",
    className,
  )}
  {...restProps}
>
  <span class="truncate">{@render children?.()}</span>
  <svg
    viewBox="0 0 20 20"
    class="size-3.5 shrink-0 text-mut"
    fill="none"
    stroke="currentColor"
    stroke-width="1.75"
    stroke-linecap="round"
    stroke-linejoin="round"
    aria-hidden="true"
  >
    <path d="M5 8l5 5 5-5" />
  </svg>
</SelectPrimitive.Trigger>
