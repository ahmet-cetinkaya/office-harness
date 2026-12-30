<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<!-- One answer to a question of the dialog; the whole row takes the press. -->
<script lang="ts">
  import type { Snippet } from "svelte";

  interface Props {
    /** The name that the answers to one question share. */
    groupName: string;
    checked: boolean;
    onpick: () => void;
    children: Snippet;
  }

  let { groupName, checked, onpick, children }: Props = $props();
</script>

<label
  class="flex min-h-[38px] min-w-0 cursor-pointer items-center gap-2.5 rounded-md border border-line bg-card px-3 py-1.5 text-fg not-has-checked:hover:bg-s2 has-checked:border-pri has-checked:shadow-[inset_0_0_0_1px_var(--pri)]"
>
  <input
    type="radio"
    name={groupName}
    class="shrink-0 accent-pri"
    {checked}
    onchange={onpick}
  />
  {@render children()}
</label>
