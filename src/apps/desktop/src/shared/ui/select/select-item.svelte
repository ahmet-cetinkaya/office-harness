<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { Select as SelectPrimitive } from "bits-ui";
  import { cn, type WithoutChild } from "../../utils";

  let {
    ref = $bindable(null),
    class: className,
    value,
    label,
    children: childrenProp,
    ...restProps
  }: WithoutChild<SelectPrimitive.ItemProps> = $props();
</script>

<!-- The highlight is the window's focus mark (0033/FR-008), drawn inside the
     option so that the list's edge does not clip it. -->
<SelectPrimitive.Item
  bind:ref
  {value}
  {label}
  data-slot="select-item"
  class={cn(
    "relative flex min-h-7 w-full cursor-default items-center rounded-md py-1 pr-8 pl-2 outline-none select-none data-disabled:pointer-events-none data-disabled:opacity-50 data-highlighted:bg-s2 data-highlighted:shadow-[inset_0_0_0_2px_var(--foc)]",
    className,
  )}
  {...restProps}
>
  {#snippet children({ selected, highlighted })}
    <span class="flex-1 whitespace-nowrap">
      {#if childrenProp}
        {@render childrenProp({ selected, highlighted })}
      {:else}
        {label || value}
      {/if}
    </span>
    {#if selected}
      <svg
        viewBox="0 0 20 20"
        class="absolute right-2 size-3.5"
        fill="none"
        stroke="currentColor"
        stroke-width="2"
        stroke-linecap="round"
        stroke-linejoin="round"
        aria-hidden="true"
      >
        <path d="M4 10.5l4 4 8-9" />
      </svg>
    {/if}
  {/snippet}
</SelectPrimitive.Item>
