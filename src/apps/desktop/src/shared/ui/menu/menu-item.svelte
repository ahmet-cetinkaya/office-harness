<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { DropdownMenu as MenuPrimitive } from "bits-ui";
  import { cn } from "../../utils";

  let {
    ref = $bindable(null),
    class: className,
    isDanger = false,
    ...restProps
  }: MenuPrimitive.ItemProps & {
    /** A remove action: its word says so, the danger tone only repeats it. */
    isDanger?: boolean;
  } = $props();
</script>

<!-- One item for both menus: the dropdown and the context menu share the
     item of bits-ui. The highlight is the window's focus mark (0033/FR-008). -->
<MenuPrimitive.Item
  bind:ref
  data-slot="menu-item"
  class={cn(
    "relative flex min-h-7 w-full cursor-default items-center rounded-md px-2 py-1 whitespace-nowrap outline-none select-none data-disabled:pointer-events-none data-disabled:opacity-50 data-highlighted:bg-s2 data-highlighted:shadow-[inset_0_0_0_2px_var(--foc)]",
    isDanger && "text-bad",
    className,
  )}
  {...restProps}
/>
