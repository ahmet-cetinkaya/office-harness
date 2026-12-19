<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import StatusPanel from "$shared/ui/status-panel.svelte";
</script>

<StatusPanel title="The office server is busy" icon="busy">
  <p role="status" class="text-mut">
    The office server is serving other windows. The app tries again on its own,
    so you can wait here.
  </p>
</StatusPanel>
