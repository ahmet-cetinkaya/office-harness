<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import ReportButton from "./report-button.svelte";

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
    /**
     * False when the message is not an error display: a check on an input or
     * a choice (0072, Terms). Such a message has no Report button.
     */
    isReportable?: boolean;
  }

  let {
    lead,
    message,
    id,
    isAnnounced = true,
    isReportable = true,
  }: Props = $props();
  // A message that a field describes is a check on that field, not an error
  // display. The lead is a text that the app owns, so it is the fixed name of
  // the report (0072/FR-005); the message is never part of it.
  const hasReport = $derived(isReportable && id === undefined);
  let element = $state<HTMLParagraphElement | null>(null);

  // In a dialog the message sits at the end of the scrolling body, so a new
  // one scrolls into view above the footer (0045/FR-005).
  $effect(() => {
    void message;
    if (element?.closest("[data-dialog-body]"))
      element.scrollIntoView({ block: "nearest" });
  });
</script>

<!-- The lead words carry the meaning, so the red tint is not the only cue. -->
{#snippet paragraph(extraClass: string)}
  <p
    bind:this={element}
    {id}
    role={isAnnounced ? "alert" : undefined}
    class="rounded-md border border-bad bg-bad-bg px-3 py-2 text-ui whitespace-pre-line text-bad {extraClass}"
  >
    <strong>{lead}</strong>
    {message}
  </p>
{/snippet}

{#if hasReport}
  <!-- The button stands beside the message, so its name is not announced with it. -->
  <div class="flex items-start gap-2">
    {@render paragraph("min-w-0 flex-1")}
    <ReportButton name={lead} />
  </div>
{:else}
  {@render paragraph("")}
{/if}
