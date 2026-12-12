<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<!--
  The style of the Office view as two radio buttons, so that the arrow keys
  move between the choices and a screen reader names the group (0051/FR-001).
-->
<script lang="ts">
  import { OFFICE_STYLES, type OfficeStyle } from "../../modules/notification";

  interface Props {
    value: OfficeStyle;
    onchange: (style: OfficeStyle) => void;
  }

  let { value, onchange }: Props = $props();

  const GROUP_NAME = "office-style";
  const LABELS: Record<OfficeStyle, string> = {
    isometric: "Isometric",
    flat: "Flat",
  };
</script>

<fieldset class="flex items-center gap-1 text-xs" data-office-style-control>
  <legend class="sr-only">Style</legend>
  <span aria-hidden="true" class="mr-1 text-mut">Style</span>
  {#each OFFICE_STYLES as style (style)}
    <label
      class="flex min-h-6 items-center gap-1 rounded-md border border-hair px-2 text-fg has-checked:border-pri has-checked:font-semibold"
    >
      <input
        type="radio"
        name={GROUP_NAME}
        value={style}
        checked={value === style}
        onchange={() => onchange(style)}
      />
      {LABELS[style]}
    </label>
  {/each}
</fieldset>
