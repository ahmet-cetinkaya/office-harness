<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  interface Props {
    /** "small" for the navigation header, "large" for the About view. */
    size?: "small" | "large";
  }

  let { size = "small" }: Props = $props();

  const sizes = {
    small: "h-[22px] w-[22px] rounded-[5px] text-xs",
    large: "h-14 w-14 rounded-xl text-2xl",
  };
</script>

<!-- A token colour, not the mockup's orange: 0032/FR-001 allows no vendor
     brand colour in the app's own art. -->
<span
  aria-hidden="true"
  class="flex shrink-0 items-center justify-center bg-acc font-bold text-acc-ink {sizes[
    size
  ]}">oh</span
>
