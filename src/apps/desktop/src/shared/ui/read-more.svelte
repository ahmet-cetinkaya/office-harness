<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<!-- A longer text that shows on request. -->
<script lang="ts">
  import type { Snippet } from "svelte";

  interface Props {
    /** What the text is about, for assistive tech. */
    about: string;
    children: Snippet;
  }

  let { about, children }: Props = $props();
</script>

<details class="text-xs text-mut">
  <summary class="w-fit cursor-pointer text-fg underline">
    Read more <span class="sr-only">about {about}</span>
  </summary>
  <div class="mt-1 flex flex-col gap-2">{@render children()}</div>
</details>
