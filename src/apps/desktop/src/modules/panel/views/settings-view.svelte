<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { CodeEditorSection } from "../../code-editor";
  import { HookStatusSection } from "../../hook-status";
  import { SecretsSection } from "../../secrets";
  import { ShortcutsSection } from "../../shortcuts";
  import { IdleSleepSection } from "../../sleep";
  import { TerminalSection } from "../../terminal";
  import { TokenSection } from "../../token";
  import { WorktreeDependenciesSection } from "../../worktree-dependencies";
  import type { PanelStore } from "../state/panel-store.svelte";

  interface Props {
    store: PanelStore;
    /** Speaks a text through the window's one live region. */
    onannounce: (text: string) => void;
  }

  let { store, onannounce }: Props = $props();

  const HEADING_ID = "settings-heading";

  const agents = $derived(
    store.office.snapshot.agents.map((agent) => ({
      id: agent.id,
      name: agent.name,
    })),
  );
</script>

<section aria-labelledby={HEADING_ID} class="flex max-w-3xl flex-col gap-4">
  <h1
    id={HEADING_ID}
    tabindex="-1"
    class="flex min-h-10 items-center text-ui font-bold text-fg"
  >
    Settings
  </h1>
  <IdleSleepSection controller={store.sleep} />
  <SecretsSection controller={store.secrets} {agents} {onannounce} />
  <HookStatusSection controller={store.hookStatus} />
  <WorktreeDependenciesSection controller={store.worktreeDependencies} />
  <ShortcutsSection client={store.office.client} />
  <TerminalSection client={store.office.client} />
  <TokenSection controller={store.token} />
  <CodeEditorSection client={store.office.client} />
</section>
