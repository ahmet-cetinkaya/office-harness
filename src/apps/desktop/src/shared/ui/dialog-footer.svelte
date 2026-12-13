<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import type { Snippet } from "svelte";

  interface Props {
    /** The actions that submit, confirm, or end the dialog (0045 A2). */
    children: Snippet;
  }

  let { children }: Props = $props();
</script>

<!-- Sticky at the end of the scrolling dialog body, so the actions stay in
view and stay inside their form, where Enter still submits (0045/FR-001).
A sticky box stops at the body's padding, not at its edge, so the body
drops its bottom padding while it holds a footer: a negative margin here
would let the footer climb over the last line of the body. -->
<div
  data-dialog-footer
  class="sticky bottom-0 -mx-[18px] mt-auto flex flex-wrap gap-3 border-t border-line bg-s1 px-[18px] py-3"
>
  {@render children()}
</div>
