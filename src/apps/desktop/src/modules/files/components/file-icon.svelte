<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { FILE_ICON_PATHS } from "../models/file-icons";
  import type { FileType } from "../models/file-view";

  interface Props {
    type: FileType;
  }

  let { type }: Props = $props();
</script>

<!-- Decorative: the row names its kind in text for screen readers. -->
<svg
  aria-hidden="true"
  data-file-type={type}
  viewBox="0 0 20 20"
  class="h-3.5 w-3.5 shrink-0 fill-none stroke-current stroke-[1.5] text-mut"
  stroke-linecap="round"
  stroke-linejoin="round"
>
  <path d={FILE_ICON_PATHS[type]} />
</svg>
