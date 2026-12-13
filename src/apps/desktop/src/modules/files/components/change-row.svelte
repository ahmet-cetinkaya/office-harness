<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import {
    changeKindText,
    visibleLine,
    type ChangedFile,
  } from "../models/file-view";

  interface Props {
    file: ChangedFile;
    isSelected: boolean;
    onopen: (file: ChangedFile) => void;
  }

  let { file, isSelected, onopen }: Props = $props();
</script>

<li>
  <button
    type="button"
    aria-current={isSelected}
    class="flex min-h-7 w-full flex-col items-start justify-center px-3 py-1 text-left text-ui text-fg hover:bg-s2 aria-[current=true]:bg-pri/15"
    onclick={() => onopen(file)}
  >
    <span class="break-all">
      <span class="font-medium">{changeKindText(file.kind)}</span>
      {visibleLine(file.path)}
    </span>
    {#if file.old_path !== null}
      <span class="text-xs break-all text-mut">
        from {visibleLine(file.old_path)}
      </span>
    {/if}
  </button>
</li>
