<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts">
  import { tick, untrack, type Snippet } from "svelte";
  import { SvelteSet } from "svelte/reactivity";
  import AgentSearch from "$shared/ui/agent-search.svelte";
  import Button from "$shared/ui/button.svelte";
  import FailureMessage from "$shared/ui/failure-message.svelte";
  import ProjectSwitcher from "$shared/ui/project-switcher.svelte";
  import ViewHeader from "$shared/ui/view-header.svelte";
  import {
    agentKeepAwakeText,
    createCountdownClock,
    taskLabel,
    taskRowText,
    type Agent,
    type ArchiveMark,
  } from "../../agent";
  import {
    type HierarchyController,
    INITIAL_HIERARCHY,
    roleText,
  } from "../../hierarchy";
  import { INITIAL_HOLD, type HoldSnapshot } from "../../hold";
  import { memoryMarkText, NO_NEWS } from "../../memory";
  import { eventText, type NeedsYouItem } from "../../needs-you";
  import {
    agentHierarchy,
    effectiveChoice,
    type PanelStore,
  } from "../../panel";
  import { interruptedCount, ResumeAction } from "../../resume";
  import { SweepStatus } from "../../sweep";
  import OrganizationRowView from "../components/organization-row.svelte";
  import type {
    CreatedItem,
    PlaceRequest,
  } from "../components/place-dialogs.svelte";
  import RenameField from "../components/rename-field.svelte";
  import RowActionHost, {
    type RowActionSubject,
  } from "../components/row-action-host.svelte";
  import {
    ARCHIVED_GROUP_KEY,
    buildOrganization,
    INITIAL_COLLAPSED_KEYS,
    type OrganizationInput,
    type OrganizationRow,
    type SelectedPlace,
    type StatusFilter,
  } from "../models/organization-tree";
  import { removeAction, type MenuAnchor } from "../models/row-actions";
  import {
    archivedFactsOf,
    holdMark,
    type AgentRowExtras,
  } from "../models/row-text";
  import { nextFocusKey, typeaheadKey } from "../models/tree-focus";
  import { treeKeyAction } from "../models/tree-keys";
  import { renameTarget, type RenameTarget } from "../state/rename-target";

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
  let memoryNews = $state.raw(NO_NEWS);
  $effect(() => store.memory.subscribe((next) => (memoryNews = next)));

  const collapsedKeys = new SvelteSet<string>(INITIAL_COLLAPSED_KEYS);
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
      archivedAgents: office.archivedAgents,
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

  const countdown = createCountdownClock(() =>
    office.agents.some(
      (agent) => agent.keep_awake_state?.state === "retry_wait",
    ),
  );

  function nameOf(agentId: string): string {
    return agentById.get(agentId)?.name ?? agentId;
  }

  function secondLineOf(agent: Agent): string | null {
    const parts = [
      taskLabel(agent),
      agent.task == null ? null : taskRowText(agent.task, now),
      agent.last_line,
    ].filter((part) => part !== null && part !== "");
    return parts.length === 0 ? null : parts.join(" · ");
  }

  function archivedExtrasOf(
    agent: Agent,
    archive: ArchiveMark,
  ): AgentRowExtras {
    return {
      isStopping: false,
      holdMark: null,
      needsYouEvent: null,
      parentName: null,
      otherProjectName: null,
      secondLine: agent.last_line === "" ? null : agent.last_line,
      archived: archivedFactsOf(
        archive,
        projectNameById.get(agent.project_id ?? "") ?? null,
      ),
    };
  }

  function extrasOf(row: OrganizationRow): AgentRowExtras | null {
    const { agent } = row;
    if (agent === null) return null;
    if (row.archive !== null) return archivedExtrasOf(agent, row.archive);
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
      keepAwakeText: agentKeepAwakeText(agent, countdown.now),
      archived: null,
    };
  }

  // The keys of scopes and of their rows are the same.
  function memoryMarkOf(row: OrganizationRow): string | null {
    const news = memoryNews.get(row.key);
    return news === undefined ? null : memoryMarkText(news);
  }

  const archivedIds = $derived(
    new Set(office.archivedAgents.map((agent) => agent.id)),
  );
  const selectedKey = $derived(
    selectedPlace !== null
      ? `${selectedPlace.kind}:${selectedPlace.id}`
      : selectedAgentId === null
        ? null
        : `${archivedIds.has(selectedAgentId) ? "archived-agent" : "agent"}:${selectedAgentId}`,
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

  function rowElement(key: string): HTMLElement | null {
    return (
      treeElement?.querySelector<HTMLElement>(
        `[data-row-key="${CSS.escape(key)}"]`,
      ) ?? null
    );
  }

  async function focusRow(key: string | null): Promise<void> {
    focusedKey = key;
    await tick();
    const target =
      key === null ? document.getElementById(HEADING_ID) : rowElement(key);
    target?.focus();
  }

  // Whether focus is in the tree is read before the rows change: afterwards a
  // swap elsewhere (the agent region of an agent archived in another window)
  // has dropped focus to the page, and the tree must not take it.
  let hadTreeFocusBeforeChange = false;
  $effect.pre(() => {
    void rows;
    untrack(() => {
      hadTreeFocusBeforeChange =
        treeElement?.contains(document.activeElement) ?? false;
    });
  });

  // A focused row that leaves the tree hands focus on and is announced (FR-008).
  let previousRows: OrganizationRow[] = [];
  $effect(() => {
    const current = rows;
    untrack(() => {
      const left = focusedKey;
      if (left !== null && !rowIndexByKey.has(left)) {
        const leftRow = previousRows.find((row) => row.key === left);
        const next = nextFocusKey(previousRows, current, left);
        if (hadTreeFocusBeforeChange) {
          void focusRow(next);
          if (leftRow !== undefined)
            onannounce(`${leftRow.name} left the tree.`);
        } else {
          focusedKey = next;
        }
      } else if (left !== null && hadTreeFocusBeforeChange) {
        void keepFocusOnMovedRow(left);
      }
      previousRows = current;
    });
  });

  // A browser drops focus from a row whose element moves to a new place in
  // the tree; the row keeps it there (FR-008).
  async function keepFocusOnMovedRow(key: string): Promise<void> {
    await tick();
    const element = rowElement(key);
    const hasDroppedFocus =
      document.activeElement === null ||
      document.activeElement === document.body;
    if (element !== null && hasDroppedFocus) element.focus();
  }

  function expandAncestorsOf(key: string): void {
    let ancestor = parentByKey.get(key) ?? null;
    while (ancestor !== null) {
      collapsedKeys.delete(ancestor);
      ancestor = parentByKey.get(ancestor) ?? null;
    }
  }

  // A new selected item shows: the rows above it expand once (FR-003).
  $effect(() => {
    const key = selectedKey;
    if (key === null) return;
    untrack(() => {
      expandAncestorsOf(key);
      void tick().then(() =>
        rowElement(key)?.scrollIntoView({ block: "nearest" }),
      );
    });
  });

  /**
   * Focus goes back to the row an action was for, at its new place with the
   * rows above it expanded, or to the row that took its place when it left
   * the tree (FR-006, FR-008).
   */
  async function returnFocusTo(key: string): Promise<void> {
    // A row deleted in another window hands focus on once the tree updates.
    await tick();
    const target = parentByKey.has(key) ? key : tabStopKey;
    if (target === null) return;
    expandAncestorsOf(target);
    await focusRow(target);
    rowElement(target)?.scrollIntoView({ block: "nearest" });
  }

  function setExpanded(key: string, isExpanded: boolean): void {
    if (!organization.isBrowsing) return;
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
    const row = rows[index];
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
      case "rename":
        if (row !== undefined) startRename(row);
        break;
      case "remove": {
        const remove = row === undefined ? null : removeAction(row);
        if (row !== undefined && remove !== null) actionHost?.run(remove, row);
        break;
      }
      case "menu":
        if (row !== undefined) openMenu(row, rowElement(row.key));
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

  let actionHost = $state<ReturnType<typeof RowActionHost>>();
  /** The text of the last done change of place, shown and spoken. */
  let placeResult = $state<string | null>(null);

  /** The window's live region speaks it; the text stays above the tree. */
  function showPlaceResult(text: string): void {
    placeResult = text;
    onannounce(text);
  }

  /** The row action menu (FR-007): one menu, opened at a row or the pointer. */
  function openMenu(row: OrganizationRow, anchor: MenuAnchor | null): void {
    if (actionHost?.openMenu(row, anchor)) focusedKey = row.key;
  }

  function requestPlace(request: PlaceRequest): void {
    actionHost?.requestPlace(request);
  }

  /** A restored agent has its active row, or the Archived group while a
   * search or filter hides it (0044 design, "Focus and announcements"). */
  async function returnFocusToRestored(agentId: string): Promise<void> {
    const restoredKey = `agent:${agentId}`;
    await tick();
    if (parentByKey.has(restoredKey)) {
      expandAncestorsOf(restoredKey);
      await tick();
    }
    const target = [restoredKey, ARCHIVED_GROUP_KEY].find((key) =>
      rowIndexByKey.has(key),
    );
    await returnFocusTo(target ?? tabStopKey ?? restoredKey);
  }

  /** A new team is the selected item, and focus goes to the row of the new
   * team or agent, unless a search or filter hides it (0098). */
  async function showCreated(item: CreatedItem): Promise<void> {
    if (item.kind === "team") onselectplace({ kind: "team", id: item.id });
    // The closed dialog gives focus back to the row or button first.
    await tick();
    await tick();
    const key = `${item.kind}:${item.id}`;
    if (parentByKey.has(key)) await returnFocusTo(key);
  }

  // The inline rename of a project, a team, or an agent (FR-005).
  let renaming = $state<{ key: string; target: RenameTarget } | null>(null);

  function startRename(row: RowActionSubject): void {
    // An archived agent is not edited; the person restores it first (0044).
    if (row.id === null || row.archive !== null) return;
    if (row.kind !== "project" && row.kind !== "team" && row.kind !== "agent")
      return;
    focusedKey = row.key;
    renaming = { key: row.key, target: { kind: row.kind, id: row.id } };
  }

  function closeRename(savedName: string | null): void {
    const key = renaming?.key ?? null;
    renaming = null;
    if (key !== null) void focusRow(key);
    if (savedName !== null) onannounce(`Renamed to ${savedName}.`);
  }
</script>

<div class="flex flex-col">
  <ViewHeader headingId={HEADING_ID} title="Organization">
    {#snippet actions()}
      {#if office.phase === "ready"}
        <Button
          variant="secondary"
          size="compact"
          onclick={() => requestPlace({ kind: "new_project" })}
        >
          New project
        </Button>
        <ResumeAction
          size="compact"
          controller={store.resume}
          count={interrupted}
          identify={identifyForResume}
        />
        <Button
          variant="secondary"
          size="compact"
          onclick={() =>
            requestPlace({
              kind: "from_template",
              projectId: choice,
              teamId: null,
            })}
        >
          From template
        </Button>
        {#if treeSnapshot.tree.ceo === null}
          <Button
            variant="secondary"
            size="compact"
            onclick={() => requestPlace({ kind: "new_ceo" })}
          >
            Create CEO
          </Button>
        {/if}
        <Button
          variant="secondary"
          size="compact"
          onclick={() => requestPlace({ kind: "new_team", projectId: choice })}
        >
          New team
        </Button>
        <Button
          size="compact"
          onclick={() => requestPlace({ kind: "new_agent", projectId: choice })}
        >
          New agent
        </Button>
      {/if}
    {/snippet}
  </ViewHeader>

  <div class="flex flex-col gap-3 p-3">
    {#if office.phase === "ready"}
      <div class="flex flex-wrap items-end gap-3">
        <ProjectSwitcher
          projects={office.projects}
          value={choice}
          onchange={store.setProjectChoice}
        />
        {#if office.agents.length > 0 || office.archivedAgents.length > 0}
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
    {#if placeResult !== null}
      <p data-place-result class="text-mut">{placeResult}</p>
    {/if}
    {#if office.notice !== null}
      <FailureMessage
        lead={office.notice.lead}
        message={office.notice.message}
        isReportable={office.notice.isNote !== true}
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
    {:else if treeSnapshot.phase === "failed"}
      <!-- Without the tree every agent would show without its place. -->
      <FailureMessage
        lead="The office did not load."
        message={treeSnapshot.failure ?? ""}
      />
      <div>
        <Button
          variant="secondary"
          size="compact"
          onclick={() => void hierarchy.load()}
        >
          Try again
        </Button>
      </div>
    {:else if office.agents.length === 0 && office.archivedAgents.length === 0 && office.projects.length === 0}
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
          <Button
            size="compact"
            onclick={() =>
              requestPlace({ kind: "new_agent", projectId: choice })}
          >
            Create the first agent
          </Button>
          <Button
            variant="secondary"
            size="compact"
            onclick={() => requestPlace({ kind: "new_project" })}
          >
            New project
          </Button>
          {#if treeSnapshot.tree.ceo === null}
            <Button
              variant="secondary"
              size="compact"
              onclick={() => requestPlace({ kind: "new_ceo" })}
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
            memoryMark={memoryMarkOf(row)}
            isSelected={row.key === selectedKey}
            isTabStop={row.key === tabStopKey}
            isFocused={hasTreeFocus && row.key === focusedKey}
            {character}
            renameField={renaming?.key === row.key ? renameField : undefined}
            onactivate={activate}
            ontoggle={toggle}
            onfocus={(focused) => (focusedKey = focused.key)}
            onmenu={openMenu}
          />
          {#snippet renameField()}
            <RenameField
              label={`New name for ${row.kind} ${row.name}`}
              currentName={row.name}
              rename={(name, expectedName) =>
                renaming === null
                  ? Promise.resolve(null)
                  : renameTarget(
                      renaming.target,
                      name,
                      expectedName,
                      store,
                      hierarchy,
                    )}
              onclose={closeRename}
              onleave={() => (renaming = null)}
            />
          {/snippet}
        {/each}
      </div>
    {/if}
  </div>
</div>

<RowActionHost
  bind:this={actionHost}
  {store}
  {hierarchy}
  {onopen}
  onrename={startRename}
  elementOf={rowElement}
  {focusRow}
  returnFocus={returnFocusTo}
  {returnFocusToRestored}
  onresult={showPlaceResult}
  oncreated={(item) => void showCreated(item)}
  onresultclear={() => (placeResult = null)}
/>
