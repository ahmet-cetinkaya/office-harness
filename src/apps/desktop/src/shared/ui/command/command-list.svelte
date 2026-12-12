<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { Command as CommandPrimitive } from "bits-ui";
  import { cn } from "$shared/utils";

  let {
    ref = $bindable(null),
    class: className,
    children,
    ...restProps
  }: CommandPrimitive.ListProps = $props();
</script>

<CommandPrimitive.List
  bind:ref
  data-slot="command-list"
  class={cn(
    "max-h-72 scroll-py-1 overflow-x-hidden overflow-y-auto outline-none",
    className,
  )}
  {...restProps}
>
  <!-- The search input names the viewport in aria-controls. -->
  <CommandPrimitive.Viewport>{@render children?.()}</CommandPrimitive.Viewport>
</CommandPrimitive.List>
