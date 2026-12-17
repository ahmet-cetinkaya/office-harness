<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import {
    openReport,
    type ReportReason,
  } from "../../modules/report/models/report-request.svelte";

  interface Props {
    /** The fixed name of the error display (0072/FR-005), never inserted text. */
    name: string;
    /** The reason of the error of the Unavailable scene, when it is one. */
    reason?: ReportReason;
    /** True on the error of the Unavailable scene (0072/FR-003). */
    showText?: boolean;
  }

  let { name, reason, showText = false }: Props = $props();

  const LABEL = "Report this problem";
</script>

<button
  type="button"
  title={LABEL}
  aria-label={LABEL}
  data-report-button
  onclick={() => openReport({ name, reason })}
  class="inline-flex min-h-6 items-center gap-1 rounded-md border border-line bg-card px-2 text-xs font-medium text-fg hover:bg-s2"
>
  <svg
    aria-hidden="true"
    viewBox="0 0 16 16"
    width="14"
    height="14"
    fill="none"
    stroke="currentColor"
    stroke-width="1.5"
    stroke-linecap="round"
    stroke-linejoin="round"
  >
    <path d="M3 14V2.5M3 3h8.5l-1.5 3 1.5 3H3" />
  </svg>
  {#if showText}<span>{LABEL}</span>{/if}
</button>
