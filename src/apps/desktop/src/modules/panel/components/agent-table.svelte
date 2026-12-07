<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import type { Snippet } from "svelte";
  import { NAME_COLUMN, WIDE_COLUMN } from "./agent-columns";

  interface Props {
    /** The rows, one `AgentRow` for each agent. */
    children: Snippet;
  }

  let { children }: Props = $props();

  const header =
    "h-7 px-3 text-left text-xs font-medium whitespace-nowrap text-mut";
</script>

<div>
  <table class="w-full border-collapse text-ui text-fg">
    <!-- The stacked rows of a narrow view have no columns, so no heads. -->
    <thead class="max-md:hidden">
      <tr class="border-b border-hair">
        <th scope="col" class="{header} {NAME_COLUMN}">Agent</th>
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
