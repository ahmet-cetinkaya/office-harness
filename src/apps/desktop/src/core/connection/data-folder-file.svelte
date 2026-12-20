<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { writeText } from "@tauri-apps/plugin-clipboard-manager";
  import Button from "$shared/ui/button.svelte";
  import { defaultDataFolderFile } from "./data-folder-place";

  interface Props {
    /** The sentence before the place, such as what the file holds. */
    lead: string;
    fileName: string;
  }

  let { lead, fileName }: Props = $props();

  const COPIED_TEXT = "Copied";
  const NOT_COPIED_TEXT = "Not copied. Select the text to copy it.";

  const place = $derived(defaultDataFolderFile(fileName));
  let copyResult = $state("");

  async function copyPlace(): Promise<void> {
    try {
      await writeText(place);
      copyResult = COPIED_TEXT;
    } catch {
      copyResult = NOT_COPIED_TEXT;
    }
  }
</script>

<div class="flex flex-col gap-2">
  <p class="text-mut">{lead}</p>
  <div class="flex items-start gap-2">
    <code
      class="min-w-0 flex-1 rounded-md border border-line bg-input px-2.5 py-1 font-mono text-ui break-all text-fg select-all"
      >{place}</code
    >
    <Button variant="secondary" onclick={() => void copyPlace()}>Copy</Button>
  </div>
  <p role="status" class="min-h-[1lh] text-xs text-mut">{copyResult}</p>
</div>
