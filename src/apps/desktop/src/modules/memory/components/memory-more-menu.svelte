<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<!-- The actions on the whole memory: undo an agent, and export (0101 US4). -->
<script lang="ts">
  import { tick } from "svelte";
  import { exportMemoryFolder, toCoreRequestError } from "../../../core/api";
  import * as DropdownMenu from "$shared/ui/dropdown-menu";
  import type { MemoryScope } from "../models/memory-scope";
  import type { MemoryTabController } from "../state/memory-tab-controller";
  import UndoDialog from "./undo-dialog.svelte";

  interface Props {
    tab: MemoryTabController;
    scope: MemoryScope;
    /** Shows and speaks what an action did. */
    onresult: (text: string) => void;
    /** Shows and speaks why the export wrote nothing. */
    onfailure: (text: string) => void;
  }

  let { tab, scope, onresult, onfailure }: Props = $props();

  let trigger = $state<HTMLButtonElement | null>(null);
  let isUndoOpen = $state(false);
  let isExporting = $state(false);

  async function closeUndo(result: string | null): Promise<void> {
    isUndoOpen = false;
    if (result !== null) onresult(result);
    await tick();
    trigger?.focus();
  }

  async function exportFolder(): Promise<void> {
    if (isExporting) return;
    isExporting = true;
    try {
      const written = await exportMemoryFolder(scope);
      // Null: the person closed the folder dialog.
      if (written === null) return;
      const files = written.file_count === 1 ? "file" : "files";
      onresult(
        `${written.file_count} ${files} written to ${written.folder}. Proposals, archived entries, and earlier versions are not in them.`,
      );
    } catch (rejection) {
      onfailure(toCoreRequestError(rejection).message);
    } finally {
      isExporting = false;
    }
  }
</script>

<DropdownMenu.Root>
  <DropdownMenu.Trigger
    bind:ref={trigger}
    class="min-h-6 rounded-md border border-line bg-card px-2 text-xs font-medium text-fg hover:bg-s2"
  >
    More
  </DropdownMenu.Trigger>
  <DropdownMenu.Content align="end">
    <DropdownMenu.Item onSelect={() => (isUndoOpen = true)}>
      Undo an agent
    </DropdownMenu.Item>
    <DropdownMenu.Item onSelect={() => void exportFolder()}>
      Export to a folder
    </DropdownMenu.Item>
  </DropdownMenu.Content>
</DropdownMenu.Root>
{#if isUndoOpen}
  <UndoDialog
    {tab}
    ondone={(text) => void closeUndo(text)}
    oncancel={() => void closeUndo(null)}
  />
{/if}
