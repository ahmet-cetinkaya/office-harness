<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<!--
  The Office view: the building with its floors and desks, the project
  switcher, and the search. It does not restore `last_view`; the shell does.
  A desk opens or selects an agent in the agent region and embeds no terminal.
-->
<script lang="ts">
  import { tick } from "svelte";
  import AgentSearch from "$shared/ui/agent-search.svelte";
  import Button from "$shared/ui/button.svelte";
  import FailureMessage from "$shared/ui/failure-message.svelte";
  import type { OfficeStore } from "../../modules/agent";
  import type { NeedsYouSnapshot } from "../../modules/needs-you";
  import { effectiveChoice, ProjectSwitcher } from "../../modules/panel";
  import type { Building, Desk, Floor as FloorModel } from "./building";
  import { deskKey, tabStopDesk, type FloorRows } from "./desk-focus";
  import { deskFacts } from "./desk-text";
  import { columnsFor, floorLayout, memberRows } from "./floor-layout";
  import FloorView from "./floor.svelte";

  interface Props {
    store: OfficeStore;
    /** The floors and desks that the window built for the choice and the search. */
    building: Building;
    needsYou: NeedsYouSnapshot;
    /** The project choice the panel store holds; null is "All projects". */
    projectChoice: string | null;
    onProjectChoice: (choice: string | null) => void;
    /** The agent region's agent, whose desk shows as selected. */
    selectedAgentId: string | null;
    /** Click or Enter on a desk: opens the agent in the agent region. */
    onopen: (agentId: string, control: HTMLElement) => void;
    /** Space on a desk: selects the agent and keeps focus on the desk. */
    onselect: (agentId: string) => void;
    /** The search for an agent by name; the window keeps it across views. */
    searchText: string;
  }

  let {
    store,
    building,
    needsYou,
    projectChoice,
    onProjectChoice,
    selectedAgentId,
    onopen,
    onselect,
    searchText = $bindable(),
  }: Props = $props();

  const HEADING_ID = "building-heading";

  const office = $derived(store.snapshot);
  const controller = $derived(store.controller);

  // A choice that names a project the office no longer has shows every
  // project, as the Agents view does.
  const choice = $derived(effectiveChoice(office.projects, projectChoice));
  const itemOfAgent = $derived(
    new Map(needsYou.items.map((item) => [item.agent_id, item])),
  );

  // The view measures the middle region and the area in which the floors
  // scroll; the layout rules turn both into the rows that the keys follow.
  let buildingRoot = $state<HTMLElement | null>(null);
  const SCROLL_AREA_SELECTOR = "[data-scroll-area]";
  let regionWidth = $state(0);
  let floorAreaHeight = $state(0);
  let pinnedHeight = $state(0);
  const layout = $derived(floorLayout({ regionWidth, floorAreaHeight }));
  $effect(() => {
    const area = buildingRoot?.closest<HTMLElement>(SCROLL_AREA_SELECTOR);
    if (!area) return;
    // At the narrow layouts the page scrolls, and the area is as tall as it.
    const measure = () =>
      (floorAreaHeight = Math.min(area.clientHeight, window.innerHeight));
    measure();
    const observer = new ResizeObserver(measure);
    observer.observe(area);
    window.addEventListener("resize", measure);
    return () => {
      observer.disconnect();
      window.removeEventListener("resize", measure);
    };
  });

  // The lead office is a row of its own, and the member desks follow in rows
  // of the layout's column count.
  function rowsOf(floor: FloorModel): FloorRows {
    const lead = floor.lead === null ? [] : [[floor.lead.agentId]];
    const members = memberRows(
      floor.others.map((desk) => desk.agentId),
      columnsFor(layout, floor.kind),
    );
    return [...lead, ...members];
  }
  const floorRows = $derived(
    building.floors.map(rowsOf).filter((rows) => rows.length > 0),
  );
  const shownDeskIds = $derived(floorRows.flat(2));

  // The desk that last had focus keeps the tab stop, so that Tab leaves and
  // returns to the same desk; before any focus it is the selected agent's desk.
  let focusedDeskId = $state<string | null>(null);
  let focusedSeat = $state(0);
  const tabStopAgentId = $derived(
    focusedDeskId !== null && shownDeskIds.includes(focusedDeskId)
      ? focusedDeskId
      : tabStopDesk(floorRows, selectedAgentId),
  );

  function deskElement(agentId: string): HTMLElement | null {
    return (
      buildingRoot?.querySelector<HTMLElement>(
        `[data-agent-id="${CSS.escape(agentId)}"]`,
      ) ?? null
    );
  }

  function factsOf(desk: Desk, floorLabel: string) {
    return deskFacts(
      desk,
      floorLabel,
      itemOfAgent.get(desk.agentId),
      needsYou.now,
    );
  }

  function ondeskkey(event: KeyboardEvent, desk: Desk): void {
    const result = deskKey(floorRows, desk.agentId, event.key);
    if (result === null) return;
    event.preventDefault();
    if (result.action === "focus") deskElement(result.agentId)?.focus();
    else if (result.action === "open")
      onopen(result.agentId, event.currentTarget as HTMLElement);
    else onselect(result.agentId);
  }

  function ondeskfocus(agentId: string): void {
    focusedDeskId = agentId;
    focusedSeat = shownDeskIds.indexOf(agentId);
  }

  // A deleted focused desk leaves no focus event that names a target, so
  // after focus leaves the building and the desk is gone, focus goes to the
  // desk that took its seat, else the one before it, else the heading.
  // The first match takes focus on each search change. Only the text is read
  // here: the desks are read after the update, so a pushed status change never
  // steals focus. Spaces only is no search and moves no focus.
  $effect(() => {
    if (searchText.trim() === "") return;
    void tick().then(() => {
      const [firstDeskId] = shownDeskIds;
      if (firstDeskId !== undefined) deskElement(firstDeskId)?.focus();
    });
  });

  async function onfocusout(event: FocusEvent): Promise<void> {
    if (buildingRoot?.contains(event.relatedTarget as Node | null)) return;
    const lostId = focusedDeskId;
    const seat = focusedSeat;
    await tick();
    if (lostId === null || deskElement(lostId) !== null) return;
    const nextId = shownDeskIds[seat] ?? shownDeskIds[seat - 1];
    const next = nextId === undefined ? null : deskElement(nextId);
    (next ?? buildingRoot?.querySelector<HTMLElement>("h1"))?.focus();
  }
</script>

<div
  bind:this={buildingRoot}
  bind:clientWidth={regionWidth}
  data-building-view
  role="region"
  aria-labelledby={HEADING_ID}
  class="mx-auto flex max-w-6xl flex-col gap-6 p-6"
>
  <h1
    id={HEADING_ID}
    data-view-heading
    tabindex="-1"
    class="text-2xl font-semibold text-fg focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-foc"
  >
    Office building
  </h1>

  {#if office.notice !== null}
    <FailureMessage lead={office.notice.lead} message={office.notice.message} />
  {/if}

  {#if office.phase === "loading"}
    <p class="text-mut">Loading the office.</p>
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
    {#if office.agents.length > 0}
      <div class="flex flex-wrap items-end gap-3">
        <ProjectSwitcher
          projects={office.projects}
          value={choice}
          onchange={onProjectChoice}
        />
        <AgentSearch bind:value={searchText} />
      </div>
    {/if}
    {#if building.hasNoSearchMatch}
      <div class="flex flex-wrap items-center gap-3">
        <p class="text-mut">
          <span role="status">No agent matches the search.</span>
        </p>
        <Button variant="secondary" onclick={() => (searchText = "")}>
          Clear search
        </Button>
      </div>
    {/if}
    <div class="flex flex-col gap-4" {onfocusout}>
      {#each building.floors as floor (floor.id)}
        <FloorView
          {floor}
          {layout}
          bind:pinnedHeight
          {factsOf}
          {selectedAgentId}
          {tabStopAgentId}
          onkey={ondeskkey}
          {onopen}
          onfocusdesk={ondeskfocus}
        />
      {/each}
    </div>
  {/if}
</div>
