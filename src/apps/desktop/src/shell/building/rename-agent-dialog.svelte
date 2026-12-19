<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<!--
  The rename of an agent from the Office menu (0075/D3). It holds the field
  and the request of the Organization row's rename, so the wire request and
  the refusal text are the same: Enter saves, Escape keeps the old name.
-->
<script lang="ts">
  import Dialog from "$shared/ui/dialog.svelte";
  import type { HierarchyController } from "../../modules/hierarchy";
  import { RenameField, renameTarget } from "../../modules/organization";
  import type { PanelStore } from "../../modules/panel";

  interface Props {
    agentId: string;
    /** The name shown now; it follows a rename in another window. */
    agentName: string;
    store: PanelStore;
    hierarchy: HierarchyController;
    /** The saved name, or null when the old name stays. */
    onclose: (savedName: string | null) => void;
  }

  let { agentId, agentName, store, hierarchy, onclose }: Props = $props();
</script>

<Dialog title="Rename agent" onclose={() => onclose(null)}>
  <RenameField
    label={`New name for agent ${agentName}`}
    currentName={agentName}
    rename={(name, expectedName) =>
      renameTarget(
        { kind: "agent", id: agentId },
        name,
        expectedName,
        store,
        hierarchy,
      )}
    {onclose}
    onleave={() => {
      // The dialog keeps the field while focus moves to its Close button.
    }}
  />
</Dialog>
