<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  interface Props {
    name: string;
  }

  let { name }: Props = $props();
</script>

<section class="flex flex-col gap-2 p-6" aria-labelledby="pending-view-name">
  <h2 id="pending-view-name" class="text-lg font-medium text-fg">{name}</h2>
  <p class="text-sm text-mut">
    This view has no screen of its own yet. Its functions are in the Agents
    view.
  </p>
</section>
