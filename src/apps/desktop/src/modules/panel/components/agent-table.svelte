<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import type { Snippet } from "svelte";
  import { WIDE_COLUMN } from "./agent-columns";

  interface Props {
    /** The rows, one `AgentRow` for each agent. */
    children: Snippet;
  }

  let { children }: Props = $props();

  const header = "px-3 py-1.5 text-left text-xs font-medium text-mut";
</script>

<div class="rounded-md border border-line bg-card">
  <table class="w-full border-collapse text-sm text-fg">
    <!-- The stacked rows of a narrow view have no columns, so no heads. -->
    <thead class="max-md:hidden">
      <tr class="border-b border-line">
        <th scope="col" class={header}>Agent</th>
        <th scope="col" class={header}>Status</th>
        <th scope="col" class="{header} {WIDE_COLUMN}">Role</th>
        <th scope="col" class="{header} {WIDE_COLUMN}">Team</th>
        <th scope="col" class={header}>Project</th>
        <th scope="col" class={header}>Last line</th>
      </tr>
    </thead>
    <tbody>
      {@render children()}
    </tbody>
  </table>
</div>
