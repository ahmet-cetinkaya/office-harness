<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script module lang="ts">
  type PlaceTab = "overview" | "memory";

  const PLACE_TABS: readonly PlaceTab[] = ["overview", "memory"];
  const PLACE_TAB_LABELS: Record<PlaceTab, string> = {
    overview: "Overview",
    memory: "Memory",
  };
  const PLACE_TABPANEL_ID = "place-tabpanel";
  const placeTabId = (name: PlaceTab): string => `place-tab-${name}`;
</script>

<script lang="ts">
  import { onMount, tick } from "svelte";
  import Announcer from "$shared/ui/announcer.svelte";
  import Button from "$shared/ui/button.svelte";
  import TabStrip from "$shared/ui/tab-strip.svelte";
  import { listStatusText } from "../../agent";
  import type { HierarchyController, HierarchyTree } from "../../hierarchy";
  import {
    MemoryTab,
    newsText,
    NO_MEMORY_NEWS,
    NO_NEWS,
    scopeKey,
  } from "../../memory";
  import type { NeedsYouItem } from "../../needs-you";
  import { effectiveChoice, type PanelStore } from "../../panel";
  import {
    buildOrganization,
    type PlaceCounts,
    type SelectedPlace,
  } from "../models/organization-tree";
  import { countsText, NO_LEAD_TEXT } from "../models/row-text";
  import { renameTarget } from "../state/rename-target";
  import PlaceDialogs, {
    type CreatedItem,
    type PlaceRequest,
  } from "./place-dialogs.svelte";
  import PlaceIcon from "./place-icon.svelte";
  import RenameField from "./rename-field.svelte";

  interface Props {
    place: SelectedPlace;
    store: PanelStore;
    hierarchy: HierarchyController;
    tree: HierarchyTree;
    needsYouItems: readonly NeedsYouItem[];
    /** True while one region shows at a time: the heading takes focus. */
    isOneRegion: boolean;
    onselectplace: (place: SelectedPlace) => void;
    /** Opens the Memory view, which shows the memory of the place. */
    onopenmemory: () => void;
  }

  let {
    place,
    store,
    hierarchy,
    tree,
    needsYouItems,
    isOneRegion,
    onselectplace,
    onopenmemory,
  }: Props = $props();

  const HEADING_ID = "agent-heading";
  const HEADING_CLASS = "text-[13px] font-semibold text-fg";
  const LABEL_CLASS = "text-mut";
  const MISSING_FOLDER_ID = "place-folder-missing";
  const MEMORY_LINE_ID = "place-memory-line";
  /** The tab stop of the Organization tree, where focus goes when the item is gone. */
  const TREE_TAB_STOP = '[role="tree"] [role="treeitem"][tabindex="0"]';

  const office = $derived(store.office.snapshot);
  const project = $derived(
    place.kind === "project"
      ? (office.projects.find((known) => known.id === place.id) ?? null)
      : null,
  );
  const team = $derived(
    place.kind === "team"
      ? (tree.teams.find((known) => known.id === place.id) ?? null)
      : null,
  );
  const isGone = $derived(project === null && team === null);
  const agentById = $derived(
    new Map(office.agents.map((agent) => [agent.id, agent])),
  );
  const projectNameOf = (projectId: string | null) =>
    office.projects.find((known) => known.id === projectId)?.name ??
    "No project";

  /** The counts of FR-001: in the project choice, or in all projects when the choice hides the row. */
  function countsOfPlace(): PlaceCounts | null {
    const key = `${place.kind}:${place.id}`;
    const countsIn = (projectChoice: string | null) =>
      buildOrganization({
        tree,
        agents: office.agents,
        archivedAgents: [],
        projects: office.projects,
        needsYouAgentIds: new Set(needsYouItems.map((item) => item.agent_id)),
        projectChoice,
        search: "",
        statusFilter: "all",
        collapsedKeys: new Set(),
      }).rows.find((row) => row.key === key)?.counts ?? null;
    return (
      countsIn(effectiveChoice(office.projects, store.projectChoice)) ??
      countsIn(null)
    );
  }
  const counts = $derived(countsOfPlace());
  const projectTeams = $derived(
    project === null
      ? []
      : tree.teams.filter((known) => known.project_id === project.id),
  );
  const lead = $derived(
    team?.lead == null ? null : (agentById.get(team.lead.id) ?? null),
  );

  // Asked again for each folder that the project gets. A failed read shows
  // nothing, because the office then does not know (0097/FR-003).
  let isFolderMissing = $state(false);
  const projectId = $derived(project?.id ?? null);
  const projectFolder = $derived(project?.folder ?? null);
  $effect(() => {
    isFolderMissing = false;
    if (projectId === null || projectFolder === null) return;
    let isCurrent = true;
    void store.office.controller
      .isProjectFolderMissing(projectId)
      .then((isMissing) => {
        if (isCurrent) isFolderMissing = isMissing;
      });
    return () => (isCurrent = false);
  });

  let memoryNews = $state.raw(NO_NEWS);
  $effect(() => store.memory.subscribe((next) => (memoryNews = next)));
  const placeNews = $derived(memoryNews.get(scopeKey(place)) ?? NO_MEMORY_NEWS);

  /** The page opens on Overview each time a place is selected (0101/A2). */
  let tab = $state<PlaceTab>("overview");
  async function openMemory(): Promise<void> {
    tab = "memory";
    await tick();
    document.getElementById(placeTabId("memory"))?.focus();
  }

  let heading = $state<HTMLElement>();
  onMount(() => {
    if (isOneRegion) heading?.focus();
  });

  // The item's controls are gone, so focus that was here goes to the tree.
  $effect(() => {
    if (!isGone) return;
    void tick().then(() => {
      const active = document.activeElement;
      if (active !== document.body && active !== heading) return;
      document.querySelector<HTMLElement>(TREE_TAB_STOP)?.focus();
    });
  });

  /** The add or delete dialog that is open, if any. */
  let placeRequest = $state<PlaceRequest | null>(null);

  let announcement = $state<string | null>(null);
  let announcementCount = $state(0);
  function announce(text: string): void {
    announcement = text;
    announcementCount += 1;
  }

  /** The text of the last done change of place, shown and spoken. */
  let placeResult = $state<string | null>(null);
  function showPlaceResult(text: string): void {
    placeResult = text;
    announce(text);
  }

  /**
   * Shows what a dialog made (0098): a new team is the selected item, and
   * focus goes to the new row, or to the row of this item while it is
   * collapsed. Without the tree, focus stays on the button.
   */
  async function showCreated(item: CreatedItem): Promise<void> {
    const rowKeys = [`${item.kind}:${item.id}`, `${place.kind}:${place.id}`];
    if (item.kind === "team") onselectplace({ kind: "team", id: item.id });
    await tick();
    // The closed dialog gives focus back to its opener first.
    await Promise.resolve();
    rowKeys
      .map((key) =>
        document.querySelector<HTMLElement>(
          `[data-row-key="${CSS.escape(key)}"]`,
        ),
      )
      .find((row) => row !== null)
      ?.focus();
  }

  // The rename of FR-005 in the detail region; Rename takes focus back.
  let isRenaming = $state(false);
  let renameButton = $state<HTMLButtonElement | null>(null);

  function closeRename(savedName: string | null): void {
    isRenaming = false;
    void tick().then(() => renameButton?.focus());
    if (savedName !== null) announce(`Renamed to ${savedName}.`);
  }

  const placeName = $derived(team?.name ?? project?.name ?? "");
  const projectIdOfPlace = $derived(project?.id ?? team?.project_id ?? null);
</script>

<section aria-labelledby={HEADING_ID} class="flex flex-col">
  {#if isGone}
    <div
      class="flex h-full flex-col items-center justify-center gap-2 p-6 text-center text-ui"
    >
      <h2
        bind:this={heading}
        id={HEADING_ID}
        tabindex="-1"
        class={HEADING_CLASS}
      >
        {place.kind === "team" ? "Team deleted" : "Project deleted"}
      </h2>
      <p class="text-mut">
        It was deleted. Select a project, a team, or an agent in the
        Organization view.
      </p>
    </div>
  {:else}
    <h2
      bind:this={heading}
      id={HEADING_ID}
      tabindex="-1"
      class="{HEADING_CLASS} flex items-center gap-1.5 px-3 pt-3"
    >
      <PlaceIcon kind={place.kind} />
      {team !== null ? `Team ${team.name}` : `Project ${project?.name}`}
    </h2>
    <div class="self-start px-3 pt-3">
      <TabStrip
        label={`${place.kind === "team" ? "Team" : "Project"} parts`}
        {tab}
        tabs={PLACE_TABS}
        labels={PLACE_TAB_LABELS}
        tabId={placeTabId}
        panelId={PLACE_TABPANEL_ID}
        onshow={(next) => (tab = next)}
      />
    </div>
    <div
      role="tabpanel"
      id={PLACE_TABPANEL_ID}
      aria-labelledby={placeTabId(tab)}
    >
      {#if tab === "memory"}
        <MemoryTab
          memory={store.memory}
          scope={place}
          onopenview={() => {
            store.memory.view.choose({ kind: place.kind, id: place.id });
            onopenmemory();
          }}
        />
      {:else}
        <dl class="grid grid-cols-[auto_1fr] gap-x-3 gap-y-2 p-3 text-ui">
          <dt class={LABEL_CLASS}>Name</dt>
          <dd class="flex min-w-0">
            {#if isRenaming}
              <RenameField
                label={`New name for ${place.kind} ${placeName}`}
                currentName={placeName}
                rename={(name, expectedName) =>
                  renameTarget(place, name, expectedName, store, hierarchy)}
                onclose={closeRename}
                onleave={() => (isRenaming = false)}
              />
            {:else}
              {placeName}
            {/if}
          </dd>
          {#if team !== null}
            <dt class={LABEL_CLASS}>Project</dt>
            <dd class="flex flex-wrap items-center gap-2">
              {projectNameOf(team.project_id)}
              <Button
                variant="secondary"
                size="compact"
                onclick={() =>
                  (placeRequest = { kind: "move_team", teamId: team.id })}
              >
                Move to
              </Button>
            </dd>
            <dt class={LABEL_CLASS}>Lead</dt>
            <dd class="flex flex-wrap items-center gap-2">
              {#if team.lead === null}
                {NO_LEAD_TEXT}
              {:else}
                {lead === null
                  ? team.lead.id
                  : `${lead.name}, ${listStatusText(lead, office.stoppingAgentIds.has(lead.id))}`}
              {/if}
              <Button
                variant="secondary"
                size="compact"
                onclick={() =>
                  (placeRequest = {
                    kind: team.lead === null ? "add_lead" : "change_lead",
                    teamId: team.id,
                  })}
              >
                {team.lead === null ? "Add lead" : "Change lead"}
              </Button>
            </dd>
          {:else if project !== null}
            <dt class={LABEL_CLASS}>Folder</dt>
            <dd class="flex min-w-0 flex-col gap-1">
              <span class="flex min-w-0 items-center gap-2">
                <span class="truncate font-mono" title={project.folder}>
                  {project.folder}
                </span>
                <span class="shrink-0">
                  <Button
                    variant="secondary"
                    size="compact"
                    describedby={isFolderMissing
                      ? MISSING_FOLDER_ID
                      : undefined}
                    onclick={() =>
                      (placeRequest = {
                        kind: "change_folder",
                        projectId: project.id,
                      })}
                  >
                    Change folder
                  </Button>
                </span>
              </span>
              {#if isFolderMissing}
                <span id={MISSING_FOLDER_ID}>
                  This folder does not exist on this machine.
                </span>
              {/if}
            </dd>
          {/if}
          <dt class={LABEL_CLASS}>Agents</dt>
          <dd>{counts === null ? "0 agents" : countsText(counts)}</dd>
          {#if project !== null}
            <dt class={LABEL_CLASS}>Teams</dt>
            <dd>
              {projectTeams.length === 0
                ? "none"
                : projectTeams.map((known) => known.name).join(", ")}
            </dd>
          {/if}
          <dt class={LABEL_CLASS}>Memory</dt>
          <dd class="flex flex-wrap items-center gap-2">
            <span id={MEMORY_LINE_ID}>{newsText(placeNews)}</span>
            <Button
              variant="secondary"
              size="compact"
              describedby={MEMORY_LINE_ID}
              onclick={() => void openMemory()}
            >
              Open
            </Button>
          </dd>
        </dl>
        <div class="flex flex-wrap gap-2 p-3">
          {#if team !== null}
            <Button
              variant="secondary"
              size="compact"
              onclick={() =>
                (placeRequest = { kind: "add_member", teamId: team.id })}
            >
              Add member
            </Button>
          {:else if project !== null}
            <Button
              variant="secondary"
              size="compact"
              onclick={() =>
                (placeRequest = { kind: "new_team", projectId: project.id })}
            >
              New team
            </Button>
            <Button
              variant="secondary"
              size="compact"
              onclick={() =>
                (placeRequest = { kind: "new_agent", projectId: project.id })}
            >
              New agent
            </Button>
          {/if}
          <Button
            variant="secondary"
            size="compact"
            onclick={() =>
              (placeRequest = {
                kind: "from_template",
                projectId: projectIdOfPlace,
                teamId: team?.id ?? null,
              })}
          >
            From template
          </Button>
          <Button
            bind:element={renameButton}
            variant="secondary"
            size="compact"
            onclick={() => (isRenaming = true)}
          >
            Rename
          </Button>
          {#if team !== null}
            <Button
              variant="outline-danger"
              size="compact"
              onclick={() =>
                (placeRequest = { kind: "delete_team", teamId: team.id })}
            >
              Delete team
            </Button>
          {:else if project !== null}
            <Button
              variant="outline-danger"
              size="compact"
              onclick={() =>
                (placeRequest = {
                  kind: "delete_project",
                  projectId: project.id,
                })}
            >
              Delete project
            </Button>
          {/if}
        </div>
        {#if placeResult !== null}
          <p data-place-result class="px-3 text-ui text-mut">{placeResult}</p>
        {/if}
      {/if}
    </div>
  {/if}
</section>

<Announcer {announcement} count={announcementCount} />
{#if placeRequest !== null}
  <PlaceDialogs
    request={placeRequest}
    {store}
    {hierarchy}
    {tree}
    onresult={showPlaceResult}
    oncreated={(item) => void showCreated(item)}
    onaskagain={(request) => (placeRequest = request)}
    onclose={() => (placeRequest = null)}
  />
{/if}
