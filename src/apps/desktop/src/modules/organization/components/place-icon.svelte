<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { PLACE_ICON_PATHS, type PlaceKind } from "../models/place-icons";

  interface Props {
    kind: PlaceKind;
  }

  let { kind }: Props = $props();
</script>

<!-- Decorative: the row and the heading say the kind in text for screen readers. -->
<svg
  aria-hidden="true"
  data-place-icon={kind}
  viewBox="0 0 20 20"
  class="h-[15px] w-[15px] shrink-0 fill-none stroke-current stroke-[1.6] text-mut"
  stroke-linecap="round"
  stroke-linejoin="round"
>
  <path d={PLACE_ICON_PATHS[kind]} />
</svg>
