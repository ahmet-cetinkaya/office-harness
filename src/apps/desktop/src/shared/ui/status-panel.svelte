<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import type { Snippet } from "svelte";

  interface Props {
    title: string;
    children: Snippet;
  }

  let { title, children }: Props = $props();
</script>

<section class="mx-auto flex max-w-xl flex-col gap-3 p-4">
  <h1 tabindex="-1" class="text-[13px] font-bold text-fg">{title}</h1>
  {@render children()}
</section>
