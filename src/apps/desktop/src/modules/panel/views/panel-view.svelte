<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { tick } from "svelte";
  import Button from "$shared/ui/button.svelte";
  import FailureMessage from "$shared/ui/failure-message.svelte";
  import {
    AgentFormDialog,
    ConfirmDialog,
    isActive,
    ProjectFormDialog,
    ProjectList,
    type Project,
  } from "../../agent";
  import {
    INITIAL_HIERARCHY,
    roleText,
    type HierarchyController,
  } from "../../hierarchy";
  import {
    holdOfAgent,
    INITIAL_HOLD,
    type FailureText,
    type HoldSnapshot,
  } from "../../hold";
  import {
    INITIAL_NOTIFICATIONS,
    NotificationLiveRegion,
    type NotificationSnapshot,
  } from "../../notification";
  import {
    INITIAL_NEEDS_YOU,
    NeedsYouSection,
    type NeedsYouSnapshot,
  } from "../../needs-you";
  import { interruptedCount, ResumeAction } from "../../resume";
  import { SweepStatus } from "../../sweep";
  import {
    isJumpUnbound,
    pressedAppShortcut,
    sharedFocusShortcut,
  } from "../../../core/shortcuts";
  import type { PanelStore } from "../state/panel-store.svelte";
  import AgentRow from "../components/agent-row.svelte";
  import AgentSwitcherDialog from "../components/agent-switcher-dialog.svelte";
  import ProjectSwitcher from "$shared/ui/project-switcher.svelte";
  import {
    agentHierarchy,
    ALL_PROJECTS,
    effectiveChoice,
    isEmptyProject,
    needsYouRowsOf,
    projectNameOf,
    visibleAgents,
  } from "../models/panel";

  interface Props {
    store: PanelStore;
    /** The 0002 tree that gives each row its role and team (D10). */
    hierarchy: HierarchyController;
    /** The agent region, which shows the agent that a row opens. */
    agentRegion: HTMLElement | null;
  }

  let { store, hierarchy: treeController, agentRegion }: Props = $props();

  const office = $derived(store.office.snapshot);
  const controller = $derived(store.office.controller);
  const client = $derived(store.office.client);
  // The controller's snapshot is a plain value, so the view subscribes and
  // keeps the last seen one in runes state; the effect's cleanup stops the
  // subscription when the view unmounts. Subscribe calls back with the
  // current snapshot at once, so `treeSnapshot` starts at the controller's.
  let treeSnapshot = $state(INITIAL_HIERARCHY);
  $effect(() => treeController.subscribe((next) => (treeSnapshot = next)));
  // The notification snapshot is a plain value too, so it subscribes the
  // same way (see the tree comment above).
  let notificationSnapshot = $state<NotificationSnapshot>(
    INITIAL_NOTIFICATIONS,
  );
  $effect(() =>
    store.notifications.subscribe((next) => (notificationSnapshot = next)),
  );

  // The hold snapshot is a plain value too, so it subscribes the same way.
  let holdSnapshot = $state<HoldSnapshot>(INITIAL_HOLD);
  $effect(() => store.hold.subscribe((next) => (holdSnapshot = next)));
  const holds = $derived(holdSnapshot.state);
  let officeHoldFailure = $state<FailureText>(null);

  // Needs you is a plain value too, so it subscribes the same way. The tick
  // moves its clock, and the effect's cleanup stops it with the view.
  let needsYouSnapshot = $state<NeedsYouSnapshot>(INITIAL_NEEDS_YOU);
  $effect(() => store.needsYou.subscribe((next) => (needsYouSnapshot = next)));
  $effect(() => store.needsYou.startTicking());
  // The shared focus shortcut loads once for the app; the collision line
  // shows when it holds the jump key (0008 D6).
  let isJumpOff = $state(false);
  $effect(() => {
    void sharedFocusShortcut(client).then(() => (isJumpOff = isJumpUnbound()));
  });

  // One live region speaks for the sources; the newest change replaces the
  // text. Each source publishes a new snapshot for reasons that are not a new
  // announcement (a read, a pending flag), and its old announcement stays in
  // it, so a source speaks only when its own announcement changed.
  let liveAnnouncement = $state<string | null>(null);
  let lastHoldAnnouncement: string | null = null;
  let lastNotificationAnnouncement: string | null = null;
  let lastNeedsYouAnnouncement: string | null = null;
  // The first run sees an announcement that stood before this view mounted
  // (the other view spoke it), so it only records it.
  let isNeedsYouAnnouncementSeen = false;
  $effect(() => {
    const next = holdSnapshot.announcement;
    if (next === lastHoldAnnouncement) return;
    lastHoldAnnouncement = next;
    if (next !== null) liveAnnouncement = next;
  });
  $effect(() => {
    const next = notificationSnapshot.announcement;
    if (next === lastNotificationAnnouncement) return;
    lastNotificationAnnouncement = next;
    if (next !== null) liveAnnouncement = `Notification: ${next}`;
  });
  $effect(() => {
    const next = needsYouSnapshot.announcement;
    const isFirstRun = !isNeedsYouAnnouncementSeen;
    isNeedsYouAnnouncementSeen = true;
    if (next === lastNeedsYouAnnouncement) return;
    lastNeedsYouAnnouncement = next;
    if (next !== null && !isFirstRun) liveAnnouncement = next;
  });

  const choice = $derived(
    effectiveChoice(office.projects, store.projectChoice),
  );
  const shown = $derived(visibleAgents(office.agents, choice));
  const emptyProject = $derived(isEmptyProject(office.projects, shown, choice));

  const needsYouRows = $derived(
    needsYouRowsOf(
      needsYouSnapshot.items,
      needsYouSnapshot.now,
      office.agents,
      office.projects,
    ),
  );

  const interrupted = $derived(interruptedCount(office.agents));

  function identifyForResume(agentId: string): { name: string; role: string } {
    const agent = office.agents.find((known) => known.id === agentId);
    const { role } = agentHierarchy(treeSnapshot.tree, agentId);
    return { name: agent?.name ?? agentId, role: roleText(role) };
  }

  const AGENTS_HEADING_ID = "panel-agents-heading";
  const EMPTY_HEADING_ID = "panel-empty-heading";

  let isCreatingAgent = $state(false);
  /** The project the agent form opens with, from an empty-project offer. */
  let createAgentInProject = $state<string | null>(null);
  let isCreatingProject = $state(false);
  let isSwitchingAgent = $state(false);
  let projectToDelete = $state<Project | null>(null);

  function deleteProject(): void {
    if (projectToDelete === null) return;
    const { id } = projectToDelete;
    projectToDelete = null;
    void controller.deleteProject(id);
  }

  const AGENT_HEADING_SELECTOR = "#agent-heading";

  /**
   * A row click or a shortcut opens the agent's terminal in the agent region
   * (FR-004). A freshly mounted terminal focuses itself once the attach
   * answers; an already open one takes focus here, because nothing remounts
   * for it. An agent that is not running has no typing, so focus goes to the
   * region heading. The store's select reads the agent's notifications
   * (FR-009).
   */
  async function openAgent(agentId: string): Promise<void> {
    const wasSelected = office.selectedAgentId === agentId;
    controller.select(agentId);
    await tick();
    if (!isAgentActive(agentId)) {
      agentRegion?.querySelector<HTMLElement>(AGENT_HEADING_SELECTOR)?.focus();
    } else if (wasSelected) {
      agentRegion?.querySelector("textarea")?.focus();
    }
  }

  /**
   * The jump opens the top item's agent through the same path as the
   * switcher, so a project that the choice hides does not matter (0008 D5).
   * An empty project shows no agent list, so the view shows all projects
   * first.
   */
  async function jumpToTopAgent(): Promise<void> {
    const agentId = store.needsYou.takeTop((id) =>
      office.agents.some((agent) => agent.id === id),
    );
    if (agentId === null) return;
    if (emptyProject) {
      store.setProjectChoice(ALL_PROJECTS);
      await tick();
    }
    await openAgent(agentId);
  }

  function isAgentActive(agentId: string): boolean {
    const agent = office.agents.find((known) => known.id === agentId);
    return agent !== undefined && isActive(agent.status);
  }

  async function toggleOfficeHold(): Promise<void> {
    const failure = await store.hold.toggleOffice();
    // Undefined: the controller ignored the press, the request in flight
    // still owns the failure text.
    if (failure !== undefined) officeHoldFailure = failure;
  }

  /**
   * The one app-level key handler (D8). The terminal's custom key handler
   * lets exactly the table's combinations out of xterm, and every focus in
   * the app dispatches its keydowns here. A dialog that is not the switcher
   * holds the user's attention, so its keys stay its own; a held key
   * repeats, so only the first press of a burst acts.
   */
  function handleAppKeys(event: KeyboardEvent): void {
    if (event.repeat) return;
    if (isSwitchingAgent) return;
    if (document.querySelector("dialog[open]") !== null) return;
    const pressed = pressedAppShortcut(event);
    if (pressed === null) return;
    if (pressed.kind === "office_hold") {
      event.preventDefault();
      void toggleOfficeHold();
      return;
    }
    if (pressed.kind === "switcher") {
      isSwitchingAgent = true;
      return;
    }
    if (pressed.kind === "jump") {
      event.preventDefault();
      void jumpToTopAgent();
      return;
    }
    if (pressed.position === null) return;
    const agent = shown[pressed.position - 1];
    if (agent !== undefined) void openAgent(agent.id);
  }

  $effect(() => {
    window.addEventListener("keydown", handleAppKeys);
    return () => window.removeEventListener("keydown", handleAppKeys);
  });

  function chooseFromSwitcher(agentId: string): void {
    isSwitchingAgent = false;
    void openAgent(agentId);
  }

  /**
   * The form opens for one project only: the empty-project offer sets its
   * project, and the header's action clears it again (LOW-3).
   */
  function offerAgentForm(projectId: string | null): void {
    createAgentInProject = projectId;
    isCreatingAgent = true;
  }

  function closeAgentForm(): void {
    isCreatingAgent = false;
    createAgentInProject = null;
  }
</script>

<!-- Needs you covers every project (FR-009), so each view that the project
  choice can show renders it. -->
{#snippet needsYouSection()}
  <NeedsYouSection
    rows={needsYouRows}
    count={needsYouRows.length}
    isJumpUnbound={isJumpOff}
    ondismiss={store.needsYou.dismiss}
  />
{/snippet}

<div class="mx-auto flex max-w-6xl flex-col gap-6 p-6">
  <header class="flex flex-wrap items-center justify-between gap-3">
    <h1 class="text-2xl font-semibold text-fg">office-harness</h1>
    {#if office.phase === "ready"}
      <div class="flex flex-wrap gap-3">
        <Button variant="secondary" onclick={() => (isCreatingProject = true)}>
          New project
        </Button>
        <ResumeAction
          controller={store.resume}
          count={interrupted}
          identify={identifyForResume}
        />
        <Button onclick={() => offerAgentForm(null)}>New agent</Button>
      </div>
    {/if}
  </header>

  <SweepStatus controller={store.sweep} />

  {#if office.notice !== null}
    <FailureMessage lead={office.notice.lead} message={office.notice.message} />
  {/if}

  <NotificationLiveRegion announcement={liveAnnouncement} />

  {#if officeHoldFailure !== null}
    <FailureMessage
      lead="The hold did not change."
      message={officeHoldFailure}
    />
  {/if}

  {#if office.phase === "loading"}
    <p role="status" class="text-mut">Loading the office.</p>
  {:else if office.phase === "failed"}
    <FailureMessage
      lead="The office did not load."
      message={office.failure ?? ""}
    />
    <div>
      <Button variant="secondary" onclick={() => void controller.load()}>
        Try again
      </Button>
    </div>
  {:else}
    <ProjectSwitcher
      projects={office.projects}
      value={choice}
      onchange={store.setProjectChoice}
    />

    {#if office.agents.length === 0}
      <section
        aria-labelledby={EMPTY_HEADING_ID}
        class="flex flex-col items-start gap-3"
      >
        <h2
          id={EMPTY_HEADING_ID}
          data-view-heading
          tabindex="-1"
          class="text-xl font-semibold text-fg focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-foc"
        >
          The office is empty
        </h2>
        <p class="text-mut">
          No agent exists yet. An agent runs one CLI, such as claude or codex,
          in a folder that you choose.
        </p>
        <Button onclick={() => offerAgentForm(null)}>
          Create the first agent
        </Button>
      </section>
    {:else if emptyProject}
      {@render needsYouSection()}
      <section
        aria-labelledby="panel-empty-project-heading"
        class="flex flex-col items-start gap-3"
      >
        <h2
          id="panel-empty-project-heading"
          data-view-heading
          tabindex="-1"
          class="text-xl font-semibold text-fg focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-foc"
        >
          This project has no agents
        </h2>
        <p class="text-mut">The project exists, but no agent runs in it yet.</p>
        <Button onclick={() => offerAgentForm(choice)}>
          Create an agent in this project
        </Button>
      </section>
    {:else}
      <div class="flex flex-col gap-6">
        {@render needsYouSection()}
        <section
          aria-labelledby={AGENTS_HEADING_ID}
          class="flex flex-col gap-2"
        >
          <h2
            id={AGENTS_HEADING_ID}
            data-view-heading
            tabindex="-1"
            class="text-lg font-semibold text-fg focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-foc"
          >
            Agents
          </h2>
          <ul class="flex flex-col gap-2">
            {#each shown as agent (agent.id)}
              {@const isStopping = office.stoppingAgentIds.has(agent.id)}
              <AgentRow
                {agent}
                projectName={projectNameOf(agent, office.projects)}
                hierarchy={agentHierarchy(treeSnapshot.tree, agent.id)}
                {isStopping}
                isSelected={agent.id === office.selectedAgentId}
                isOnHold={holdOfAgent(holds, agent.id) !== null}
                onopen={(agentId) => void openAgent(agentId)}
              />
            {/each}
          </ul>
        </section>
      </div>
    {/if}
    <ProjectList
      projects={office.projects}
      isBusy={office.isBusy}
      ondelete={(project) => (projectToDelete = project)}
    />
  {/if}
</div>

{#if isCreatingAgent}
  <AgentFormDialog
    projects={office.projects}
    isBusy={office.isBusy}
    initialProjectId={createAgentInProject}
    onsubmit={controller.createAgent}
    onworktreeinfo={controller.worktreeInfo}
    onclose={closeAgentForm}
  />
{/if}
{#if isSwitchingAgent}
  <AgentSwitcherDialog
    agents={office.agents}
    projects={office.projects}
    stoppingAgentIds={office.stoppingAgentIds}
    onchoose={chooseFromSwitcher}
    onclose={() => (isSwitchingAgent = false)}
  />
{/if}
{#if isCreatingProject}
  <ProjectFormDialog
    isBusy={office.isBusy}
    onsubmit={controller.createProject}
    onclose={() => (isCreatingProject = false)}
  />
{/if}
{#if projectToDelete !== null}
  <ConfirmDialog
    text={{
      title: `Delete project ${projectToDelete.name}?`,
      body: "The server refuses this while an agent still uses the project, and names those agents.",
      confirmLabel: "Delete project",
      isDestructive: true,
    }}
    onconfirm={deleteProject}
    oncancel={() => (projectToDelete = null)}
  />
{/if}
