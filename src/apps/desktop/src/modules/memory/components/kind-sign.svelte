<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<!-- The shape of a kind, as its dots have it in the graph. -->
<script lang="ts">
  import type { EntryKind } from "../models/memory-item";

  interface Props {
    kind: EntryKind;
    /** A waiting entry is a ring that is not filled. */
    isWaiting?: boolean;
  }

  let { kind, isWaiting = false }: Props = $props();

  const SHAPES: Record<EntryKind, string> = {
    fact: "M10 3.5a6.5 6.5 0 1 0 0 13 6.5 6.5 0 0 0 0-13z",
    decision: "M10 2.2l7.8 7.8-7.8 7.8L2.2 10z",
    "how-to": "M4 4h12v12H4z",
    warning: "M10 2.8l8 13.4H2z",
  };
  const COLORS: Record<EntryKind, string> = {
    fact: "text-kind-fact",
    decision: "text-kind-decision",
    "how-to": "text-kind-how-to",
    warning: "text-kind-warning",
  };
</script>

<svg
  aria-hidden="true"
  viewBox="0 0 20 20"
  class="h-[11px] w-[11px] shrink-0 {isWaiting
    ? 'fill-none stroke-acc stroke-[2.6] [stroke-dasharray:4_3]'
    : `fill-current stroke-none ${COLORS[kind]}`}"
>
  <path d={SHAPES[kind]} />
</svg>
