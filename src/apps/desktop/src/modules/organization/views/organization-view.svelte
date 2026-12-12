<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { tick, untrack, type Snippet } from "svelte";
  import { SvelteSet } from "svelte/reactivity";
  import AgentSearch from "$shared/ui/agent-search.svelte";
  import Button from "$shared/ui/button.svelte";
  import FailureMessage from "$shared/ui/failure-message.svelte";
  import ProjectSwitcher from "$shared/ui/project-switcher.svelte";
  import {
    AgentFormDialog,
    ProjectFormDialog,
    taskRowText,
    type Agent,
  } from "../../agent";
  import {
    HierarchyAgentDialog,
    INITIAL_HIERARCHY,
    roleText,
    TeamFormDialog,
    type HierarchyController,
  } from "../../hierarchy";
  import { INITIAL_HOLD, type HoldSnapshot } from "../../hold";
  import { eventText, type NeedsYouItem } from "../../needs-you";
  import {
    agentHierarchy,
    effectiveChoice,
    type PanelStore,
  } from "../../panel";
  import { interruptedCount, ResumeAction } from "../../resume";
  import { SweepStatus } from "../../sweep";
  import OrganizationRowView from "../components/organization-row.svelte";
  import {
    buildOrganization,
    type OrganizationInput,
    type OrganizationRow,
    type SelectedPlace,
    type StatusFilter,
  } from "../models/organization-tree";
  import { holdMark, type AgentRowExtras } from "../models/row-text";
  import { nextFocusKey, typeaheadKey } from "../models/tree-focus";
  import { treeKeyAction } from "../models/tree-keys";

  interface Props {
    store: PanelStore;
    hierarchy: HierarchyController;
    needsYouItems: readonly NeedsYouItem[];
    character: Snippet<[Agent]>;
    selectedAgentId: string | null;
    selectedPlace: SelectedPlace | null;
    statusFilter: StatusFilter;
    onstatusfilter: (filter: StatusFilter) => void;
    /** Click or Enter on an agent row: opens the agent (0031/FR-004). */
    onopen: (agentId: string, control: HTMLElement) => void;
    /** Space on an agent row: selects the agent and keeps focus on the row. */
    onselect: (agentId: string) => void;
    /** Click or Space on a project or team row (FR-003). */
    onselectplace: (place: SelectedPlace) => void;
    oncreatefromtemplate: () => void;
    onannounce: (text: string) => void;
    /** The search for an agent by name; the window keeps it across views. */
    searchText: string;
  }

  let {
    store,
    hierarchy,
    needsYouItems,
    character,
    selectedAgentId,
    selectedPlace,
    statusFilter,
    onstatusfilter,
    onopen,
    onselect,
    onselectplace,
    oncreatefromtemplate,
    onannounce,
    searchText = $bindable(),
  }: Props = $props();

  const HEADING_ID = "organization-heading";
  const EMPTY_HEADING_ID = "organization-empty-heading";
  const HEADING_CLASS = "text-ui font-bold text-fg";
  /** Typed characters within this time make one typeahead text (FR-008). */
  const TYPEAHEAD_RESET_MS = 500;
  /** The task age on the second line ticks once a minute. */
  const TASK_AGE_TICK_MS = 60_000;
  const FILTERS: { value: StatusFilter; label: string }[] = [
    { value: "all", label: "All" },
    { value: "running", label: "Running" },
    { value: "needs_you", label: "Needs you" },
  ];

  const office = $derived(store.office.snapshot);
  const controller = $derived(store.office.controller);
  let treeSnapshot = $state(INITIAL_HIERARCHY);
  $effect(() => hierarchy.subscribe((next) => (treeSnapshot = next)));
  let holdSnapshot = $state<HoldSnapshot>(INITIAL_HOLD);
  $effect(() => store.hold.subscribe((next) => (holdSnapshot = next)));

  const collapsedKeys = new SvelteSet<string>();
  const itemByAgent = $derived(
    new Map(needsYouItems.map((item) => [item.agent_id, item])),
  );
  const agentById = $derived(
    new Map(office.agents.map((agent) => [agent.id, agent])),
  );
  const projectNameById = $derived(
    new Map(office.projects.map((project) => [project.id, project.name])),
  );
  const choice = $derived(
    effectiveChoice(office.projects, store.projectChoice),
  );

  function inputWith(collapsed: ReadonlySet<string>): OrganizationInput {
    return {
      tree: treeSnapshot.tree,
      agents: office.agents,
      projects: office.projects,
      needsYouAgentIds: new Set(itemByAgent.keys()),
      projectChoice: choice,
      search: searchText,
      statusFilter,
      collapsedKeys: collapsed,
    };
  }

  const organization = $derived(buildOrganization(inputWith(collapsedKeys)));
  const rows = $derived(organization.rows);
  const rowIndexByKey = $derived(
    new Map(rows.map((row, index) => [row.key, index])),
  );
  // Every row of the office, whatever the choice, search, filter, and
  // collapse: the parents of hidden rows still decide holds and expansion.
  const everyRow = $derived(
    buildOrganization({
      ...inputWith(new Set()),
      projectChoice: null,
      search: "",
      statusFilter: "all",
    }).rows,
  );
  const parentByAgent = $derived(
    new Map(
      everyRow
        .filter((row) => row.agent !== null)
        .map((row) => [row.id ?? "", row.parentAgentId]),
    ),
  );
  const parentByKey = $derived(
    new Map(everyRow.map((row) => [row.key, row.parentKey])),
  );

  let now = $state(Date.now());
  $effect(() => {
    const timer = setInterval(() => (now = Date.now()), TASK_AGE_TICK_MS);
    return () => clearInterval(timer);
  });

  function nameOf(agentId: string): string {
    return agentById.get(agentId)?.name ?? agentId;
  }

  function secondLineOf(agent: Agent): string | null {
    const parts = [
      agent.task == null ? null : taskRowText(agent.task, now),
      agent.last_line,
    ].filter((part) => part !== null && part !== "");
    return parts.length === 0 ? null : parts.join(" · ");
  }

  function extrasOf(row: OrganizationRow): AgentRowExtras | null {
    const { agent } = row;
    if (agent === null) return null;
    const item = itemByAgent.get(agent.id);
    return {
      isStopping: office.stoppingAgentIds.has(agent.id),
      holdMark: holdMark(
        agent.id,
        holdSnapshot.state,
        (agentId) => parentByAgent.get(agentId) ?? null,
        nameOf,
      ),
      needsYouEvent: item === undefined ? null : eventText(item),
      parentName: row.parentAgentId === null ? null : nameOf(row.parentAgentId),
      otherProjectName: row.isCrossProject
        ? (projectNameById.get(agent.project_id ?? "") ?? "No project")
        : null,
      secondLine: secondLineOf(agent),
    };
  }

  const selectedKey = $derived(
    selectedPlace !== null
      ? `${selectedPlace.kind}:${selectedPlace.id}`
      : selectedAgentId === null
        ? null
        : `agent:${selectedAgentId}`,
  );

  // Focus: one tab stop that follows the focused row (roving tabindex).
  let treeElement = $state<HTMLElement>();
  let focusedKey = $state<string | null>(null);
  let hasTreeFocus = $state(false);
  const tabStopKey = $derived(
    focusedKey !== null && rowIndexByKey.has(focusedKey)
      ? focusedKey
      : (rows[0]?.key ?? null),
  );

  async function focusRow(key: string | null): Promise<void> {
    focusedKey = key;
    await tick();
    const target =
      key === null
        ? document.getElementById(HEADING_ID)
        : treeElement?.querySelector<HTMLElement>(
            `[data-row-key="${CSS.escape(key)}"]`,
          );
    target?.focus();
  }

  // A focused row that leaves the tree hands focus on and is announced (FR-008).
  let previousRows: OrganizationRow[] = [];
  $effect(() => {
    const current = rows;
    untrack(() => {
      const left = focusedKey;
      if (left !== null && !rowIndexByKey.has(left)) {
        const leftRow = previousRows.find((row) => row.key === left);
        const next = nextFocusKey(previousRows, current, left);
        if (hasTreeFocus) {
          void focusRow(next);
          if (leftRow !== undefined)
            onannounce(`${leftRow.name} left the tree.`);
        } else {
          focusedKey = next;
        }
      }
      previousRows = current;
    });
  });

  // A new selected item shows: the rows above it expand once (FR-003).
  $effect(() => {
    const key = selectedKey;
    if (key === null) return;
    untrack(() => {
      let ancestor = parentByKey.get(key) ?? null;
      while (ancestor !== null) {
        collapsedKeys.delete(ancestor);
        ancestor = parentByKey.get(ancestor) ?? null;
      }
      void tick().then(() =>
        treeElement
          ?.querySelector(`[data-row-key="${CSS.escape(key)}"]`)
          ?.scrollIntoView({ block: "nearest" }),
      );
    });
  });

  function setExpanded(key: string, isExpanded: boolean): void {
    if (isExpanded) collapsedKeys.delete(key);
    else collapsedKeys.add(key);
  }

  function toggle(row: OrganizationRow): void {
    setExpanded(row.key, !row.isExpanded);
  }

  function selectRow(row: Pick<OrganizationRow, "kind" | "id">): void {
    if (row.id === null) return;
    if (row.kind === "agent") onselect(row.id);
    else if (row.kind === "project" || row.kind === "team") {
      onselectplace({ kind: row.kind, id: row.id });
    }
  }

  function activate(row: OrganizationRow, element: HTMLElement): void {
    focusedKey = row.key;
    if (row.kind === "agent" && row.id !== null) onopen(row.id, element);
    else if (row.kind === "project" || row.kind === "team") selectRow(row);
    else toggle(row);
  }

  let typed = "";
  let typedTimer: ReturnType<typeof setTimeout> | undefined;

  function typeahead(character: string): void {
    typed += character;
    clearTimeout(typedTimer);
    typedTimer = setTimeout(() => (typed = ""), TYPEAHEAD_RESET_MS);
    const key = typeaheadKey(rows, focusedKey, typed);
    if (key !== null) void focusRow(key);
  }

  function onkeydown(event: KeyboardEvent): void {
    const index = rowIndexByKey.get(focusedKey ?? "") ?? -1;
    const action = treeKeyAction(event, rows, index);
    switch (action.kind) {
      case "none":
        return;
      case "focus":
        void focusRow(action.key);
        break;
      case "expand":
      case "collapse":
        setExpanded(action.key, action.kind === "expand");
        break;
      case "open": {
        const element =
          event.target instanceof HTMLElement ? event.target : null;
        if (element !== null) onopen(action.agentId, element);
        break;
      }
      case "select":
        selectRow(action.row);
        break;
      case "typeahead":
        typeahead(action.text);
        break;
    }
    event.preventDefault();
  }

  function onfocusout(event: FocusEvent): void {
    // A removed row drops focus with no related target; that focus stays
    // the tree's, so the next row can take it.
    if (event.relatedTarget !== null) {
      hasTreeFocus =
        treeElement?.contains(event.relatedTarget as Node) ?? false;
    }
  }

  function clearSearchAndFilter(): void {
    searchText = "";
    onstatusfilter("all");
  }

  const interrupted = $derived(interruptedCount(office.agents));
  function identifyForResume(agentId: string): { name: string; role: string } {
    const { role } = agentHierarchy(treeSnapshot.tree, agentId);
    return { name: nameOf(agentId), role: roleText(role) };
  }

  let isCreatingAgent = $state(false);
  let isCreatingProject = $state(false);
  let isCreatingTeam = $state(false);
  let isCreatingCeo = $state(false);
  /** A create request is in flight, so a double press sends one create. */
  let isHierarchyBusy = $state(false);

  async function submitHierarchyCreate(
    work: () => Promise<string | null>,
    close: () => void,
  ): Promise<string | null> {
    isHierarchyBusy = true;
    try {
      const failure = await work();
      if (failure === null) close();
      return failure;
    } finally {
      isHierarchyBusy = false;
    }
  }
</script>

<div class="flex flex-col">
  <header
    class="flex min-h-10 flex-wrap items-center justify-between gap-2 border-b border-hair px-3 py-1"
  >
    <h1 id={HEADING_ID} data-view-heading tabindex="-1" class={HEADING_CLASS}>
      Organization
    </h1>
    {#if office.phase === "ready"}
      <div class="flex flex-wrap items-center gap-2">
        <Button
          variant="secondary"
          size="compact"
          onclick={() => (isCreatingProject = true)}
        >
          New project
        </Button>
        <ResumeAction
          controller={store.resume}
          count={interrupted}
          identify={identifyForResume}
        />
        <Button
          variant="secondary"
          size="compact"
          onclick={oncreatefromtemplate}
        >
          From template
        </Button>
        {#if treeSnapshot.tree.ceo === null}
          <Button
            variant="secondary"
            size="compact"
            onclick={() => (isCreatingCeo = true)}
          >
            Create CEO
          </Button>
        {/if}
        <Button
          variant="secondary"
          size="compact"
          onclick={() => (isCreatingTeam = true)}
        >
          New team
        </Button>
        <Button size="compact" onclick={() => (isCreatingAgent = true)}>
          New agent
        </Button>
      </div>
    {/if}
  </header>

  <div class="flex flex-col gap-3 p-3">
    {#if office.phase === "ready"}
      <div class="flex flex-wrap items-end gap-3">
        <ProjectSwitcher
          projects={office.projects}
          value={choice}
          onchange={store.setProjectChoice}
        />
        {#if office.agents.length > 0}
          <AgentSearch bind:value={searchText} />
          <div role="group" aria-label="Status filter" class="flex gap-1">
            {#each FILTERS as filter (filter.value)}
              {@const isPressed = statusFilter === filter.value}
              <Button
                variant="secondary"
                size="compact"
                pressed={isPressed}
                onclick={() => onstatusfilter(filter.value)}
              >
                {filter.label}
                {organization.filterCounts[filter.value]}
              </Button>
            {/each}
          </div>
        {/if}
      </div>
    {/if}

    <SweepStatus controller={store.sweep} />
    {#if office.notice !== null}
      <FailureMessage
        lead={office.notice.lead}
        message={office.notice.message}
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
        <Button
          variant="secondary"
          size="compact"
          onclick={() => void controller.load()}
        >
          Try again
        </Button>
      </div>
    {:else if office.agents.length === 0}
      <section
        aria-labelledby={EMPTY_HEADING_ID}
        class="flex flex-col items-start gap-3"
      >
        <h2 id={EMPTY_HEADING_ID} class={HEADING_CLASS}>The office is empty</h2>
        <p class="text-mut">
          No agent exists yet. An agent runs one CLI, such as claude or codex,
          in a folder that you choose.
        </p>
        <div class="flex flex-wrap gap-2">
          <Button size="compact" onclick={() => (isCreatingAgent = true)}>
            Create the first agent
          </Button>
          <Button
            variant="secondary"
            size="compact"
            onclick={() => (isCreatingProject = true)}
          >
            New project
          </Button>
          {#if treeSnapshot.tree.ceo === null}
            <Button
              variant="secondary"
              size="compact"
              onclick={() => (isCreatingCeo = true)}
            >
              Create CEO
            </Button>
          {/if}
        </div>
      </section>
    {:else if organization.isNoMatch}
      <div class="flex flex-col items-start gap-2">
        <p class="text-mut">No agent matches the search or the filter.</p>
        <Button
          variant="secondary"
          size="compact"
          onclick={clearSearchAndFilter}
        >
          Show all agents
        </Button>
      </div>
    {:else}
      <div
        bind:this={treeElement}
        role="tree"
        aria-label="Organization"
        class="flex flex-col"
        tabindex="-1"
        {onkeydown}
        onfocusin={() => (hasTreeFocus = true)}
        {onfocusout}
      >
        {#each rows as row (row.key)}
          <OrganizationRowView
            {row}
            extras={extrasOf(row)}
            isSelected={row.key === selectedKey}
            isTabStop={row.key === tabStopKey}
            isFocused={hasTreeFocus && row.key === focusedKey}
            {character}
            onactivate={activate}
            ontoggle={toggle}
            onfocus={(focused) => (focusedKey = focused.key)}
          />
        {/each}
      </div>
    {/if}
  </div>
</div>

{#if isCreatingAgent}
  <AgentFormDialog
    projects={office.projects}
    isBusy={office.isBusy}
    initialProjectId={choice}
    onsubmit={controller.createAgent}
    oncreateproject={controller.createProject}
    onworktreeinfo={controller.worktreeInfo}
    onclose={() => (isCreatingAgent = false)}
  />
{/if}
{#if isCreatingProject}
  <ProjectFormDialog
    isBusy={office.isBusy}
    onsubmit={controller.createProject}
    onclose={() => (isCreatingProject = false)}
  />
{/if}
{#if isCreatingTeam}
  <TeamFormDialog
    projects={office.projects}
    isBusy={isHierarchyBusy}
    onsubmit={(team) =>
      submitHierarchyCreate(
        () => hierarchy.createTeam(team),
        () => (isCreatingTeam = false),
      )}
    onclose={() => (isCreatingTeam = false)}
  />
{/if}
{#if isCreatingCeo}
  <HierarchyAgentDialog
    subject="New CEO"
    isBusy={isHierarchyBusy}
    onsubmit={(agent) =>
      submitHierarchyCreate(
        () => hierarchy.createCeo(agent),
        () => (isCreatingCeo = false),
      )}
    onworktreeinfo={hierarchy.worktreeInfo}
    onclose={() => (isCreatingCeo = false)}
  />
{/if}
