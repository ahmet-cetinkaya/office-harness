<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { Select as SelectPrimitive } from "bits-ui";
  import type { ComponentProps } from "svelte";
  import {
    cn,
    type WithoutChild,
    type WithoutChildrenOrChild,
  } from "../../utils";
  import SelectPortal from "./select-portal.svelte";

  let {
    ref = $bindable(null),
    class: className,
    sideOffset = 4,
    portalProps,
    children,
    preventScroll = true,
    ...restProps
  }: WithoutChild<SelectPrimitive.ContentProps> & {
    portalProps?: WithoutChildrenOrChild<ComponentProps<typeof SelectPortal>>;
  } = $props();
</script>

<SelectPortal {...portalProps}>
  <SelectPrimitive.Content
    bind:ref
    {sideOffset}
    {preventScroll}
    data-slot="select-content"
    class={cn(
      "relative z-50 max-h-(--bits-select-content-available-height) min-w-(--bits-select-anchor-width) overflow-x-hidden overflow-y-auto rounded-md border border-line bg-card p-1 text-ui text-fg shadow-md outline-none",
      className,
    )}
    {...restProps}
  >
    <SelectPrimitive.Viewport>
      {@render children?.()}
    </SelectPrimitive.Viewport>
  </SelectPrimitive.Content>
</SelectPortal>
