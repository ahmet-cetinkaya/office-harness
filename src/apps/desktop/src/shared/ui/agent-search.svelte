<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { COMPACT_FIELD_CLASS } from "./field-class";

  interface Props {
    /** The text to search for; the window keeps it across views (0031/A5). */
    value: string;
  }

  let { value = $bindable() }: Props = $props();
</script>

<!-- 192 px keeps the Office header to one row beside the agent region (0051/FR-001). -->
<div>
  <label for="agent-search" class="sr-only">Search agents</label>
  <input
    id="agent-search"
    bind:value
    type="search"
    autocomplete="off"
    placeholder="Search agents"
    class="{COMPACT_FIELD_CLASS} w-48 placeholder:text-mut"
  />
</div>
