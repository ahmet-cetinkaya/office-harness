<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { DropdownMenu as DropdownMenuPrimitive } from "bits-ui";
  import { cn } from "../../utils";
  import { MENU_CONTENT_CLASS } from "../menu/menu-classes";

  let {
    ref = $bindable(null),
    class: className,
    sideOffset = 4,
    ...restProps
  }: DropdownMenuPrimitive.ContentProps = $props();
</script>

<DropdownMenuPrimitive.Portal>
  <DropdownMenuPrimitive.Content
    bind:ref
    {sideOffset}
    data-slot="dropdown-menu-content"
    class={cn(MENU_CONTENT_CLASS, className)}
    {...restProps}
  />
</DropdownMenuPrimitive.Portal>
