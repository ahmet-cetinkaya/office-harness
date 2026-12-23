<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { secretPlaceholderText } from "./secret-placeholders";

  interface Props {
    /** The text that shows in the field above. */
    text: string;
  }

  let { text }: Props = $props();

  const note = $derived(secretPlaceholderText(text));
</script>

<!-- The region stays mounted, so a screen reader speaks the line when it
  appears (0096/FR-003). -->
<p role="status" class="text-xs break-words text-mut empty:hidden">{note}</p>
