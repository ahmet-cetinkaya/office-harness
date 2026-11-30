<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { HookStatusSection } from "../../hook-status";
  import { SecretsSection } from "../../secrets";
  import { IdleSleepSection } from "../../sleep";
  import { WorktreeDependenciesSection } from "../../worktree-dependencies";
  import type { PanelStore } from "../state/panel-store.svelte";

  interface Props {
    store: PanelStore;
  }

  let { store }: Props = $props();

  const HEADING_ID = "settings-heading";

  const agents = $derived(
    store.office.snapshot.agents.map((agent) => ({
      id: agent.id,
      name: agent.name,
    })),
  );
</script>

<section aria-labelledby={HEADING_ID} class="flex flex-col gap-8">
  <h2
    id={HEADING_ID}
    tabindex="-1"
    class="text-xl font-semibold text-fg focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-foc"
  >
    Settings
  </h2>
  <IdleSleepSection controller={store.sleep} />
  <SecretsSection controller={store.secrets} {agents} />
  <HookStatusSection controller={store.hookStatus} />
  <WorktreeDependenciesSection controller={store.worktreeDependencies} />
</section>
