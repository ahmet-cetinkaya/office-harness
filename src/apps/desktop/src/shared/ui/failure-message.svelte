<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  interface Props {
    lead: string;
    message: string;
    /** For a field's aria-describedby, when the message is about that field. */
    id?: string;
    /**
     * False when another live region already speaks this text, so a screen
     * reader hears it once.
     */
    isAnnounced?: boolean;
  }

  let { lead, message, id, isAnnounced = true }: Props = $props();
</script>

<!-- The lead words carry the meaning, so the red tint is not the only cue. -->
<p
  {id}
  role={isAnnounced ? "alert" : undefined}
  class="rounded-md border border-red-700 bg-red-50 p-3 text-sm whitespace-pre-line text-red-900"
>
  <strong>{lead}</strong>
  {message}
</p>
