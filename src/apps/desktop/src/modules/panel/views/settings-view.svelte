<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import type { Snippet } from "svelte";
  import { VIEW_BODY_CLASS } from "$shared/ui/view-body-class";
  import ViewHeader from "$shared/ui/view-header.svelte";
  import { OfficeBackupSection } from "../../backup";
  import { AgentLanguageSection } from "../../agent-language";
  import { CeoGuideSection } from "../../ceo-guide";
  import { CodeEditorSection } from "../../code-editor";
  import { SafetySection } from "../../hold";
  import { HookStatusSection } from "../../hook-status";
  import { IconColorSection } from "../../icon-color";
  import { OfficeLightSection } from "../../office-light";
  import { SearchByMeaningSection } from "../../search-by-meaning";
  import { SecretsSection } from "../../secrets";
  import { ShortcutsSection } from "../../shortcuts";
  import { SetupGuideCard } from "../../setup-wizard";
  import { IdleSleepSection } from "../../sleep";
  import { TerminalSection } from "../../terminal";
  import { ThemeChoiceSection } from "../../theme-choice";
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
  // The order and words of the groups (0049/FR-001 as 0083 modified it).
  const GROUPS = {
    safety: {
      id: "settings-safety-heading",
      title: "Safety",
      description: "Hold the office, and the limits of agents and schedules.",
    },
    agents: {
      id: "settings-agents-heading",
      title: "Agents",
      description:
        "How agents sleep, report their status, share packages, and search the memory.",
    },
    editor: {
      id: "settings-editor-heading",
      title: "Editor and terminal",
      description:
        "How you open folders, how terminals look, and which keys run actions.",
    },
    appearance: {
      id: "settings-appearance-heading",
      title: "Appearance",
      description:
        "Light or dark, the light of the office, and the colors of the app icon and the window.",
    },
    security: {
      id: "settings-security-heading",
      title: "Security",
      description:
        "Keys that agents read, the token of this office, and its backup file.",
    },
  } as const;

  // The sections read the office once when they mount, so an import mounts
  // them again; a stale form would otherwise write the old values back
  // (0061 D17). The backup section stays, because it shows the result.
  let replaceCount = $state(0);
  $effect(() => store.backup.whenReplaced(() => (replaceCount += 1)));

  const agents = $derived(
    store.office.snapshot.agents.map((agent) => ({
      id: agent.id,
      name: agent.name,
    })),
  );
</script>

<section aria-labelledby={HEADING_ID} class="flex flex-col">
  <ViewHeader headingId={HEADING_ID} title="Settings" />
  <div class={VIEW_BODY_CLASS}>
    <div class="flex max-w-3xl flex-col gap-6">
      {#key replaceCount}
        {@render group(GROUPS.safety, safetyGroup)}
        {@render group(GROUPS.agents, agentsGroup)}
        {@render group(GROUPS.editor, editorGroup)}
      {/key}
      {@render group(GROUPS.appearance, appearanceGroup)}
      {@render group(GROUPS.security, securityGroup)}
    </div>
  </div>
</section>

{#snippet group(
  heading: { id: string; title: string; description: string },
  sections: Snippet,
)}
  <section aria-labelledby={heading.id} class="flex flex-col gap-3">
    <header class="flex flex-col gap-1">
      <h2 id={heading.id} class="text-[15px] font-semibold text-fg">
        {heading.title}
      </h2>
      <p class="text-ui text-mut">{heading.description}</p>
    </header>
    {@render sections()}
  </section>
{/snippet}

{#snippet safetyGroup()}
  <SafetySection controller={store.hold} />
{/snippet}

{#snippet agentsGroup()}
  <SetupGuideCard controller={store.setup} />
  <CeoGuideSection controller={store.ceoGuide} />
  <AgentLanguageSection client={store.office.client} />
  <IdleSleepSection controller={store.sleep} />
  <HookStatusSection controller={store.hookStatus} />
  <WorktreeDependenciesSection controller={store.worktreeDependencies} />
  <SearchByMeaningSection controller={store.meaning} {onannounce} />
{/snippet}

{#snippet editorGroup()}
  <CodeEditorSection client={store.office.client} />
  <TerminalSection client={store.office.client} />
  <ShortcutsSection client={store.office.client} />
{/snippet}

{#snippet appearanceGroup()}
  <ThemeChoiceSection />
  <OfficeLightSection />
  <IconColorSection {onannounce} />
{/snippet}

{#snippet securityGroup()}
  {#key replaceCount}
    <SecretsSection controller={store.secrets} {agents} {onannounce} />
    <TokenSection controller={store.token} protection={store.protection} />
  {/key}
  <OfficeBackupSection controller={store.backup} {onannounce} />
{/snippet}
