<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  interface Props {
    /** The text to announce, or null for none. */
    announcement: string | null;
    /** `status` for a region that speaks only after the user acts. */
    role?: "status";
    /** Changes with each announcement, so the same text is spoken again. */
    count?: number;
  }

  let { announcement, role, count = 0 }: Props = $props();
</script>

<!-- A screen-reader-only polite region that stays mounted. Each new text, or
  the same text again, is a new node, the form that a screen reader is most
  likely to report. On Linux, WebKitGTK 2.54 updates the accessibility tree
  but sends no live-region, text-change, or announcement event to AT-SPI, so
  Orca speaks no markup of this kind (14 markups tried, see
  docs/mvp-readiness.md). The markup stays, because it is correct for other
  screen readers and no other markup helps Orca. -->
<p aria-live="polite" aria-atomic="true" {role} class="sr-only">
  {#key `${count}:${announcement}`}<span>{announcement ?? ""}</span>{/key}
</p>
