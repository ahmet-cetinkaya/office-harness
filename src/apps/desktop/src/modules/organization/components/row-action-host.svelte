<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<script lang="ts" module>
  import type { OrganizationRow } from "../models/organization-tree";
  import type { MenuAnchor } from "../models/row-actions";
  import type { CreatedItem, PlaceRequest } from "./place-dialogs.svelte";

  /** What the row actions need of a row, a desk, or a floor. */
  export type RowActionSubject = Pick<
    OrganizationRow,
    "key" | "id" | "kind" | "name" | "agent" | "place" | "archive" | "hasNoLead"
  >;

  /** The add entries of a place that has no row, such as a floor of the Office view. */
  export interface PlaceMenu {
    /** Names the opener, so that focus can go back to it when the menu closes. */
    key: string;
    label: string;
    entries: readonly PlaceEntry[];
    anchor: MenuAnchor;
  }

  export interface PlaceEntry {
    id: string;
    label: string;
    request: PlaceRequest;
  }

  /** The entries of a floor menu that a desk menu carries, and the floor that gets focus after a pick. */
  export interface FloorEntries {
    key: string;
    entries: readonly PlaceEntry[];
  }
</script>

<script lang="ts">
  import {
    archivedSubjectOf,
    deletedText,
    HIERARCHY_REFUSAL_LEAD,
    type HierarchyController,
    INITIAL_HIERARCHY,
    SubtreeActionDialog,
    type SubtreeActionResult,
  } from "../../hierarchy";
  import { effectiveChoice, type PanelStore } from "../../panel";
  import {
    rowActions,
    withAddedEntries,
    type RowActionId,
  } from "../models/row-actions";
  import { agentPlaceIn } from "../models/place-choices";
  import ArchiveDialog from "./archive-dialog.svelte";
  import PlaceDialogs from "./place-dialogs.svelte";
  import RestoreDialog from "./restore-dialog.svelte";
  import RowActionMenu from "./row-action-menu.svelte";

  interface Props {
    store: PanelStore;
    hierarchy: HierarchyController;
    /** Opens the agent of a subject at the element that stands for it. */
    onopen: (agentId: string, element: HTMLElement) => void;
    /** Rename is the view's: it shows the field where the subject is. */
    onrename: (subject: RowActionSubject) => void;
    /** The element that stands for a subject key in the view, if it shows. */
    elementOf: (key: string) => HTMLElement | null;
    /** Puts focus on the subject without the checks of `returnFocus`. */
    focusRow: (key: string) => void | Promise<void>;
    /** Puts focus where a finished action leaves it (FR-006, FR-008). */
    returnFocus: (key: string) => void | Promise<void>;
    /** Puts focus where a restored agent shows (0044 design). */
    returnFocusToRestored: (agentId: string) => void | Promise<void>;
    /** The text of a done change, which the view shows and speaks. */
    onresult: (text: string) => void;
    /** A dialog made a team or an agent; without it, focus goes back to the subject. */
    oncreated?: (item: CreatedItem) => void;
    /** A new action starts: the text of the last change is out of date. */
    onresultclear: () => void;
    /** The menu closed, picked or not; a view that keeps the menu's subject drops it. */
    onmenuclose?: () => void;
  }

  let {
    store,
    hierarchy,
    onopen,
    onrename,
    elementOf,
    focusRow,
    returnFocus,
    returnFocusToRestored,
    onresult,
    oncreated,
    onresultclear,
    onmenuclose,
  }: Props = $props();

  const office = $derived(store.office.snapshot);
  const controller = $derived(store.office.controller);
  const choice = $derived(
    effectiveChoice(office.projects, store.projectChoice),
  );
  let tree = $state(INITIAL_HIERARCHY.tree);
  $effect(() => hierarchy.subscribe((next) => (tree = next.tree)));

  /** The add or delete dialog that is open, if any. */
  let placeRequest = $state<PlaceRequest | null>(null);
  /** The subject whose action opened the dialog; focus goes back to it. */
  let actionRowKey: string | null = null;
  /** The subject of the dialog that closed last, for one that opens again. */
  let closedRowKey: string | null = null;

  /**
   * Opens a dialog that no row asked for, such as a header button. With
   * `focusKey`, focus goes back to that subject when the dialog closes.
   */
  export function requestPlace(
    request: PlaceRequest,
    focusKey: string | null = null,
  ): void {
    actionRowKey = focusKey;
    placeRequest = request;
  }

  function openPlaceRequest(
    request: PlaceRequest,
    subject: RowActionSubject,
  ): void {
    actionRowKey = subject.key;
    onresultclear();
    placeRequest = request;
  }

  function closePlaceRequest(): void {
    placeRequest = null;
    const key = actionRowKey;
    actionRowKey = null;
    closedRowKey = key;
    if (key !== null) void returnFocus(key);
  }

  // The row action menu (FR-007): one menu, opened at a row or the pointer.
  let menu = $state<{
    subject: RowActionSubject;
    anchor: MenuAnchor;
    floor: FloorEntries | null;
  } | null>(null);

  /**
   * Answers whether the menu opened; a subject with no action has none. With
   * `floor`, its entries follow the subject's actions, set apart.
   */
  export function openMenu(
    subject: RowActionSubject,
    anchor: MenuAnchor | null,
    floor: FloorEntries | null = null,
  ): boolean {
    if (anchor === null || rowActions(subject).length === 0) return false;
    placeMenu = null;
    menu = { subject, anchor, floor };
    return true;
  }

  // One menu at a time: the place menu and the row menu replace each other.
  let placeMenu = $state<PlaceMenu | null>(null);

  /** Opens the menu of a place with no row; its entries open the add dialogs. */
  export function openPlaceMenu(next: PlaceMenu): void {
    menu = null;
    placeMenu = next;
  }

  /** Closes the menu with no focus move, for a view that moves focus itself. */
  export function dismissMenu(): void {
    menu = null;
    placeMenu = null;
  }

  function closePlaceMenu(isPicked: boolean, openedKey: string): void {
    const key = placeMenu?.key ?? null;
    if (key !== openedKey) return;
    placeMenu = null;
    onmenuclose?.();
    if (!isPicked && key !== null) void focusRow(key);
  }

  function pickPlaceEntry(id: string): void {
    const entry = placeMenu?.entries.find((candidate) => candidate.id === id);
    if (placeMenu !== null && entry !== undefined) {
      requestPlace(entry.request, placeMenu.key);
    }
  }

  function closeMenu(isPicked: boolean, openedKey: string): void {
    const key = menu?.subject.key ?? null;
    // A menu that another subject replaced closes late; it changes nothing.
    if (key !== openedKey) return;
    menu = null;
    onmenuclose?.();
    // A picked action places focus itself: a dialog, a field, or the agent.
    if (!isPicked && key !== null) void focusRow(key);
  }

  // The stop question for an agent and the agents below it (0002/FR-007), and
  // the permanent delete of an archived agent, which is the delete of today
  // (0044/FR-007).
  let agentQuestion = $state<{
    kind: "delete" | "stop";
    agentId: string;
    agentName: string;
    rowKey: string;
  } | null>(null);

  function closeAgentQuestion(): void {
    const key = agentQuestion?.rowKey ?? null;
    agentQuestion = null;
    if (key !== null) void returnFocus(key);
  }

  function finishAgentQuestion(result: SubtreeActionResult): void {
    const deleted = agentQuestion;
    if (!result.asksAgain) closeAgentQuestion();
    if (result.refusal !== null) {
      controller.showNotice(HIERARCHY_REFUSAL_LEAD, result.refusal);
    } else if (deleted?.kind === "delete") {
      const text = deletedText(deleted.agentName, result.deletedAgentCount - 1);
      onresult([text, result.deleteResult].filter(Boolean).join(" "));
    }
  }

  // The archive and restore questions of an agent (0044/FR-001, FR-006).
  let archiveQuestion = $state<{
    kind: "archive" | "restore";
    agentId: string;
    agentName: string;
    rowKey: string;
  } | null>(null);

  function closeArchiveQuestion(): void {
    const key = archiveQuestion?.rowKey ?? null;
    archiveQuestion = null;
    if (key !== null) void returnFocus(key);
  }

  function finishArchive(text: string): void {
    closeArchiveQuestion();
    onresult(text);
  }

  async function finishRestore(text: string): Promise<void> {
    const agentId = archiveQuestion?.agentId;
    archiveQuestion = null;
    onresult(text);
    if (agentId !== undefined) await returnFocusToRestored(agentId);
  }

  function refuseArchive(message: string): void {
    closeArchiveQuestion();
    controller.showNotice(HIERARCHY_REFUSAL_LEAD, message);
  }

  function askAgentQuestion(
    kind: "delete" | "stop",
    subject: RowActionSubject,
    agentId: string,
  ): void {
    agentQuestion = {
      kind,
      agentId,
      agentName: subject.name,
      rowKey: subject.key,
    };
  }

  function askArchiveQuestion(
    kind: "archive" | "restore",
    subject: RowActionSubject,
    agentId: string,
  ): void {
    archiveQuestion = {
      kind,
      agentId,
      agentName: subject.name,
      rowKey: subject.key,
    };
  }

  /** Runs a picked action only while the subject's current list still holds it (0075/D4). */
  function runPicked(id: string): void {
    if (menu === null) return;
    const { subject, floor } = menu;
    const floorEntry = floor?.entries.find((entry) => entry.id === id);
    if (floor !== null && floorEntry !== undefined) {
      requestPlace(floorEntry.request, floor.key);
      return;
    }
    const action = rowActions(subject).find((candidate) => candidate.id === id);
    if (action !== undefined) run(action.id, subject);
  }

  /** Runs one row action (FR-007) on the subject it was picked for. */
  export function run(id: RowActionId, subject: RowActionSubject): void {
    const subjectId = subject.id;
    if (subjectId === null) return;
    switch (id) {
      case "open": {
        const element = elementOf(subject.key);
        if (element !== null) onopen(subjectId, element);
        break;
      }
      case "new_team":
        openPlaceRequest(
          {
            kind: "new_team",
            projectId: subject.kind === "project" ? subjectId : choice,
          },
          subject,
        );
        break;
      case "new_agent":
        openPlaceRequest({ kind: "new_agent", projectId: subjectId }, subject);
        break;
      case "add_lead":
      case "add_member":
        openPlaceRequest({ kind: id, teamId: subjectId }, subject);
        break;
      case "from_template":
        openPlaceRequest(
          {
            kind: "from_template",
            projectId: subject.kind === "project" ? subjectId : null,
            teamId: subject.kind === "team" ? subjectId : null,
          },
          subject,
        );
        break;
      case "move_to":
        openPlaceRequest(
          subject.kind === "team"
            ? { kind: "move_team", teamId: subjectId }
            : { kind: "move_agent", agentId: subjectId },
          subject,
        );
        break;
      case "make_lead":
        openPlaceRequest({ kind: "make_lead", agentId: subjectId }, subject);
        break;
      case "change_lead": {
        const teamId =
          subject.kind === "team"
            ? subjectId
            : agentPlaceIn(tree, subjectId).teamId;
        if (teamId !== null) {
          openPlaceRequest({ kind: "change_lead", teamId }, subject);
        }
        break;
      }
      case "rename":
        onrename(subject);
        break;
      case "start":
        void controller.startAgent(subjectId).then(() => focusRow(subject.key));
        break;
      case "wake":
        void store.sleep.wake(subjectId);
        void focusRow(subject.key);
        break;
      case "stop":
      case "end_temp":
        askAgentQuestion("stop", subject, subjectId);
        break;
      case "delete_permanently":
        askAgentQuestion("delete", subject, subjectId);
        break;
      case "archive_agent":
        askArchiveQuestion("archive", subject, subjectId);
        break;
      case "restore_agent":
        askArchiveQuestion("restore", subject, subjectId);
        break;
      case "delete_team":
        openPlaceRequest({ kind: "delete_team", teamId: subjectId }, subject);
        break;
      case "delete_project":
        openPlaceRequest(
          { kind: "delete_project", projectId: subjectId },
          subject,
        );
        break;
    }
  }
</script>

{#if placeRequest !== null}
  <PlaceDialogs
    request={placeRequest}
    {store}
    {hierarchy}
    {tree}
    {onresult}
    {oncreated}
    onaskagain={(request) => requestPlace(request, closedRowKey)}
    onclose={closePlaceRequest}
  />
{/if}
{#if menu !== null}
  {#key menu.subject.key}
    {@const openedKey = menu.subject.key}
    <RowActionMenu
      label={`Actions for ${menu.subject.kind} ${menu.subject.name}`}
      actions={withAddedEntries(
        rowActions(menu.subject),
        menu.floor?.entries ?? [],
      )}
      anchor={menu.anchor}
      onpick={runPicked}
      onclose={(isPicked) => closeMenu(isPicked, openedKey)}
    />
  {/key}
{/if}
{#if placeMenu !== null}
  {#key placeMenu.key}
    {@const openedKey = placeMenu.key}
    <RowActionMenu
      label={placeMenu.label}
      actions={placeMenu.entries}
      anchor={placeMenu.anchor}
      onpick={pickPlaceEntry}
      onclose={(isPicked) => closePlaceMenu(isPicked, openedKey)}
    />
  {/key}
{/if}
{#if agentQuestion !== null}
  {#key agentQuestion}
    <SubtreeActionDialog
      controller={hierarchy}
      agents={[...office.agents, ...office.archivedAgents]}
      kind={agentQuestion.kind}
      agentId={agentQuestion.agentId}
      agentName={agentQuestion.agentName}
      archived={archivedSubjectOf(office.archivedAgents, agentQuestion.agentId)}
      onfinish={finishAgentQuestion}
      oncancel={closeAgentQuestion}
    />
  {/key}
{/if}
{#if archiveQuestion?.kind === "archive"}
  {#key archiveQuestion}
    <ArchiveDialog
      controller={hierarchy}
      agents={office.agents}
      agentId={archiveQuestion.agentId}
      agentName={archiveQuestion.agentName}
      ondone={finishArchive}
      onrefused={refuseArchive}
      oncancel={closeArchiveQuestion}
    />
  {/key}
{:else if archiveQuestion?.kind === "restore"}
  {#key archiveQuestion}
    <RestoreDialog
      controller={hierarchy}
      agents={office.agents}
      archivedAgents={office.archivedAgents}
      agentId={archiveQuestion.agentId}
      agentName={archiveQuestion.agentName}
      ondone={(text) => void finishRestore(text)}
      onrefused={refuseArchive}
      oncancel={closeArchiveQuestion}
    />
  {/key}
{/if}
