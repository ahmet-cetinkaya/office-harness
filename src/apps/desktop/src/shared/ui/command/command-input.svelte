<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { Command as CommandPrimitive } from "bits-ui";
  import { cn } from "$shared/utils";
  import { FIELD_CLASS } from "../field-class";

  let {
    ref = $bindable(null),
    class: className,
    value = $bindable(""),
    ...restProps
  }: CommandPrimitive.InputProps = $props();
</script>

<div data-slot="command-input-wrapper" class="p-1 pb-0">
  <CommandPrimitive.Input
    bind:value
    bind:ref
    data-slot="command-input"
    class={cn(FIELD_CLASS, "w-full", className)}
    {...restProps}
  />
</div>
