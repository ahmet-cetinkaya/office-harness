<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { Command as CommandPrimitive } from "bits-ui";
  import { cn } from "$shared/utils";

  let {
    ref = $bindable(null),
    class: className,
    children,
    ...restProps
  }: CommandPrimitive.ItemProps = $props();
</script>

<CommandPrimitive.Item
  bind:ref
  data-slot="command-item"
  class={cn(
    "relative flex cursor-default items-center gap-2 rounded-sm px-2 py-1.5 text-ui outline-hidden select-none data-disabled:pointer-events-none data-disabled:opacity-50 data-selected:bg-s2",
    className,
  )}
  {...restProps}
>
  {@render children?.()}
</CommandPrimitive.Item>
