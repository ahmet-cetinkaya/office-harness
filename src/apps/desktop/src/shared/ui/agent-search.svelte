<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  interface Props {
    /** The text to search for; the window keeps it across views (0031/A5). */
    value: string;
  }

  let { value = $bindable() }: Props = $props();
</script>

<div class="flex flex-col gap-1">
  <label for="agent-search" class="text-sm font-medium text-fg">
    Search agents
  </label>
  <input
    id="agent-search"
    bind:value
    type="search"
    autocomplete="off"
    class="min-h-11 w-64 rounded-md border border-line bg-card px-3 py-2 text-sm text-fg focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-foc"
  />
</div>
