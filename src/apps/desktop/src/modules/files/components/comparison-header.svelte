<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import {
    comparisonHeader,
    type ComparedAnswer,
  } from "../models/branch-compare";

  interface Props {
    answer: ComparedAnswer;
  }

  let { answer }: Props = $props();
</script>

<ul aria-label="Comparison with the base" class="flex flex-col text-ui text-fg">
  {#each comparisonHeader(answer) as line (line)}
    <li class="break-all">{line}</li>
  {/each}
</ul>
