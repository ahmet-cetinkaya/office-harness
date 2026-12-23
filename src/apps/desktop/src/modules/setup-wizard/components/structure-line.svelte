<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { structureText } from "../models/setup-texts";

  interface Props {
    /** The structure setting now; null while unknown. */
    canChangeStructure: boolean | null;
  }

  let { canChangeStructure }: Props = $props();
</script>

{#if canChangeStructure !== null}
  <p class="text-ui text-mut">{structureText(canChangeStructure)}</p>
{/if}
