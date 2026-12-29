<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<!-- The list of the Needs you view (0107/FR-008, FR-009): project groups,
  filters, and one row per item. The actions are in the detail. -->
<script lang="ts">
  import type { Snippet } from "svelte";
  import Button from "$shared/ui/button.svelte";
  import { keepFocusFrom } from "$shared/ui/lost-focus";
  import SelectField from "$shared/ui/select-field.svelte";
  import { VIEW_ROWS_CLASS } from "$shared/ui/view-body-class";
  import ViewHeader from "$shared/ui/view-header.svelte";
  import type { Agent } from "../../agent";
  import { EMPTY_TEXT } from "../models/needs-you";
  import {
    entryName,
    kindChoices,
    NO_FILTERS,
    projectChoices,
    projectGroups,
    VIEW_KINDS,
    type ViewEntry,
  } from "../models/needs-you-view";
  import type { NeedsYouScreen } from "../state/needs-you-screen.svelte";

  interface Props {
    entries: ViewEntry[];
    screen: NeedsYouScreen;
    /** Why the jump has no keys, while another shortcut holds them. */
    jumpOffText: string | null;
    /** What the person must know about the system notifications, one line each. */
    notificationNotices: readonly string[];
    /** The agents of the office, for the character before each name. */
    agents: readonly Agent[];
    character: Snippet<[Agent]>;
    /** The wait text in the few characters a row has room for. */
    shortWait: (wait: string) => string;
    /** Shows the item in the detail. */
    onshow: (entry: ViewEntry) => void;
  }

  let {
    entries,
    screen,
    jumpOffText,
    notificationNotices,
    agents,
    character,
    shortWait,
    onshow,
  }: Props = $props();

  const HEADING_ID = "needs-you-heading";
  // The select needs a text for "All", which no project name can be.
  const ALL_PROJECTS = "";

  let heading = $state<HTMLElement | null>(null);
  let root = $state<HTMLElement | null>(null);

  const groups = $derived(projectGroups(entries, screen.filters));
  const shownCount = $derived(
    groups.reduce((total, group) => total + group.entries.length, 0),
  );
  const agentById = $derived(new Map(agents.map((agent) => [agent.id, agent])));
  const projectOptions = $derived(
    projectChoices(entries, screen.filters).map((choice) => ({
      value: choice.value ?? ALL_PROJECTS,
      label: `${choice.name} (${choice.count})`,
    })),
  );

  const kindName = (entry: ViewEntry) =>
    VIEW_KINDS.find(({ id }) => id === entry.viewKind)?.name ?? "";

  // An item can go by itself with the focus on its row.
  $effect.pre(() => {
    void entries;
    void keepFocusFrom(root, () => heading);
  });

  const MOVES: Record<string, (from: number, count: number) => number> = {
    ArrowUp: (from) => Math.max(0, from - 1),
    ArrowDown: (from, count) => Math.min(count - 1, from + 1),
    Home: () => 0,
    End: (_from, count) => count - 1,
  };

  function move(event: KeyboardEvent): void {
    const to = MOVES[event.key];
    const rows = [
      ...(root?.querySelectorAll<HTMLElement>("[data-needs-you-key]") ?? []),
    ];
    const from = rows.indexOf(event.currentTarget as HTMLElement);
    if (to === undefined || from === -1) return;
    event.preventDefault();
    rows[to(from, rows.length)]?.focus();
  }
</script>

<section bind:this={root} aria-labelledby={HEADING_ID} class="flex flex-col">
  <ViewHeader
    bind:heading
    headingId={HEADING_ID}
    title="Needs you"
    count={entries.length}
  />
  <div class={VIEW_ROWS_CLASS}>
    {#if jumpOffText !== null}
      <p class="px-3 pt-2 text-ui text-fg">{jumpOffText}</p>
    {/if}
    {#each notificationNotices as notice (notice)}
      <p class="px-3 pt-2 text-ui break-words text-fg">{notice}</p>
    {/each}
    {#if entries.length === 0}
      <p class="px-3 pt-2 text-ui text-mut">{EMPTY_TEXT}</p>
    {:else}
      <div class="flex flex-wrap items-center gap-2 px-3 py-2">
        <SelectField
          label="Project"
          size="compact"
          value={screen.filters.project ?? ALL_PROJECTS}
          options={projectOptions}
          onchange={(value) =>
            (screen.filters = {
              ...screen.filters,
              project: value === ALL_PROJECTS ? null : value,
            })}
        />
        <div role="group" aria-label="View" class="flex flex-wrap gap-1">
          {#each kindChoices(entries, screen.filters) as choice (choice.name)}
            <Button
              variant="secondary"
              size="compact"
              pressed={screen.filters.kind === choice.value}
              onclick={() =>
                (screen.filters = { ...screen.filters, kind: choice.value })}
            >
              {choice.name}
              {choice.count}
            </Button>
          {/each}
        </div>
      </div>
      {#if shownCount === 0}
        <div class="flex flex-col items-start gap-2 px-3 py-2 text-ui text-fg">
          <p>
            {entries.length === 1
              ? "The filters hide 1 item."
              : `The filters hide ${entries.length} items.`}
          </p>
          <Button
            variant="secondary"
            size="compact"
            onclick={() => (screen.filters = NO_FILTERS)}>Clear filters</Button
          >
        </div>
      {/if}
      {#each groups as group (group.name)}
        <h2 class="flex gap-2 px-3 pt-2 text-xs font-bold text-mut">
          <span class="min-w-0 break-words">{group.name}</span>
          <span>{group.entries.length}</span>
        </h2>
        <ul class="flex flex-col p-1">
          {#each group.entries as entry (entry.key)}
            {@const agent = agentById.get(entry.agentId)}
            {@const isShown = screen.held?.key === entry.key}
            <li>
              <button
                type="button"
                data-needs-you-key={entry.key}
                data-agent-id={entry.agentId}
                aria-current={isShown ? "true" : undefined}
                class="relative flex w-full flex-wrap items-center gap-x-2 gap-y-0.5 border-l-4 px-2 py-1 text-left text-ui text-fg hover:bg-s2 {isShown
                  ? 'border-pri bg-s2'
                  : 'border-transparent'}"
                onclick={() => onshow(entry)}
                onkeydown={move}
              >
                <!-- The name holds more than the row shows, in another order, so
                  it is text of its own and the drawn row is for the eye. -->
                <span class="sr-only">{entryName(entry)}</span>
                <span aria-hidden="true" class="contents">
                  {#if agent !== undefined}
                    <span class="block w-5 shrink-0">
                      {@render character(agent)}
                    </span>
                  {/if}
                  <span class="font-mono font-medium">
                    {entry.type === "item"
                      ? entry.row.agentName
                      : entry.row.askerName}
                  </span>
                  <span class="min-w-0 break-words text-acc">
                    {entry.type === "item"
                      ? entry.row.event
                      : entry.row.actionText}
                  </span>
                  <span class="ml-auto text-xs text-mut"
                    >{shortWait(entry.row.wait)}</span
                  >
                  {#if entry.type === "item" && entry.row.reportLine !== null}
                    <!-- The text is a block of its own, so that a text written
                      from right to left is cut at its end too. -->
                    <span class="flex w-full gap-1 text-xs" data-report-line>
                      <span class="shrink-0">{entry.row.reportLine.kind}:</span>
                      <span dir="auto" class="min-w-0 truncate"
                        >{entry.row.reportLine.text}</span
                      >
                    </span>
                  {/if}
                  <span class="w-full text-xs text-mut">
                    {kindName(entry)}{entry.row.document === null
                      ? ""
                      : " · has a document"}
                  </span>
                  {#if entry.type === "item" && entry.row.answer.stateText !== null}
                    <span class="w-full text-xs text-acc">
                      {entry.row.answer.stateText}
                    </span>
                  {/if}
                </span>
              </button>
            </li>
          {/each}
        </ul>
      {/each}
    {/if}
  </div>
</section>
