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
  class="rounded-md border border-bad bg-bad-bg px-3 py-2 text-ui whitespace-pre-line text-bad"
>
  <strong>{lead}</strong>
  {message}
</p>
